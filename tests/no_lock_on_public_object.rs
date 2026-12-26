//! Black-box tests of C8 `no-lock-on-public-object` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "CS2 `no-lock-on-public-object`", and "How
//! we'll know it works", tests 2, 3, 4 and 6; CS2 was the working name of the rule). Each test
//! makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr, the
//! exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 9.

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

const C8_REQUIRED: &str = "no-lock-on-public-object = \"required\"";

const MESSAGE: &str = "this `lock` uses an object that code outside the class can lock too";
const FIX: &str = "lock a private `readonly` field that holds a new object";

const BAD_CSHARP: &str = "src/rules/no_lock_on_public_object/examples/csharp/bad.cs";
const GOOD_CSHARP: &str = "src/rules/no_lock_on_public_object/examples/csharp/good.cs";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the `lock` keyword, which the finding starts at.
const BAD_CSHARP_PLACES: [(usize, usize); 17] = [
    (14, 9),
    (22, 9),
    (27, 9),
    (35, 9),
    (43, 9),
    (51, 9),
    (59, 9),
    (67, 9),
    (75, 9),
    (86, 13),
    (96, 9),
    (100, 9),
    (110, 13),
    (122, 13),
    (134, 13),
    (145, 13),
    (156, 9),
];

/// The concise line of C8 at `level`, at `line` and `column` in `path`.
fn c8_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C8[no-lock-on-public-object] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C8 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c8_line(level, path, *line, *column))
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

/// One `lock (this)`: one C8 finding, at line 7, column 9.
const LOCK_ON_THIS: &str = "public class Orders\n{\n    private int count;\n\n    public void Add()\n    {\n        lock (this)\n        {\n            count++;\n        }\n    }\n}\n";

/// Check one C# file with the rule on, and give the output.
fn check_csharp(source: &str) -> Output {
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track("src/Orders.cs", source);
    repo.check(&[])
}

/// A class `Orders` that holds the method `Run` with `body`. The first line of `body` is line 5.
fn class_with_body(body: &str) -> String {
    format!("public class Orders\n{{\n    public void Run()\n    {{\n{body}\n    }}\n}}\n")
}

/// Assert that `source` gives no finding.
fn assert_clean(source: &str) {
    let output = check_csharp(source);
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
    let output = check_csharp(source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        c8_line("required", "src/Orders.cs", line, column),
        "{source}"
    );
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_lock_and_exits_1() {
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track("src/Bad.cs", &example(BAD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.cs", &BAD_CSHARP_PLACES)
    );
}

#[test]
fn a_copy_of_the_csharp_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track("src/Good.cs", &example(GOOD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track("src/Orders.cs", LOCK_ON_THIS);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this `lock` uses an object that other code can also lock"),
        "{text}"
    );
    assert!(
        text.contains("add a `private readonly object` field and lock that"),
        "{text}"
    );
    assert!(text.contains("src/Orders.cs:7"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_lock_covers_the_finding() {
    // The finding starts at `lock`, so the allow sits on the line above it.
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track(
        "src/Orders.cs",
        &LOCK_ON_THIS.replacen(
            "        lock (this)",
            "        // proctor: allow no-lock-on-public-object: a private nested class\n        lock (this)",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn a_lock_on_this_is_a_finding_at_the_lock_keyword() {
    assert_one_finding(LOCK_ON_THIS, 7, 9);
}

#[test]
fn a_lock_on_this_with_a_single_statement_body_is_a_finding() {
    assert_one_finding(&class_with_body("        lock (this) Count++;"), 5, 9);
}

#[test]
fn a_lock_on_a_type_is_a_finding() {
    for expression in [
        "typeof(Orders)",
        "typeof(List<int>)",
        "typeof(System.Collections.Generic.Dictionary<string, int>)",
        "typeof(int)",
        "typeof(Outer.Inner)",
    ] {
        assert_one_finding(
            &class_with_body(&format!(
                "        lock ({expression})\n        {{\n        }}"
            )),
            5,
            9,
        );
    }
}

#[test]
fn a_lock_on_a_string_literal_is_a_finding() {
    for expression in [
        "\"orders\"",
        "\"\"",
        "\"a \\\"quoted\\\" name\"",
        "@\"C:\\orders\"",
        "\"\"\"orders\"\"\"",
    ] {
        assert_one_finding(
            &class_with_body(&format!(
                "        lock ({expression})\n        {{\n        }}"
            )),
            5,
            9,
        );
    }
}

#[test]
fn a_lock_on_a_private_field_a_parameter_or_a_member_gives_no_finding() {
    for expression in [
        "gate",
        "_gate",
        "this.gate",
        "this._gate",
        "Gate",
        "Registry.Gate",
        "other",
        "GateFor(count)",
        "nameof(Orders)",
        "typeof(Orders).Name",
        "$\"orders-{name}\"",
        "(object)gate",
    ] {
        assert_clean(&class_with_body(&format!(
            "        lock ({expression})\n        {{\n        }}"
        )));
    }
}

#[test]
fn this_in_the_body_of_a_lock_on_a_field_gives_no_finding() {
    assert_clean(&class_with_body(
        "        lock (gate)\n        {\n            Console.WriteLine(this);\n            lock (this.gate)\n            {\n            }\n        }",
    ));
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(&class_with_body(
        "        // lock (this) { }\n        var text = \"lock (this) { }\";",
    ));
}

#[test]
fn a_call_that_is_named_lock_or_monitor_enter_gives_no_finding() {
    assert_clean(&class_with_body(
        "        Lock(this);\n        Lock(typeof(Orders));\n        Lock(\"orders\");\n        Monitor.Enter(this);\n        Monitor.Exit(this);",
    ));
}

#[test]
fn a_lock_on_this_inside_a_lock_on_a_field_is_one_finding_at_the_inner_lock() {
    assert_one_finding(
        &class_with_body(
            "        lock (gate)\n        {\n            lock (this)\n            {\n            }\n        }",
        ),
        7,
        13,
    );
}

#[test]
fn a_lock_on_a_field_inside_a_lock_on_this_is_one_finding_at_the_outer_lock() {
    assert_one_finding(
        &class_with_body(
            "        lock (this)\n        {\n            lock (gate)\n            {\n            }\n        }",
        ),
        5,
        9,
    );
}

// A repository with no C# file (test 4), and the other languages. The rule holds in C# only:
// Java's `synchronized (this)` is the standard Java monitor pattern, and the Java books mined
// back no rule against it. TypeScript has no lock, and a Rust `Mutex` owns its data.

#[test]
fn a_rules_line_in_a_repository_with_no_csharp_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C8_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track(
        "src/Order.java",
        "class Order {\n    void save() {\n        synchronized (this) {\n        }\n        synchronized (Order.class) {\n        }\n    }\n}\n",
    );
    repo.track("src/view.ts", "export function save(): void {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 9.

/// The note when `reviewed` is 8: C8 and the later C9 `no-throw-ex` (edition 10) and C10
/// `no-throw-in-dispose-or-finalizer` (edition 11) are on trial, and `reviewed` moves to 11.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 8. On trial, running report-only: no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 8 and a `[rules]` line names C8: C9 and C10 are on trial.
const TRIAL_NOTE_C9_AND_C10: &str = "proctor: core is at edition 19 and you reviewed edition 8. On trial, running report-only: no-throw-ex, no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_8_the_lock_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(8, "");
    repo.track("src/Orders.cs", LOCK_ON_THIS);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c8_line("report-only", "src/Orders.cs", 7, 9));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_11_the_lock_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/Orders.cs", LOCK_ON_THIS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c8_line("required", "src/Orders.cs", 7, 9));
    assert_eq!(notes(&output), secret_trial_note(11));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(8, C8_REQUIRED);
    repo.track("src/Orders.cs", LOCK_ON_THIS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c8_line("required", "src/Orders.cs", 7, 9));
    // C9 `no-throw-ex` (edition 10) and C10 `no-throw-in-dispose-or-finalizer` (edition 11) are
    // still on trial, and the note names them.
    assert_eq!(notes(&output), TRIAL_NOTE_C9_AND_C10);
}

#[test]
fn in_a_repository_with_only_rust_and_java_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(8, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(8).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 8; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_csharp_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(8, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(8));

    repo.dir
        .child("src/Orders.cs")
        .write_str(LOCK_ON_THIS)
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
        c8_line("report-only", "src/Orders.cs", 7, 9)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 8; on trial: no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
    let text = explain("no-lock-on-public-object");

    assert!(
        text.starts_with("pack: core (edition 9); recommended level: required; languages: C#\n\n"),
        "{text}"
    );
    assert!(
        text.contains("\n# no-lock-on-public-object (C8)\n"),
        "{text}"
    );
    for language in ["Java", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_9_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C8 no-lock-on-public-object: recommended level required, edition 9; languages: C#\n"
        ),
        "{text}"
    );
}
