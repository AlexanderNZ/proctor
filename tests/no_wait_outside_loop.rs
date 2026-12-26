//! Black-box tests of C2 `no-wait-outside-loop` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "J1 `no-wait-outside-loop`", and "How
//! we'll know it works", tests 3, 4, 4a and 6; J1 was the working name of the rule). Each test
//! makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr, the
//! exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, and the trial of a rule that joined `core` at edition 3.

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

const C2_REQUIRED: &str = "no-wait-outside-loop = \"required\"";

const MESSAGE: &str = "this `wait` isn't in a loop, so it can return before its condition holds";
const FIX: &str = "call `wait` inside a `while` loop that tests the condition";

const BAD_JAVA: &str = "src/rules/no_wait_outside_loop/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_wait_outside_loop/examples/java/good.java";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the word `wait`, which the finding starts at (not the receiver before it).
const BAD_JAVA_PLACES: [(usize, usize); 20] = [
    (11, 9),
    (15, 9),
    (19, 9),
    (23, 14),
    (28, 18),
    (34, 23),
    (41, 22),
    (49, 22),
    (61, 18),
    (67, 18),
    (80, 30),
    (92, 33),
    (103, 34),
    (119, 30),
    (128, 18),
    (134, 23),
    (147, 22),
    (158, 26),
    (172, 30),
    (178, 30),
];

/// The concise output of C2 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!(
                "{path}:{line}:{column}: {level} C2[no-wait-outside-loop] {MESSAGE}; fix: {FIX}\n"
            )
        })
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

/// A class with one `wait` that no loop encloses, at line 4, column 13.
const WAIT_IN_JAVA: &str = "class Queue {\n    synchronized void take() throws InterruptedException {\n        if (empty()) {\n            wait();\n        }\n    }\n}\n";

/// The place of the one finding of [`WAIT_IN_JAVA`].
const WAIT_PLACE: [(usize, usize); 1] = [(4, 13)];

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_wait_and_exits_1() {
    let repo = Repo::with_rules(C2_REQUIRED);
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
    let repo = Repo::with_rules(C2_REQUIRED);
    repo.track("src/Good.java", &example(GOOD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C2_REQUIRED);
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this `wait` can return before its condition is true"),
        "{text}"
    );
    assert!(
        text.contains("call `wait` in a `while` loop that tests the condition each time it wakes"),
        "{text}"
    );
    assert!(text.contains("src/Queue.java:4"), "{text}");
}

#[test]
fn an_allow_that_names_the_rule_covers_the_wait_on_the_next_line() {
    let repo = Repo::with_rules(C2_REQUIRED);
    repo.track(
        "src/Queue.java",
        "class Queue {\n    void park(Scheduler scheduler) {\n        // proctor: allow no-wait-outside-loop: Scheduler.wait is not Object.wait\n        scheduler.wait();\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no Java file (test 4). The rule holds in Java only: C# and Rust are
// candidates for a later language edition, and TypeScript has no condition wait.

#[test]
fn a_rules_line_in_a_repository_with_no_java_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C2_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");
    repo.track(
        "src/Job.cs",
        "class Job { void Run() { Monitor.Wait(gate); } }\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_wait_in_a_rust_or_csharp_or_typescript_file_is_no_finding_because_the_rule_has_no_pattern() {
    let repo = Repo::with_rules(C2_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn park(pair: &Pair) {\n    let guard = pair.cvar.wait(pair.lock.lock().unwrap());\n}\n",
    );
    repo.track(
        "src/job.ts",
        "export function park(gate: Gate) {\n  gate.wait();\n}\n",
    );
    repo.track(
        "src/Job.cs",
        "class Job {\n    void Run() {\n        Monitor.Wait(gate);\n        this.Wait();\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The trial of a rule that joined `core` at edition 3, and its filter by language (test 4a).
// With `reviewed` at 2 this rule, C3 `no-unsafe-double-checked-locking` (edition 4), C4
// `no-interrupt-swallow` (edition 5), C5 `no-lock-without-finally-unlock` (edition 6) and C6
// `no-equals-without-hashcode` (edition 7) are on
// trial, so the note names all five. With `reviewed` at 7 none is.

const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 2. On trial, running report-only: no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when a `[rules]` line has taken C2 out of the trial: C3 to C6 are on trial.
const TRIAL_NOTE_C3_TO_C6: &str = "proctor: core is at edition 19 and you reviewed edition 2. On trial, running report-only: no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note of a repository with a C# file, a TypeScript file and no Java file: C7 to C13 are on trial.
const TRIAL_NOTE_C7_TO_C13: &str = "proctor: core is at edition 19 and you reviewed edition 2. On trial, running report-only: no-async-void, no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_2_a_wait_is_not_printed_is_in_the_log_and_exits_0() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let log = repo.logged_findings();
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["rule"], "no-wait-outside-loop");
    assert_eq!(log[0]["code"], "C2");
    assert_eq!(log[0]["level"], "report-only");
    assert_eq!(log[0]["path"], "src/Queue.java");
    assert_eq!(log[0]["line"], 4);
    assert_eq!(log[0]["column"], 13);
    assert_eq!(log[0]["message"], MESSAGE);
    assert_eq!(log[0]["fix"], FIX);
}

#[test]
fn with_core_reviewed_at_2_the_note_names_the_rule_both_editions_and_include_report_only() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(notes(&output), TRIAL_NOTE);
}

#[test]
fn include_report_only_prints_the_trial_finding_as_report_only_and_exits_0() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concise_at("report-only", "src/Queue.java", &WAIT_PLACE)
    );
}

#[test]
fn with_core_reviewed_at_9_the_wait_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Queue.java", &WAIT_PLACE)
    );
    assert_eq!(notes(&output), secret_trial_note(9));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(2, C2_REQUIRED);
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Queue.java", &WAIT_PLACE)
    );
    assert_eq!(notes(&output), TRIAL_NOTE_C3_TO_C6);
}

#[test]
fn a_rules_line_of_off_turns_the_rule_off_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(2, "no-wait-outside-loop = \"off\"");
    repo.track("src/Queue.java", WAIT_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), TRIAL_NOTE_C3_TO_C6);
    assert_eq!(repo.logged_findings().len(), 0);
}

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(2));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 2; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_typescript_or_csharp_file_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/job.ts", "export function f() {}\n");
    repo.track("src/Job.cs", "class Job {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    // The C# file puts C7 `no-async-void` (edition 8), C8 `no-lock-on-public-object` (edition 9),
    // C9 `no-throw-ex` (edition 10) and C10 `no-throw-in-dispose-or-finalizer` (edition 11) on
    // trial, and the TypeScript file puts C11 `no-object-wrapper-types` (edition 12) and C12
    // `no-any-return-type` (edition 13) and C13 `no-object-literal-assertion` (edition 14) on trial. No other rule is on trial: the note does not
    // name this rule.
    assert_eq!(notes(&check), TRIAL_NOTE_C7_TO_C13);
    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 2; on trial: no-async-void, no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_java_file_under_check_exclude_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_config(
        "[packs]\ncore = { level = \"required\", reviewed = 2 }\n\n[check]\nexclude = [\"vendor/**\"]\n",
    );
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("vendor/Queue.java", WAIT_IN_JAVA);

    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(notes(&check), rust_trial_note(2));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 2; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_java_file_that_git_ignores_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track(".gitignore", "build/\n");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.dir
        .child("build/Queue.java")
        .write_str(WAIT_IN_JAVA)
        .unwrap();

    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(notes(&check), rust_trial_note(2));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 2; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(2));

    // A new file that git would commit, not yet staged.
    repo.dir
        .child("src/Queue.java")
        .write_str(WAIT_IN_JAVA)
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
        concise_at("report-only", "src/Queue.java", &WAIT_PLACE)
    );
    assert!(
        stdout(&packs)
            .contains(
            "  here: on, level required, reviewed 2; on trial: no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn when_reviewed_has_passed_the_edition_the_first_java_file_meets_the_rule_at_its_level() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(repo.check(&[]).status.code(), Some(0));

    repo.dir
        .child("src/Queue.java")
        .write_str(WAIT_IN_JAVA)
        .unwrap();
    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(1), "{}", stderr(&check));
    assert_eq!(
        stdout(&check),
        concise_at("required", "src/Queue.java", &WAIT_PLACE)
    );
    assert_eq!(
        notes(&check),
        rust_trial_note(9).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 9; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
    let text = explain("no-wait-outside-loop");

    assert!(
        text.starts_with(
            "pack: core (edition 3); recommended level: required; languages: Java\n\n"
        ),
        "{text}"
    );
    assert!(text.contains("\n# no-wait-outside-loop (C2)\n"), "{text}");
    for language in ["C#", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    assert!(text.contains("Monitor.Wait"), "{text}");
    assert!(text.contains("Condvar::wait"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_3_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C2 no-wait-outside-loop: recommended level required, edition 3; languages: Java\n"
        ),
        "{text}"
    );
}
