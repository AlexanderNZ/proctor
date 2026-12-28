//! Black-box tests of C13 `no-object-literal-assertion` through `proctor check`, `proctor packs`
//! and `proctor explain` (docs/design/language-rules.md, "TS3 `no-object-literal-assertion`", and
//! "How we'll know it works", tests 2, 3, 4, 6 and 8; TS3 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 14. The rule recommends `report-only`, so a
//! test that reads a finding turns the rule to `required` in `[rules]`, or asks for the findings
//! of report-only rules.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const C13_REQUIRED: &str = "no-object-literal-assertion = \"required\"";

const MESSAGE: &str = "this assertion stops the type checker from checking the literal";
const FIX: &str = "declare the variable's type, or use `satisfies`";

const BAD_TS: &str = "src/rules/no_object_literal_assertion/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_object_literal_assertion/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_object_literal_assertion/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_object_literal_assertion/examples/tsx/good.tsx";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column where the literal starts, after any parentheses, `<T>` or text before it. Line 59 of
// the TypeScript example has two findings.
const BAD_TS_PLACES: [(usize, usize); 30] = [
    (6, 22),
    (8, 21),
    (14, 22),
    (17, 22),
    (18, 21),
    (19, 21),
    (22, 25),
    (23, 23),
    (24, 23),
    (27, 29),
    (28, 34),
    (29, 34),
    (32, 22),
    (33, 26),
    (34, 32),
    (37, 24),
    (40, 23),
    (41, 21),
    (44, 22),
    (47, 22),
    (48, 26),
    (50, 10),
    (52, 29),
    (53, 56),
    (56, 33),
    (59, 22),
    (59, 37),
    (62, 22),
    (63, 22),
    (66, 24),
];

const BAD_TSX_PLACES: [(usize, usize); 11] = [
    (5, 22),
    (7, 22),
    (9, 22),
    (11, 25),
    (13, 22),
    (15, 23),
    (19, 22),
    (23, 22),
    (26, 28),
    (27, 43),
    (29, 21),
];

/// The concise line of C13 at `level`, at `line` and `column` in `path`.
fn c13_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C13[no-object-literal-assertion] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C13 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c13_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
    /// The state folder that each `check` run gets, so no test writes to the real one.
    state: TempDir,
}

impl Repo {
    /// A repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        repo.dir
            .child(".proctor/config.toml")
            .write_str(config)
            .unwrap();
        repo
    }

    /// A repository whose `[rules]` table is `rules`.
    fn with_rules(rules: &str) -> Self {
        Self::with_config(&format!("[rules]\n{rules}\n"))
    }

    /// A repository with `core` on at `required` and reviewed at edition `reviewed`, and the
    /// extra `[rules]` lines `rules`.
    fn with_core_reviewed(reviewed: u32, rules: &str) -> Self {
        Self::with_config(&format!(
            "[packs]\ncore = {{ level = \"required\", reviewed = {reviewed} }}\n\n[rules]\n{rules}\n"
        ))
    }

    fn git(&self, args: &[&str]) {
        let output = Process::new("git")
            .args(args)
            .current_dir(self.dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} failed: {output:?}");
    }

    /// Write a file and stage it, so git tracks it.
    fn track(&self, file: &str, text: &str) {
        self.dir.child(file).write_str(text).unwrap();
        self.git(&["add", file]);
    }

    fn run(&self, command: &str, args: &[&str]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg(command)
            .args(args)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str]) -> Output {
        self.run("check", args)
    }

    /// The findings that the log holds: one JSON object for each line of each file under
    /// `<state>/proctor/findings`. An empty list when no log exists.
    fn logged_findings(&self) -> Vec<serde_json::Value> {
        let findings = self.state.path().join("proctor").join("findings");
        if !findings.exists() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for repository in fs::read_dir(&findings).unwrap() {
            for file in fs::read_dir(repository.unwrap().path()).unwrap() {
                let text = fs::read_to_string(file.unwrap().path()).unwrap();
                found.extend(text.lines().map(|line| serde_json::from_str(line).unwrap()));
            }
        }
        found
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// What `proctor check` printed on stderr before its summary line: the notes. The summary holds
/// the time of the run, so a test does not compare it.
fn notes(output: &Output) -> String {
    let text = stderr(output);
    let mut lines: Vec<&str> = text.lines().collect();
    let summary = lines.pop().unwrap_or_default();
    assert!(
        summary.contains(" in ") && summary.contains("allowed"),
        "{text}"
    );
    lines.iter().flat_map(|line| [*line, "\n"]).collect()
}

/// The note when `reviewed` is `reviewed` and a Rust file puts C14 `no-unsafe-without-safety-comment`
/// (edition 15) and C15 `no-hardcoded-secret` (edition 16) on trial: it names those two rules.
fn rust_trial_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

/// The note when `reviewed` is `reviewed` and a file in a language of C15 `no-hardcoded-secret`
/// (edition 16) puts it on trial: it names that rule alone.
fn secret_trial_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// One object literal that `as` asserts: one C13 finding, at line 4, column 22.
const ONE_ASSERTION: &str = "export const size = 1;\nexport const name = \"a\";\nexport const empty = null;\nexport const order = { id: 1 } as Order;\n";

/// The line and column of the literal in [`ONE_ASSERTION`].
const ONE_ASSERTION_PLACE: (usize, usize) = (4, 22);

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean_as(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path}\n{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{path}\n{source}");
}

/// Assert that `source`, as a TypeScript file and as a TSX file, gives no finding.
fn assert_clean(source: &str) {
    assert_clean_as("src/view.ts", source);
    assert_clean_as("src/view.tsx", source);
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings_as(path: &str, source: &str, places: &[(usize, usize)]) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{path}\n{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        concise_at("required", path, places),
        "{path}\n{source}"
    );
}

/// Assert that `source`, as a TypeScript file and as a TSX file, gives one finding at `line` and
/// `column`.
fn assert_one_finding(source: &str, line: usize, column: usize) {
    assert_findings_as("src/view.ts", source, &[(line, column)]);
    assert_findings_as("src/view.tsx", source, &[(line, column)]);
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_literal_and_exits_1() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/bad.ts", &example(BAD_TS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.ts", &BAD_TS_PLACES)
    );
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_literal_and_exits_1() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/bad.tsx", &example(BAD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.tsx", &BAD_TSX_PLACES)
    );
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/view.ts", ONE_ASSERTION);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("`as` on this literal hides missing and extra fields from the type checker"),
        "{text}"
    );
    assert!(
        text.contains(
            "give the variable a type annotation, or write `satisfies T`; if a test needs a partial object on purpose, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/view.ts:4"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_literal_covers_the_finding() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track(
        "src/view.ts",
        &ONE_ASSERTION.replacen(
            "export const order",
            "// proctor: allow no-object-literal-assertion: a test mock, short on purpose\nexport const order",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn an_object_literal_that_as_asserts_is_a_finding_at_the_literal_in_a_typescript_file_and_in_a_tsx_file()
 {
    assert_one_finding(ONE_ASSERTION, ONE_ASSERTION_PLACE.0, ONE_ASSERTION_PLACE.1);
}

/// Each source that holds one literal that `as` asserts, and the column of the literal. The
/// source is one line, and the finding is on line 1.
const FLAGGED: [(&str, usize); 24] = [
    ("const v = { id: 1 } as Order;", 11),
    ("const v = {} as Order;", 11),
    ("const v = { id: 1 } as any;", 11),
    ("const v = { ...base } as Order;", 11),
    ("const v = { run() { return 1; } } as Handler;", 11),
    ("const v = [1, 2] as Item[];", 11),
    ("const v = [...items] as Item[];", 11),
    ("const v = [{ id: 1 }] as Row[];", 11),
    ("const v = [1] as any;", 11),
    ("const v = ({ id: 1 }) as Order;", 12),
    ("const v = ((([1]))) as Item[];", 14),
    ("const v = { id: 1 } as Wrapper<unknown>;", 11),
    ("const v = { id: 1 } as unknown[];", 11),
    ("const v = { id: 1 } as Order as Row;", 11),
    ("const v = [/* first */ 1] as Item[];", 11),
    ("send({ id: 1 } as Order);", 6),
    ("function f() { return { id: 1 } as Order; }", 23),
    ("const v = () => ({ id: 1 }) as Order;", 18),
    ("const v = flag ? { id: 1 } as Order : null;", 18),
    ("const v = { a: { b: 1 } as Inner } as const;", 16),
    ("class C { field = { id: 1 } as Order; }", 19),
    ("export default { id: 1 } as Order;", 16),
    ("const { a } = { a: 1 } as Order;", 15),
    (
        "values.reduce((acc, value) => acc, {} as Record<string, number>);",
        36,
    ),
];

#[test]
fn each_literal_that_as_asserts_is_a_finding_in_a_typescript_file_and_in_a_tsx_file() {
    // One file holds every source, one in each line, so one run of the binary reads them all.
    let source = FLAGGED.map(|(line, _)| format!("{line}\n")).concat();
    let places: Vec<(usize, usize)> = FLAGGED
        .iter()
        .enumerate()
        .map(|(index, (_, column))| (index + 1, *column))
        .collect();

    assert_findings_as("src/view.ts", &source, &places);
    assert_findings_as("src/view.tsx", &source, &places);
}

#[test]
fn a_literal_that_as_asserts_gives_one_finding_for_each_assertion_in_a_line() {
    assert_findings_as(
        "src/view.ts",
        "const v = [{ a: 1 } as A, { b: 2 } as B];\n",
        &[(1, 12), (1, 27)],
    );
}

/// Each source that holds a literal and gives no finding. Each is one line.
const CLEAN: [&str; 29] = [
    "const v = { id: 1 } as const;",
    "const v = [1, 2] as const;",
    "const v = ({ id: 1 }) as const;",
    "const v = (({ id: 1 })) as const;",
    "const v = {} as const;",
    "const v = { id: 1 } as unknown;",
    "const v = [1] as unknown;",
    "const v = ({ id: 1 }) as unknown;",
    "const v = [] as string[];",
    "const v = ([]) as string[];",
    "const v = [/* none */] as string[];",
    "const v: Order = { id: 1 };",
    "const v = { id: 1 } satisfies Order;",
    "const v = [1] satisfies number[];",
    "const v = ({ id: 1 } satisfies Order) as Order;",
    "const v = JSON.parse(text) as Order;",
    "const v = (cached ?? {}) as Order;",
    "const v = (flag ? { id: 1 } : { id: 2 }) as Order;",
    "const v = load({ id: 1 }) as Order;",
    "const v = new Order({ id: 1 }) as Order;",
    "const v = [{ id: 1 }][0] as Order;",
    "const v = { id: 1 }.id as number;",
    "const v = [1, 2].length as Size;",
    "const v = { id: 1 } as unknown as Order;",
    "const v = [1, 2] as unknown as Item[];",
    "const v = { id: value as number, rows: [row as Row] };",
    "const v = value as Order;",
    "import * as path from \"node:path\";",
    "export { order as renamed };",
];

#[test]
fn a_literal_that_as_does_not_assert_or_that_as_const_or_as_unknown_covers_gives_no_finding() {
    // One file holds every source, one in each line, so one run of the binary reads them all.
    assert_clean(&CLEAN.map(|line| format!("{line}\n")).concat());
}

#[test]
fn the_angle_bracket_form_is_a_finding_in_a_typescript_file_unless_its_type_is_const_or_unknown() {
    // One file holds every source, one in each line, so one run of the binary reads them all.
    let flagged = [
        ("const v = <Order>{ id: 1 };", 18),
        ("const v = <Item[]>[1];", 19),
        ("const v = <Order>{};", 18),
        ("const v = <any>{ id: 1 };", 16),
        ("const v = <Wrapper<unknown>>{ id: 1 };", 29),
        ("const v = <Order>({ id: 1 });", 19),
    ];
    let source = flagged.map(|(line, _)| format!("{line}\n")).concat();
    let places: Vec<(usize, usize)> = flagged
        .iter()
        .enumerate()
        .map(|(index, (_, column))| (index + 1, *column))
        .collect();
    assert_findings_as("src/view.ts", &source, &places);

    let clean = [
        "const v = <const>[1, 2];",
        "const v = <const>{ id: 1 };",
        "const v = <unknown>{ id: 1 };",
        "const v = <unknown>[1];",
        "const v = <Item[]>[];",
        "const v = <Order>load({ id: 1 });",
    ];
    assert_clean_as(
        "src/view.ts",
        &clean.map(|line| format!("{line}\n")).concat(),
    );
}

#[test]
fn a_literal_over_several_lines_is_a_finding_at_its_first_line() {
    assert_one_finding(
        "const wide = {\n  id: 1,\n  lines: [],\n} as Order;\n",
        1,
        14,
    );
}

#[test]
fn a_literal_inside_a_literal_that_as_const_covers_is_a_finding_of_its_own() {
    assert_one_finding(
        "const config = {\n  limits: { max: 5 } as Limits,\n  mode: \"fast\",\n} as const;\n",
        2,
        11,
    );
}

#[test]
fn a_literal_inside_a_literal_that_is_asserted_is_not_a_finding_of_its_own() {
    assert_one_finding("const v = [{ id: 1 }, { id: 2 }] as Row[];\n", 1, 11);
}

#[test]
fn a_literal_in_jsx_that_as_asserts_is_a_finding_at_the_literal() {
    assert_findings_as(
        "src/view.tsx",
        "const tip = <div style={{ \"--w\": 1 } as CSSProperties}>tip</div>;\n",
        &[(1, 25)],
    );
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(
        "// const a = { id: 1 } as Order;\n/* const b = [1] as T[]; */\nconst c = \"const d = { id: 1 } as Order\";\nconst e = `x ${\"[1] as T[]\"}`;\n",
    );
}

#[test]
fn a_literal_that_as_asserts_in_a_file_that_is_not_typescript_is_not_read() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/view.js", "const v = { id: 1 } as Order;\n");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no TypeScript file (test 4), and the other languages. The rule holds in
// TypeScript and TSX only: Java, C# and Rust have no assertion that switches off the check of a
// literal.

#[test]
fn a_rules_line_in_a_repository_with_no_typescript_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C13_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() -> Vec<u8> { vec![1] }\n");
    repo.track(
        "src/Order.java",
        "class Order {\n    Object[] read() { return (Object[]) new Object[] { 1 }; }\n}\n",
    );
    repo.track(
        "src/Order.cs",
        "class Order\n{\n    object Read() { return (object)new { Id = 1 }; }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The level of the rule, and the trial of a rule that joined `core` at edition 14. The rule
// recommends `report-only`, so with `core` reviewed at 14 it prints nothing unless a repository
// asks for report-only findings, and it never fails a build.

/// The note when `reviewed` is 13: C13 is on trial, and `reviewed` moves to 14.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 13. On trial, running report-only: no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_13_the_assertion_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(13, "");
    repo.track("src/view.ts", ONE_ASSERTION);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c13_line("report-only", "src/view.ts", 4, 22));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_14_the_assertion_is_a_report_only_finding_that_does_not_fail_and_there_is_no_note()
 {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/view.tsx", ONE_ASSERTION);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), secret_trial_note(14));
    assert_eq!(loud.status.code(), Some(0), "{}", stderr(&loud));
    assert_eq!(
        stdout(&loud),
        c13_line("report-only", "src/view.tsx", 4, 22)
    );
    assert_eq!(notes(&loud), secret_trial_note(14));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(13, C13_REQUIRED);
    repo.track("src/view.ts", ONE_ASSERTION);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c13_line("required", "src/view.ts", 4, 22));
    assert_eq!(notes(&output), secret_trial_note(13));
}

#[test]
fn in_a_repository_with_only_rust_java_and_csharp_files_the_rule_is_not_on_trial_and_no_note_names_it()
 {
    let repo = Repo::with_core_reviewed(13, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");
    repo.track("src/Order.cs", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(13).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 13; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_typescript_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(13, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(13));

    repo.dir
        .child("src/view.ts")
        .write_str(ONE_ASSERTION)
        .unwrap();
    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        TRIAL_NOTE.replace(
            ", no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its",
            ", no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its"
        )
    );
    assert_eq!(
        stdout(&check),
        c13_line("report-only", "src/view.ts", 4, 22)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 13; on trial: no-object-literal-assertion, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

// The explanation (test 6, and docs/design/language-rules.md, "The policy").

fn explain(name: &str) -> String {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    stdout(&output)
}

#[test]
fn explain_prints_the_pack_edition_level_and_languages_and_names_each_language_it_leaves_out() {
    let text = explain("no-object-literal-assertion");

    assert!(
        text.starts_with(
            "pack: core (edition 14); recommended level: report-only; languages: TypeScript, TSX\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-object-literal-assertion (C13)\n"),
        "{text}"
    );
    for language in ["Java", "Rust", "C#"] {
        assert!(text.contains(language), "{language}: {text}");
    }
}

#[test]
fn explain_core_lists_the_rule_at_edition_14_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C13 no-object-literal-assertion: recommended level report-only, edition 14; languages: TypeScript, TSX\n"
        ),
        "{text}"
    );
}
