//! Black-box tests of C16 `no-return-null-collection` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/values-and-secrets.md, "V1 `no-return-null-collection`", and
//! "How we'll know it works", tests 1 to 3, 5 and 7; V1 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 1), and `tests/rule_speed.rs` holds the speed guard (test 6). These tests check what a
//! user sees: the places of the findings, the shapes of the "Flagged" and "Not flagged" columns,
//! the trial of a rule that joined `core` at edition 17, and the explanation.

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

const C16_REQUIRED: &str = "no-return-null-collection = \"required\"";

const MESSAGE: &str = "this returns null where its callers expect a collection";
const FIX: &str = "return an empty one, or throw";

const BAD_JAVA: &str = "src/rules/no_return_null_collection/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_return_null_collection/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_return_null_collection/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_return_null_collection/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_return_null_collection/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_return_null_collection/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_return_null_collection/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_return_null_collection/examples/tsx/good.tsx";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column of the word `return`, or, for an expression body, the column of `=>` in C# and of
// the expression after `=>` in TypeScript.
const BAD_JAVA_PLACES: [(usize, usize); 44] = [
    (11, 26),
    (12, 29),
    (15, 37),
    (16, 35),
    (17, 37),
    (18, 41),
    (19, 32),
    (22, 40),
    (23, 37),
    (24, 28),
    (25, 26),
    (26, 38),
    (27, 44),
    (28, 35),
    (29, 47),
    (30, 53),
    (31, 30),
    (32, 30),
    (35, 39),
    (36, 40),
    (37, 34),
    (38, 46),
    (39, 34),
    (40, 43),
    (41, 55),
    (42, 43),
    (45, 23),
    (46, 52),
    (47, 59),
    (48, 55),
    (52, 40),
    (55, 56),
    (59, 9),
    (63, 9),
    (67, 55),
    (68, 50),
    (69, 52),
    (70, 63),
    (71, 92),
    (77, 17),
    (84, 17),
    (96, 36),
    (104, 31),
    (109, 39),
];

const BAD_CS_PLACES: [(usize, usize); 37] = [
    (11, 33),
    (12, 37),
    (13, 46),
    (16, 46),
    (17, 45),
    (18, 35),
    (19, 61),
    (20, 49),
    (21, 62),
    (22, 69),
    (23, 40),
    (24, 47),
    (25, 32),
    (26, 52),
    (27, 38),
    (28, 34),
    (29, 34),
    (32, 50),
    (33, 75),
    (34, 81),
    (35, 58),
    (40, 9),
    (45, 9),
    (49, 37),
    (50, 78),
    (55, 15),
    (60, 13),
    (63, 61),
    (66, 44),
    (67, 51),
    (68, 78),
    (69, 57),
    (70, 53),
    (75, 29),
    (86, 17),
    (97, 17),
    (108, 42),
];

const BAD_TS_PLACES: [(usize, usize); 35] = [
    (7, 39),
    (8, 55),
    (9, 48),
    (10, 63),
    (11, 39),
    (12, 55),
    (13, 47),
    (14, 63),
    (15, 49),
    (19, 3),
    (23, 3),
    (27, 3),
    (31, 52),
    (32, 48),
    (33, 56),
    (34, 87),
    (35, 71),
    (36, 60),
    (39, 23),
    (40, 31),
    (41, 42),
    (42, 35),
    (43, 37),
    (44, 33),
    (48, 23),
    (49, 29),
    (53, 56),
    (54, 57),
    (55, 73),
    (56, 65),
    (57, 67),
    (63, 7),
    (70, 7),
    (79, 32),
    (90, 27),
];

const BAD_TSX_PLACES: [(usize, usize); 9] = [
    (11, 3),
    (15, 45),
    (16, 49),
    (22, 5),
    (28, 3),
    (33, 3),
    (37, 3),
    (42, 25),
    (52, 3),
];

/// The concise line of C16 at `level`, at `line` and `column` in `path`.
fn c16_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C16[no-return-null-collection] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C16 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c16_line(level, path, *line, *column))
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

/// Whether the extension of `path` is one of `extensions`.
fn extension_is(path: &str, extensions: &[&str]) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| extensions.iter().any(|extension| found == *extension))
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

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path}\n{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{path}\n{source}");
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings(path: &str, source: &str, places: &[(usize, usize)]) {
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

/// Assert that `source`, as a TypeScript file and as a TSX file, gives one finding for each of
/// `places`.
fn assert_ts_findings(source: &str, places: &[(usize, usize)]) {
    assert_findings("src/view.ts", source, places);
    assert_findings("src/view.tsx", source, places);
}

/// Assert that `source`, as a TypeScript file and as a TSX file, gives no finding.
fn assert_ts_clean(source: &str) {
    assert_clean("src/view.ts", source);
    assert_clean("src/view.tsx", source);
}

// The examples, through the binary (test 3).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_return_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/Bad.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_return_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/Bad.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_return_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/bad.ts", &BAD_TS_PLACES);
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_return_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/bad.tsx", &BAD_TSX_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track("src/main/java/com/example/Good.java", &example(GOOD_JAVA));
    repo.track("src/Orders/Good.cs", &example(GOOD_CS));
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track(
        "src/Orders.java",
        "class Orders {\n    List<String> open() { return null; }\n}\n",
    );

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this returns null from a method whose callers expect a collection, an array or an `Optional`"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "return an empty one, or throw; if callers must be able to tell 'none' from 'empty', say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/Orders.java:2"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_return_covers_the_finding() {
    assert_clean(
        "src/Orders.java",
        "class Orders {\n    List<String> open() {\n        // proctor: allow no-return-null-collection: null means not given here\n        return null;\n    }\n}\n",
    );
}

#[test]
fn the_fingerprint_holds_the_matched_statement_so_two_returns_of_one_method_differ() {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track(
        "src/Orders.java",
        "class Orders {
    List<String> open(boolean found) {
        if (found) {
            return null;
        }
        return found ? items : null;
    }
}
",
    );

    let output = repo.check(&["--format", "jsonl"]);

    let prints: Vec<String> = stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            finding["fingerprint"].as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(prints.len(), 2, "{prints:?}");
    assert_ne!(prints[0], prints[1]);
    assert!(prints.iter().all(|print| print.len() == 64));
}

// The shapes of the table of the design. A column is worked out from the source text.

#[test]
fn a_return_in_a_lambda_is_the_lambdas_and_a_return_after_it_is_the_methods() {
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    List<String> open() {\n        Supplier<String> none = () -> { return null; };\n        return null;\n    }\n}\n",
        &[(4, 9)],
    );
}

#[test]
fn the_method_of_an_anonymous_class_is_judged_by_its_own_type_and_not_by_the_method_around_it() {
    assert_clean(
        "src/Orders.java",
        "class Orders {\n    List<String> open() {\n        Object helper = new Object() {\n            String name() {\n                return null;\n            }\n        };\n        return List.of();\n    }\n}\n",
    );
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    void run() {\n        Object helper = new Object() {\n            List<String> inner() {\n                return null;\n            }\n        };\n    }\n}\n",
        &[(5, 17)],
    );
}

#[test]
fn a_java_method_that_says_nullable_is_not_flagged_and_one_that_says_non_null_is() {
    for annotation in [
        "@Nullable",
        "@CheckForNull",
        "@javax.annotation.Nullable",
        "@org.jetbrains.annotations.Nullable",
    ] {
        assert_clean(
            "src/Orders.java",
            &format!(
                "class Orders {{\n    {annotation}\n    List<String> open() {{\n        return null;\n    }}\n}}\n"
            ),
        );
    }
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    @NonNull\n    List<String> open() {\n        return null;\n    }\n}\n",
        &[(4, 9)],
    );
}

#[test]
fn a_java_future_of_a_collection_is_flagged_and_a_future_of_something_else_or_of_a_declared_none_is_not()
 {
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    CompletableFuture<List<String>> open() {\n        return null;\n    }\n}\n",
        &[(3, 9)],
    );
    for returned in [
        "CompletableFuture<String>",
        "CompletableFuture<@Nullable List<String>>",
        "Future<List<String>>",
        "Supplier<List<String>>",
    ] {
        assert_clean(
            "src/Orders.java",
            &format!(
                "class Orders {{\n    {returned} open() {{\n        return null;\n    }}\n}}\n"
            ),
        );
    }
}

#[test]
fn a_return_that_starts_on_one_line_and_ends_on_the_next_is_a_finding_at_the_word_return() {
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    List<String> open() {\n        return\n            null;\n    }\n}\n",
        &[(3, 9)],
    );
}

#[test]
fn two_returns_of_null_in_one_method_give_two_findings() {
    assert_findings(
        "src/Orders.java",
        "class Orders {\n    List<String> open(boolean found) {\n        if (found) {\n            return null;\n        }\n        return null;\n    }\n}\n",
        &[(4, 13), (6, 9)],
    );
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(
        "src/Orders.java",
        "class Orders {\n    // List<String> open() { return null; }\n    /* List<String> open() { return null; } */\n    String text = \"List<String> open() { return null; }\";\n}\n",
    );
    assert_ts_clean(
        "// function f(): string[] { return null; }\n/* const g = (): string[] => null; */\nconst a = \"function f(): string[] { return null; }\";\n",
    );
}

#[test]
fn a_csharp_expression_body_is_a_finding_at_its_arrow_and_a_lambda_is_never_judged() {
    assert_findings(
        "src/Orders.cs",
        "class Orders\n{\n    public int[] Open() => null;\n}\n",
        &[(3, 25)],
    );
    assert_clean(
        "src/Orders.cs",
        "class Orders\n{\n    public List<int> Open()\n    {\n        Func<string> none = () => null;\n        return new List<int>();\n    }\n}\n",
    );
}

#[test]
fn a_csharp_nullable_type_a_nullable_task_and_a_task_of_a_nullable_type_are_not_flagged() {
    for returned in [
        "List<int>?",
        "int[]?",
        "Task<List<int>?>",
        "Task<List<int>>?",
    ] {
        assert_clean(
            "src/Orders.cs",
            &format!(
                "class Orders\n{{\n    {returned} Open()\n    {{\n        return null;\n    }}\n}}\n"
            ),
        );
    }
    assert_findings(
        "src/Orders.cs",
        "class Orders\n{\n    Task<List<int>> Open()\n    {\n        return null;\n    }\n}\n",
        &[(5, 9)],
    );
}

#[test]
fn a_csharp_attribute_that_says_none_exempts_the_member_and_another_attribute_does_not() {
    for attribute in [
        "[CanBeNull]",
        "[return: MaybeNull]",
        "[JetBrains.Annotations.CanBeNull]",
    ] {
        assert_clean(
            "src/Orders.cs",
            &format!(
                "class Orders\n{{\n    {attribute}\n    List<int> Open()\n    {{\n        return null;\n    }}\n}}\n"
            ),
        );
    }
    assert_findings(
        "src/Orders.cs",
        "class Orders\n{\n    [Obsolete]\n    List<int> Open()\n    {\n        return null;\n    }\n}\n",
        &[(6, 9)],
    );
}

#[test]
fn a_csharp_getter_is_judged_by_the_type_of_its_property_and_a_local_function_by_its_own() {
    assert_findings(
        "src/Orders.cs",
        "class Orders\n{\n    List<int> Open\n    {\n        get\n        {\n            return null;\n        }\n    }\n}\n",
        &[(7, 13)],
    );
    assert_clean(
        "src/Orders.cs",
        "class Orders\n{\n    public List<int> Open()\n    {\n        string Name()\n        {\n            return null;\n        }\n        return new List<int>();\n    }\n}\n",
    );
}

#[test]
fn a_typescript_union_with_null_or_undefined_a_promise_of_one_and_no_written_type_are_not_flagged()
{
    for returned in [
        ": string[] | null",
        ": string[] | undefined",
        ": Promise<string[] | null>",
        ": Promise<string[]> | null",
        "",
    ] {
        assert_ts_clean(&format!(
            "function open(){returned} {{\n  return null;\n}}\n"
        ));
    }
}

#[test]
fn a_typescript_function_that_returns_a_collection_is_a_finding_at_return_for_null_and_for_undefined()
 {
    assert_ts_findings(
        "function open(): string[] {\n  return null;\n}\n\nfunction close(): Set<string> {\n  return undefined;\n}\n",
        &[(2, 3), (6, 3)],
    );
    assert_ts_findings(
        "async function open(): Promise<string[]> {\n  return null;\n}\n",
        &[(2, 3)],
    );
}

#[test]
fn a_typescript_expression_body_is_a_finding_at_the_body_and_an_arrow_with_no_type_is_not_judged() {
    assert_ts_findings("const open = (): string[] => null;\n", &[(1, 30)]);
    assert_ts_clean(
        "function open(): string[] {\n  const none = () => null;\n  const alsoNone = () => { return undefined; };\n  return [];\n}\n",
    );
}

#[test]
fn a_typescript_function_inside_a_function_is_judged_by_its_own_type() {
    assert_ts_clean(
        "function open(): string[] {\n  function inner(): number | null {\n    return null;\n  }\n  return [];\n}\n",
    );
    assert_ts_findings(
        "function open(): number {\n  function inner(): string[] {\n    return null;\n  }\n  return 1;\n}\n",
        &[(3, 5)],
    );
}

#[test]
fn a_javascript_file_and_a_rust_file_are_not_read() {
    let repo = Repo::with_rules(C16_REQUIRED);
    repo.track("src/view.js", "function open() { return null; }\n");
    repo.track(
        "src/lib.rs",
        "pub fn open() -> Vec<String> { Vec::new() }\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The levels, the trial and the packs (test 7).

/// The note when `reviewed` is 16 and a Java or C# file is checked: C17 `no-float-literal-equality`
/// (edition 18) and C18 `no-assertion-side-effects` (edition 19) are on trial too.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 16. On trial, running report-only: no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is `reviewed`, which is past the edition of C16, and a TypeScript or
/// TSX file is checked: C17 `no-float-literal-equality` (edition 18) is on trial alone.
fn later_rule_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

/// The note when `reviewed` is `reviewed`, which is past the edition of C16, and a Java or C# file
/// is checked: C17 and C18 `no-assertion-side-effects` (edition 19) are on trial.
fn later_rules_note(reviewed: u32) -> String {
    later_rule_note(reviewed).replace(". See its", ", no-assertion-side-effects. See its")
}

const ONE_RETURN: &str =
    "class Orders {\n    List<String> open() {\n        return null;\n    }\n}\n";

#[test]
fn with_core_reviewed_at_16_the_return_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(16, "");
    repo.track("src/Orders.java", ONE_RETURN);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c16_line("report-only", "src/Orders.java", 3, 9)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_17_the_return_is_a_required_finding_and_the_note_names_the_later_rules() {
    let repo = Repo::with_core_reviewed(17, "");
    repo.track("src/Orders.java", ONE_RETURN);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        c16_line("required", "src/Orders.java", 3, 9)
    );
    assert_eq!(notes(&output), later_rules_note(17));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(16, C16_REQUIRED);
    repo.track("src/Orders.java", ONE_RETURN);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c16_line("required", "src/Orders.java", 3, 9)
    );
    assert_eq!(notes(&output), later_rules_note(16));
}

#[test]
fn a_file_of_each_language_of_the_rule_puts_it_on_trial_and_a_rust_file_does_not() {
    for (path, text) in [
        ("src/Orders.java", "class Orders {}\n"),
        ("src/view.ts", "export const order = 1;\n"),
        ("src/view.tsx", "export const order = 1;\n"),
        ("src/Orders.cs", "class Orders {}\n"),
    ] {
        let repo = Repo::with_core_reviewed(16, "");
        repo.track(path, text);

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stderr(&output));
        // C18 is on trial in Java and C# only.
        let expected = if extension_is(path, &["java", "cs"]) {
            TRIAL_NOTE.to_owned()
        } else {
            TRIAL_NOTE.replace(", no-assertion-side-effects", "")
        };
        assert_eq!(notes(&output), expected, "{path}");
    }

    let repo = Repo::with_core_reviewed(16, "");
    repo.track(
        "src/lib.rs",
        "pub fn open() -> Vec<String> { Vec::new() }\n",
    );
    let output = repo.check(&[]);
    assert_eq!(
        notes(&output),
        later_rule_note(16),
        "Rust has no pattern for the rule"
    );
    let packs = repo.run("packs", &[]);
    assert!(
        !stdout(&packs).contains("no-return-null-collection"),
        "{}",
        stdout(&packs)
    );
}

// The explanation (test 5, and docs/design/language-rules.md, "The policy").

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
fn explain_prints_the_pack_edition_level_and_languages_and_says_why_rust_has_no_pattern() {
    let text = explain("no-return-null-collection");

    assert!(
        text.starts_with(
            "pack: core (edition 17); recommended level: required; languages: Java, TypeScript, TSX, C#\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-return-null-collection (C16)\n"),
        "{text}"
    );
    assert!(
        text.contains("## Why Rust has no pattern\n\nRust has no `null`."),
        "{text}"
    );
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_17_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C16 no-return-null-collection: recommended level required, edition 17; languages: Java, TypeScript, TSX, C#\n"
        ),
        "{text}"
    );
}
