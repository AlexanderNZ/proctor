//! Black-box tests of C6 `no-equals-without-hashcode` through `proctor check`, `proctor packs`
//! and `proctor explain` (docs/design/language-rules.md, "J5 `no-equals-without-hashcode`", and
//! "How we'll know it works", tests 2, 3, 4 and 6; J5 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 7.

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

const C6_REQUIRED: &str = "no-equals-without-hashcode = \"required\"";

const MESSAGE: &str = "this type overrides `equals` but not `hashCode`, so equal objects can have different hash codes";
const FIX: &str = "override `hashCode` from the same fields that `equals` compares";

const BAD_JAVA: &str = "src/rules/no_equals_without_hashcode/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_equals_without_hashcode/examples/java/good.java";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the name `equals`, which the finding starts at.
const BAD_JAVA_PLACES: [(usize, usize); 13] = [
    (15, 20),
    (24, 20),
    (38, 20),
    (51, 20),
    (64, 20),
    (77, 20),
    (94, 20),
    (112, 20),
    (127, 24),
    (136, 20),
    (151, 20),
    (159, 20),
    (170, 24),
];

/// The concise line of C6 at `level`, at `line` and `column` in `path`.
fn c6_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C6[no-equals-without-hashcode] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C6 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c6_line(level, path, *line, *column))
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
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// A class with `equals` and no `hashCode`: one C6 finding, at line 5, column 20.
const UNPAIRED: &str = "class Order {\n    private final int id = 1;\n\n    @Override\n    public boolean equals(Object other) {\n        return other instanceof Order o && o.id == id;\n    }\n}\n";

/// The same class with the pair: no finding.
const PAIRED: &str = "class Order {\n    private final int id = 1;\n\n    @Override\n    public boolean equals(Object other) {\n        return other instanceof Order o && o.id == id;\n    }\n\n    @Override\n    public int hashCode() {\n        return id;\n    }\n}\n";

/// Check one Java file with the rule on, and give the output.
fn check_java(source: &str) -> Output {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track("src/Order.java", source);
    repo.check(&[])
}

/// Assert that `source` gives no finding.
fn assert_clean(source: &str) {
    let output = check_java(source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{source}");
}

/// Assert that `source` gives one finding, at `line` and `column`.
fn assert_one_finding(source: &str, line: usize, column: usize) {
    let output = check_java(source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        c6_line("required", "src/Order.java", line, column),
        "{source}"
    );
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_equals_and_exits_1() {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track("src/Bad.java", &example(BAD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.java", &BAD_JAVA_PLACES)
    );
}

#[test]
fn a_copy_of_the_java_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track("src/Good.java", &example(GOOD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track("src/Order.java", UNPAIRED);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this type overrides `equals` without `hashCode`"),
        "{text}"
    );
    assert!(
        text.contains("add a `hashCode` that uses the same fields as `equals`"),
        "{text}"
    );
    assert!(text.contains("src/Order.java:5"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_name_covers_the_finding() {
    // The finding starts at the name of the method, so the allow sits on the line above it.
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track(
        "src/Order.java",
        &UNPAIRED.replacen(
            "    @Override\n",
            "    @Override\n    // proctor: allow no-equals-without-hashcode: the superclass hashes it\n",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn a_class_with_both_methods_gives_no_finding() {
    assert_clean(PAIRED);
}

#[test]
fn a_class_with_equals_and_no_hashcode_is_a_finding_at_the_name_of_the_method() {
    assert_one_finding(UNPAIRED, 5, 20);
}

#[test]
fn a_record_with_equals_and_no_hashcode_is_a_finding() {
    assert_one_finding(
        "record Money(long cents) {\n    public boolean equals(Object other) {\n        return true;\n    }\n}\n",
        2,
        20,
    );
}

#[test]
fn a_record_that_declares_neither_method_gives_no_finding() {
    assert_clean("record Money(long cents) {}\n");
}

#[test]
fn a_record_with_both_methods_gives_no_finding() {
    assert_clean(
        "record Money(long cents) {\n    public boolean equals(Object other) {\n        return true;\n    }\n\n    public int hashCode() {\n        return 1;\n    }\n}\n",
    );
}

#[test]
fn a_final_parameter_and_a_full_name_of_object_are_the_same_parameter() {
    for parameter in [
        "final Object other",
        "java.lang.Object other",
        "@Nullable Object other",
    ] {
        assert_one_finding(
            &format!(
                "class Order {{\n    public boolean equals({parameter}) {{\n        return true;\n    }}\n}}\n"
            ),
            2,
            20,
        );
    }
}

#[test]
fn an_overload_with_another_parameter_type_gives_no_finding() {
    for parameter in ["Order other", "Object[] other", "T other", "String other"] {
        assert_clean(&format!(
            "class Order<T> {{\n    public boolean equals({parameter}) {{\n        return true;\n    }}\n}}\n"
        ));
    }
}

#[test]
fn a_method_named_equals_with_no_parameter_or_two_or_a_varargs_gives_no_finding() {
    for parameters in [
        "",
        "Object a, Object b",
        "Object... others",
        "Object a, Object... rest",
    ] {
        assert_clean(&format!(
            "class Order {{\n    public boolean equals({parameters}) {{\n        return true;\n    }}\n}}\n"
        ));
    }
}

#[test]
fn an_abstract_equals_with_no_body_gives_no_finding() {
    assert_clean("abstract class Order {\n    public abstract boolean equals(Object other);\n}\n");
}

#[test]
fn an_interface_that_declares_equals_gives_no_finding() {
    assert_clean("interface Order {\n    boolean equals(Object other);\n}\n");
}

#[test]
fn a_hashcode_with_a_parameter_is_not_the_hashcode_of_object() {
    assert_one_finding(
        "class Order {\n    public boolean equals(Object other) {\n        return true;\n    }\n\n    public int hashCode(int seed) {\n        return seed;\n    }\n}\n",
        2,
        20,
    );
}

#[test]
fn an_abstract_hashcode_counts_as_declared() {
    assert_clean(
        "abstract class Order {\n    public boolean equals(Object other) {\n        return true;\n    }\n\n    public abstract int hashCode();\n}\n",
    );
}

#[test]
fn a_nested_class_is_judged_by_its_own_body() {
    // The outer class has the pair, and the inner class has `equals` alone: one finding.
    assert_one_finding(
        "class Outer {\n    public int hashCode() {\n        return 1;\n    }\n\n    static class Inner {\n        public boolean equals(Object other) {\n            return true;\n        }\n    }\n}\n",
        7,
        24,
    );
    // The inner class has the pair, and the outer class has `equals` alone: one finding.
    assert_one_finding(
        "class Outer {\n    public boolean equals(Object other) {\n        return true;\n    }\n\n    static class Inner {\n        public int hashCode() {\n            return 1;\n        }\n    }\n}\n",
        2,
        20,
    );
}

#[test]
fn an_anonymous_class_with_equals_is_not_read() {
    assert_clean(
        "class Order {\n    Object make() {\n        return new Object() {\n            public boolean equals(Object other) {\n                return true;\n            }\n        };\n    }\n}\n",
    );
}

#[test]
fn a_call_of_equals_is_no_finding() {
    assert_clean(
        "class Order {\n    boolean same(Object a, Object b) {\n        return a.equals(b);\n    }\n}\n",
    );
}

// A repository with no Java file (test 4). The rule holds in Java only: C#'s `Equals` without
// `GetHashCode` is compiler warning CS0659, TypeScript has no hash protocol, and Rust's
// `PartialEq` without `Hash` is legal.

#[test]
fn a_rules_line_in_a_repository_with_no_java_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn an_equals_without_gethashcode_in_a_csharp_file_is_no_finding_because_the_rule_has_no_pattern() {
    let repo = Repo::with_rules(C6_REQUIRED);
    repo.track(
        "src/Order.cs",
        "class Order {\n    public override bool Equals(object other) {\n        return true;\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The trial of a rule that joined `core` at edition 7.

/// The note when `reviewed` is 6: C6 is on trial alone, and `reviewed` moves to 7.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 6. On trial, running report-only: no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_6_the_equals_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(6, "");
    repo.track("src/Order.java", UNPAIRED);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c6_line("report-only", "src/Order.java", 5, 20)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_7_the_equals_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(7, "");
    repo.track("src/Order.java", UNPAIRED);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c6_line("required", "src/Order.java", 5, 20)
    );
    assert_eq!(notes(&output), secret_trial_note(7));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(6, C6_REQUIRED);
    repo.track("src/Order.java", UNPAIRED);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c6_line("required", "src/Order.java", 5, 20)
    );
    assert_eq!(notes(&output), secret_trial_note(6));
}

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(6, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(6));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 6; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(6, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(6));

    repo.dir
        .child("src/Order.java")
        .write_str(UNPAIRED)
        .unwrap();
    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        TRIAL_NOTE.replace(
            ", no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its",
            ", no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert_eq!(
        stdout(&check),
        c6_line("report-only", "src/Order.java", 5, 20)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 6; on trial: no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
fn explain_prints_the_pack_edition_level_and_language_and_names_each_language_it_leaves_out() {
    let text = explain("no-equals-without-hashcode");

    assert!(
        text.starts_with(
            "pack: core (edition 7); recommended level: required; languages: Java\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-equals-without-hashcode (C6)\n"),
        "{text}"
    );
    for language in ["C#", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    assert!(text.contains("CS0659"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_7_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C6 no-equals-without-hashcode: recommended level required, edition 7; languages: Java\n"
        ),
        "{text}"
    );
}
