//! Black-box tests of C12 `no-any-return-type` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "TS2 `no-any-return-type`", and "How we'll
//! know it works", tests 2, 3, 4, 6 and 8; TS2 was the working name of the rule). Each test makes
//! a throwaway git repository, runs the built binary in it, and reads stdout, stderr, the exit
//! code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 13.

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

const C12_REQUIRED: &str = "no-any-return-type = \"required\"";

const MESSAGE: &str = "this function returns `any`, so its callers lose type checking";
const FIX: &str = "declare the type it returns, or `unknown`";

const BAD_TS: &str = "src/rules/no_any_return_type/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_any_return_type/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_any_return_type/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_any_return_type/examples/tsx/good.tsx";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column of the name of the function, or of the start of an arrow function or a function
// expression, which the finding starts at.
const BAD_TS_PLACES: [(usize, usize); 33] = [
    (6, 17),
    (10, 10),
    (14, 23),
    (18, 17),
    (22, 16),
    (27, 17),
    (28, 17),
    (33, 18),
    (37, 3),
    (41, 17),
    (45, 17),
    (49, 3),
    (53, 3),
    (57, 3),
    (62, 3),
    (67, 3),
    (68, 3),
    (75, 12),
    (76, 12),
    (81, 3),
    (82, 3),
    (87, 3),
    (92, 3),
    (95, 9),
    (101, 22),
    (102, 23),
    (103, 22),
    (104, 23),
    (107, 22),
    (112, 34),
    (115, 21),
    (122, 19),
    (129, 7),
];

const BAD_TSX_PLACES: [(usize, usize); 10] = [
    (8, 17),
    (12, 22),
    (16, 21),
    (20, 23),
    (25, 17),
    (31, 16),
    (32, 18),
    (40, 3),
    (44, 3),
    (50, 3),
];

/// The concise line of C12 at `level`, at `line` and `column` in `path`.
fn c12_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C12[no-any-return-type] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C12 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c12_line(level, path, *line, *column))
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

/// One function that returns `any`: one C12 finding, at line 4, column 17.
const ONE_ANY: &str = "export function size(name: string): number {\n  return name.length;\n}\nexport function read(text: string): any {\n  return JSON.parse(text);\n}\n";

/// The line and column of the function in [`ONE_ANY`].
const ONE_ANY_PLACE: (usize, usize) = (4, 17);

/// Check one file, `path`, with the rule on, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C12_REQUIRED);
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
fn a_copy_of_the_typescript_bad_example_reports_every_marked_function_and_exits_1() {
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track("src/bad.ts", &example(BAD_TS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.ts", &BAD_TS_PLACES)
    );
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_function_and_exits_1() {
    let repo = Repo::with_rules(C12_REQUIRED);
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
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track("src/view.ts", ONE_ANY);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this function is declared to return `any`"),
        "{text}"
    );
    assert!(
        text.contains(
            "declare the precise type it returns, or `unknown` and let the caller narrow it"
        ),
        "{text}"
    );
    assert!(text.contains("src/view.ts:4"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_function_covers_the_finding() {
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track(
        "src/view.ts",
        &ONE_ANY.replacen(
            "export function read",
            "// proctor: allow no-any-return-type: the library types it so\nexport function read",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn a_function_that_returns_any_is_a_finding_at_its_name_in_a_typescript_file_and_in_a_tsx_file() {
    assert_one_finding(ONE_ANY, ONE_ANY_PLACE.0, ONE_ANY_PLACE.1);
}

/// Each place where a function is written, with `{}` where the return type goes, and the column
/// of the finding. Each line holds one function. The finding is at the name, or at the start of
/// an arrow function or a function expression.
const FORMS: [(&str, usize); 23] = [
    ("function f(): {} { return null; }", 10),
    ("export function f(): {} { return null; }", 17),
    ("function f(a: string): {};", 10),
    ("declare function f(): {};", 18),
    ("class C { m(): {} { return null; } }", 11),
    ("class C { static m(): {} { return null; } }", 18),
    ("class C { private m(): {} { return null; } }", 19),
    ("class C { m(): {}; }", 11),
    ("class C { #m(): {} { return null; } }", 11),
    ("class C { \"a b\"(): {} { return null; } }", 11),
    ("class C { [k](): {} { return null; } }", 11),
    ("abstract class C { abstract m(): {}; }", 29),
    ("interface I { m(): {}; }", 15),
    ("type T = { m(): {}; };", 12),
    ("const f = (): {} => null;", 11),
    ("const f = async (): {} => null;", 11),
    ("const f = <T,>(x: T): {} => null;", 11),
    ("const f = function (): {} { return null; };", 11),
    ("const f = function named(): {} { return null; };", 11),
    ("const o = { m(): {} { return null; } };", 13),
    ("const o = { async m(): {} { return null; } };", 19),
    ("foo((): {} => null);", 5),
    ("foo(function (): {} { return null; });", 5),
];

/// The source that holds [`FORMS`] with `return_type`, one in each line, and the place of each.
fn forms_with(return_type: &str) -> (String, Vec<(usize, usize)>) {
    let lines: Vec<String> = FORMS
        .iter()
        .map(|(form, _)| form.replace("{}", return_type))
        .collect();
    let places = FORMS
        .iter()
        .enumerate()
        .map(|(index, (_, column))| (index + 1, *column))
        .collect();
    (lines.join("\n") + "\n", places)
}

#[test]
fn any_and_promise_of_any_are_findings_in_each_form_of_a_function() {
    for return_type in ["any", "Promise<any>"] {
        let (source, places) = forms_with(return_type);

        assert_findings_as("src/view.ts", &source, &places);
        assert_findings_as("src/view.tsx", &source, &places);
    }
}

#[test]
fn a_return_type_that_is_not_any_or_promise_of_any_gives_no_finding_in_each_form() {
    for return_type in [
        "unknown",
        "Promise<unknown>",
        "any[]",
        "Promise<any[]>",
        "Record<string, any>",
        "any | null",
        "Promise<any> | null",
        "Promise<void>",
        "Observable<any>",
        "() => any",
    ] {
        let (source, _) = forms_with(return_type);

        assert_clean_as("src/view.ts", &source);
        assert_clean_as("src/view.tsx", &source);
    }
}

#[test]
fn a_function_type_that_returns_any_is_not_a_finding() {
    assert_clean(
        "type Handler = () => any;\ntype Later = (x: string) => Promise<any>;\ntype Maker = new () => any;\nfunction on(cb: () => any, other: (x: number) => any): void {}\nconst h: () => any = () => 1;\ninterface Events { on(cb: (payload: unknown) => any): void; handlers: Array<() => any>; }\n",
    );
}

#[test]
fn a_function_with_no_written_return_type_is_not_a_finding() {
    assert_clean(
        "function f(x: string) { return JSON.parse(x); }\nconst g = (x: string) => JSON.parse(x);\nconst h = function (x: string) { return JSON.parse(x); };\nclass C { m() { return 1; } n(); }\ninterface I { m(); }\nconst o = { m() { return 1; } };\n",
    );
}

#[test]
fn an_any_that_is_not_a_return_type_gives_no_finding() {
    assert_clean(
        "function f(a: any, b: Promise<any>): void {}\nlet x: any;\nconst y: Promise<any> = fetch(\"u\");\nconst z = useState<any>(null);\ninterface I { payload: any; later: Promise<any>; }\nclass C { field: any = 1; }\n",
    );
}

#[test]
fn a_function_that_returns_a_function_type_is_judged_by_its_own_return_type() {
    assert_clean("function f(): () => any { return () => 1; }\n");
    assert_findings_as(
        "src/view.ts",
        "function f(): any { return () => 1; }\nfunction g(): () => any { return () => 1; }\n",
        &[(1, 10)],
    );
}

#[test]
fn a_function_inside_a_function_that_returns_any_is_a_finding_of_its_own() {
    assert_findings_as(
        "src/view.ts",
        "function outer(): any {\n  function inner(): any {\n    return 1;\n  }\n  return inner();\n}\n",
        &[(1, 10), (2, 12)],
    );
}

#[test]
fn a_decorated_method_is_a_finding_at_its_name_and_not_at_its_decorator() {
    assert_findings_as(
        "src/view.ts",
        "class C {\n  @memoize()\n  read(): any {\n    return 1;\n  }\n}\n",
        &[(3, 3)],
    );
}

#[test]
fn an_arrow_function_over_several_lines_is_a_finding_at_its_first_line() {
    assert_one_finding("const wide = (\n  a: string,\n): any => a;\n", 1, 14);
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(
        "// function f(): any {}\n/* const g = (): any => 1; */\nconst a = \"function f(): any\";\nconst b = `h(): ${\"any\"}`;\n",
    );
}

#[test]
fn two_functions_in_one_line_give_two_findings() {
    assert_findings_as(
        "src/view.ts",
        "const a = [(): any => 1, (): any => 2];\n",
        &[(1, 12), (1, 26)],
    );
}

#[test]
fn a_function_that_returns_any_in_a_file_that_is_not_typescript_is_not_read() {
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track("src/view.js", "function f(): any { return 1; }\n");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no TypeScript file (test 4), and the other languages. The rule holds in
// TypeScript and TSX only: Java and Rust have no `any`, and no source backs a rule for the
// `dynamic` type of C# yet.

#[test]
fn a_rules_line_in_a_repository_with_no_typescript_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C12_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track(
        "src/Order.java",
        "class Order {\n    Object read() { return null; }\n}\n",
    );
    repo.track(
        "src/Order.cs",
        "class Order\n{\n    dynamic Read() { return null; }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 13.

/// The note when `reviewed` is 12: C12 and the later C13 `no-object-literal-assertion` (edition 14)
/// are on trial, and `reviewed` moves to 14. A TypeScript file puts both on trial.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 12. On trial, running report-only: no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 12 and a `[rules]` line names C12: only C13 is on trial.
const TRIAL_NOTE_C13_ONLY: &str = "proctor: core is at edition 19 and you reviewed edition 12. On trial, running report-only: no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_12_the_function_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(12, "");
    repo.track("src/view.ts", ONE_ANY);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c12_line("report-only", "src/view.ts", 4, 17));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_14_the_function_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note()
 {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/view.tsx", ONE_ANY);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c12_line("required", "src/view.tsx", 4, 17));
    assert_eq!(notes(&output), secret_trial_note(14));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(12, C12_REQUIRED);
    repo.track("src/view.ts", ONE_ANY);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c12_line("required", "src/view.ts", 4, 17));
    assert_eq!(notes(&output), TRIAL_NOTE_C13_ONLY);
}

#[test]
fn in_a_repository_with_only_rust_java_and_csharp_files_the_rule_is_not_on_trial_and_no_note_names_it()
 {
    let repo = Repo::with_core_reviewed(12, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");
    repo.track("src/Order.cs", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(12).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 12; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_typescript_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(12, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(12));

    repo.dir.child("src/view.ts").write_str(ONE_ANY).unwrap();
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
        c12_line("report-only", "src/view.ts", 4, 17)
    );
    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 12; on trial: no-any-return-type, no-object-literal-assertion, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality\n"),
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
    let text = explain("no-any-return-type");

    assert!(
        text.starts_with(
            "pack: core (edition 13); recommended level: required; languages: TypeScript, TSX\n\n"
        ),
        "{text}"
    );
    assert!(text.contains("\n# no-any-return-type (C12)\n"), "{text}");
    for language in ["Java", "Rust", "C#"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_13_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C12 no-any-return-type: recommended level required, edition 13; languages: TypeScript, TSX\n"
        ),
        "{text}"
    );
}
