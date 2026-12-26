//! Black-box tests of C1 `no-catch-all` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/catch-all.md, "How we'll know it works"). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr, the exit code
//! and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples.
//! These tests check what a user sees, and the trial of a rule that joined `core` at edition 2.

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

const C1_REQUIRED: &str = "no-catch-all = \"required\"";

const MESSAGE: &str = "this catches every error, also the ones nobody expected";
const FIX: &str = "catch the errors you expect, and rethrow the rest";

const R1_MESSAGE: &str = "the error is dropped, not handled";
const R1_FIX: &str =
    "handle the error, pass it to the caller, or say in code why it's safe to ignore";

const BAD_JAVA: &str = "src/rules/no_catch_all/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_catch_all/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_catch_all/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_catch_all/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_catch_all/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_catch_all/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_catch_all/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_catch_all/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out by hand from the marked lines of the example: the line of the marker, and the column of
// the `catch` keyword that the finding starts at.
const BAD_JAVA_PLACES: [(usize, usize); 11] = [
    (12, 11),
    (20, 11),
    (28, 11),
    (36, 11),
    (44, 11),
    (52, 11),
    (60, 11),
    (68, 11),
    (77, 11),
    (87, 15),
    (99, 11),
];
const BAD_TS_PLACES: [(usize, usize); 7] = [
    (7, 5),
    (13, 36),
    (19, 5),
    (27, 5),
    (35, 5),
    (48, 7),
    (59, 7),
];
const BAD_TSX_PLACES: [(usize, usize); 1] = [(12, 7)];
const BAD_CS_PLACES: [(usize, usize); 9] = [
    (15, 9),
    (27, 9),
    (39, 9),
    (51, 9),
    (63, 9),
    (75, 9),
    (85, 9),
    (101, 13),
    (120, 9),
];

/// The concise output of C1 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!("{path}:{line}:{column}: {level} C1[no-catch-all] {MESSAGE}; fix: {FIX}\n")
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

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// Run `proctor check` with C1 `required` on a copy of the example `file`, put at `path`.
fn check_copy_of(file: &str, path: &str) -> Output {
    let repo = Repo::with_rules(C1_REQUIRED);
    repo.track(path, &example(file));
    repo.check(&[])
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_catch_and_exits_1() {
    let output = check_copy_of(BAD_JAVA, "src/Bad.java");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.java", &BAD_JAVA_PLACES)
    );
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_catch_and_exits_1() {
    let output = check_copy_of(BAD_TS, "src/bad.ts");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.ts", &BAD_TS_PLACES)
    );
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_catch_and_exits_1() {
    let output = check_copy_of(BAD_TSX, "src/Bad.tsx");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.tsx", &BAD_TSX_PLACES)
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_catch_and_exits_1() {
    let output = check_copy_of(BAD_CS, "src/Bad.cs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.cs", &BAD_CS_PLACES)
    );
}

#[test]
fn the_good_examples_of_every_language_give_no_finding_and_exit_0() {
    for (file, path) in [
        (GOOD_JAVA, "src/Good.java"),
        (GOOD_TS, "src/good.ts"),
        (GOOD_TSX, "src/Good.tsx"),
        (GOOD_CS, "src/Good.cs"),
    ] {
        let output = check_copy_of(file, path);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
        assert_eq!(notes(&output), "", "{path}");
    }
}

#[test]
fn a_rust_catch_unwind_is_no_finding_because_rust_has_no_pattern() {
    let repo = Repo::with_rules(C1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn run() {\n    let _ = std::panic::catch_unwind(|| work());\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C1_REQUIRED);
    repo.track(
        "src/Job.java",
        "class Job {\n    void run() {\n        try {\n            work();\n        } catch (Exception e) {\n            fallback();\n        }\n    }\n}\n",
    );

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this `catch` takes every error, so a bug is handled like an expected failure"
        ),
        "{text}"
    );
    assert!(
        text.contains("catch only the errors you expect, and rethrow the others; if this place must catch every error, say so in your report"),
        "{text}"
    );
    assert!(text.contains("src/Job.java:5"), "{text}");
}

// An empty `catch` of every error is a finding of R1 and of C1
// (docs/design/catch-all.md, "R1 and C1 on one `catch`").

const EMPTY_CATCH_ALL: &str = "class Job {\n    void run() {\n        try {\n            work();\n        } catch (Exception e) {}\n    }\n}\n";

#[test]
fn an_empty_catch_of_exception_gives_one_r1_finding_and_one_c1_finding() {
    let repo = Repo::with_rules(&format!("no-swallowed-error = \"required\"\n{C1_REQUIRED}"));
    repo.track("src/Job.java", EMPTY_CATCH_ALL);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines.contains(
            &format!(
                "src/Job.java:5:11: required R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}"
            )
            .as_str()
        ),
        "{text}"
    );
    assert!(
        lines.contains(
            &format!("src/Job.java:5:11: required C1[no-catch-all] {MESSAGE}; fix: {FIX}").as_str()
        ),
        "{text}"
    );
}

#[test]
fn an_allow_that_names_r1_covers_r1_only() {
    let repo = Repo::with_rules(&format!("no-swallowed-error = \"required\"\n{C1_REQUIRED}"));
    repo.track(
        "src/Job.java",
        "class Job {\n    void run() {\n        try {\n            work();\n        // proctor: allow no-swallowed-error: the job runs again at the next tick\n        } catch (Exception e) {}\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        format!("src/Job.java:6:11: required C1[no-catch-all] {MESSAGE}; fix: {FIX}\n")
    );
}

#[test]
fn an_allow_that_names_c1_covers_c1_only() {
    let repo = Repo::with_rules(&format!("no-swallowed-error = \"required\"\n{C1_REQUIRED}"));
    repo.track(
        "src/Job.java",
        "class Job {\n    void run() {\n        try {\n            work();\n        // proctor: allow no-catch-all: a scheduled job must not stop the scheduler\n        } catch (Exception e) {}\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        format!("src/Job.java:6:11: required R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n")
    );
}

// The trial of a rule that joined `core` at edition 2 (docs/design/packs.md, "A rule that arrives
// later", and docs/design/catch-all.md, "Its place in `core`").

const CATCH_ALL_IN_JAVA: &str = "class Job {\n    void run() {\n        try {\n            work();\n        } catch (Exception e) {\n            fallback();\n        }\n    }\n}\n";

// A Java file puts C2 `no-wait-outside-loop` (edition 3), C3 `no-unsafe-double-checked-locking`
// (edition 4), C4 `no-interrupt-swallow` (edition 5), C5 `no-lock-without-finally-unlock` (edition 6) and C6 `no-equals-without-hashcode` (edition 7) on trial too, with C1. A TSX file is
// in the languages of C1 only.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 1. On trial, running report-only: no-catch-all, no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

const TRIAL_NOTE_TSX: &str = "proctor: core is at edition 19 and you reviewed edition 1. On trial, running report-only: no-catch-all, no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note of a repository that reviewed edition 2: C1 has left the note, and C2 to C6 are on trial.
const TRIAL_NOTE_AT_2: &str = "proctor: core is at edition 19 and you reviewed edition 2. On trial, running report-only: no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note of a repository that reviewed edition 1, and where the `[rules]` table names C1.
const TRIAL_NOTE_WITHOUT_C1: &str = "proctor: core is at edition 19 and you reviewed edition 1. On trial, running report-only: no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_1_a_catch_all_is_not_printed_is_in_the_log_and_exits_0() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let log = repo.logged_findings();
    assert_eq!(log.len(), 1, "{log:?}");
    assert_eq!(log[0]["rule"], "no-catch-all");
    assert_eq!(log[0]["code"], "C1");
    assert_eq!(log[0]["level"], "report-only");
    assert_eq!(log[0]["path"], "src/Job.java");
    assert_eq!(log[0]["line"], 5);
    assert_eq!(log[0]["column"], 11);
    assert_eq!(log[0]["message"], MESSAGE);
    assert_eq!(log[0]["fix"], FIX);
}

#[test]
fn with_core_reviewed_at_1_the_note_names_the_rule_both_editions_and_include_report_only() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(notes(&output), TRIAL_NOTE);
}

#[test]
fn the_note_is_printed_when_no_file_has_a_finding() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/Job.java", "class Job {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(notes(&output), TRIAL_NOTE);
}

#[test]
fn include_report_only_prints_the_trial_finding_as_report_only_and_exits_0() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concise_at("report-only", "src/Job.java", &[(5, 11)])
    );
}

#[test]
fn with_core_reviewed_at_2_the_note_no_longer_names_the_rule() {
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    // Editions 3 to 7 hold C2 to C6, so the note stays, and it names them alone.
    assert_eq!(notes(&output), TRIAL_NOTE_AT_2);
}

#[test]
fn with_core_reviewed_at_2_the_rule_still_runs_at_report_only() {
    // C1 recommends `report-only`, so moving `reviewed` on takes it off the note and changes
    // nothing else (docs/design/catch-all.md, "Its place in `core`").
    let repo = Repo::with_core_reviewed(2, "");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        concise_at("report-only", "src/Job.java", &[(5, 11)])
    );
    assert_eq!(repo.logged_findings().len(), 1);
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(1, C1_REQUIRED);
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Job.java", &[(5, 11)])
    );
    assert_eq!(notes(&output), TRIAL_NOTE_WITHOUT_C1);
}

#[test]
fn a_rules_line_of_off_turns_the_rule_off_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(1, "no-catch-all = \"off\"");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), TRIAL_NOTE_WITHOUT_C1);
    assert_eq!(repo.logged_findings().len(), 0);
}

#[test]
fn a_repository_with_no_packs_table_does_not_run_the_rule_and_prints_no_note() {
    let repo = Repo::with_rules("no-swallowed-error = \"required\"");
    repo.track("src/Job.java", CATCH_ALL_IN_JAVA);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn proctor_packs_shows_the_rule_on_trial_in_the_core_block() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/Job.java", "class Job {}\n");

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains(
            "  here: on, level required, reviewed 1; on trial: no-catch-all, no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&output)
    );
}

#[test]
fn proctor_packs_shows_no_trial_at_reviewed_2() {
    let repo = Repo::with_core_reviewed(2, "");

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains("  here: on, level required, reviewed 2\n"),
        "{}",
        stdout(&output)
    );
}

// The trial filter by language (docs/design/language-rules.md, "The policy"): C1 has patterns
// for Java, TypeScript, TSX and C#, and none for Rust.

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(1));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 1; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_java_file_under_check_exclude_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_config(
        "[packs]\ncore = { level = \"required\", reviewed = 1 }\n\n[check]\nexclude = [\"vendor/**\"]\n",
    );
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("vendor/Job.java", CATCH_ALL_IN_JAVA);

    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(notes(&check), rust_trial_note(1));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 1; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_java_file_that_git_ignores_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track(".gitignore", "build/\n");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.dir
        .child("build/Job.java")
        .write_str(CATCH_ALL_IN_JAVA)
        .unwrap();

    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(notes(&check), rust_trial_note(1));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 1; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(1));

    // A new file that git would commit, not yet staged.
    repo.dir
        .child("src/Job.java")
        .write_str(CATCH_ALL_IN_JAVA)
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
        concise_at("report-only", "src/Job.java", &[(5, 11)])
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 1; on trial: no-catch-all, no-wait-outside-loop, no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_file_in_any_one_of_the_languages_of_the_rule_puts_it_on_trial() {
    let repo = Repo::with_core_reviewed(1, "");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(notes(&check), TRIAL_NOTE_TSX);
    assert!(
        stdout(&packs)
            .contains("; on trial: no-catch-all, no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality\n"),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_rules_line_runs_the_rule_in_a_repository_with_no_file_of_its_languages_with_no_note_and_no_error()
 {
    let repo = Repo::with_rules(C1_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_rules_line_takes_the_rule_off_the_trial_list_of_proctor_packs() {
    let repo = Repo::with_core_reviewed(1, C1_REQUIRED);

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains(
            "  here: on, level required, reviewed 1; named in [rules]: no-catch-all (required)\n"
        ),
        "{}",
        stdout(&output)
    );
}

// The explanation (docs/design/catch-all.md, "Why Rust has no pattern").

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
fn explain_prints_the_pack_and_edition_of_the_rule_and_says_why_rust_has_no_pattern() {
    let text = explain("no-catch-all");

    assert!(
        text.starts_with(
            "pack: core (edition 2); recommended level: report-only; languages: Java, TypeScript, TSX, C#\n\n"
        ),
        "{text}"
    );
    assert!(text.contains("\n# no-catch-all (C1)\n"), "{text}");
    assert!(
        text.contains("In Rust, nothing is flagged, and the rule has no Rust pattern."),
        "{text}"
    );
    assert!(text.contains("catch_unwind"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_2() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C1 no-catch-all: recommended level report-only, edition 2; languages: Java, TypeScript, TSX, C#\n"
        ),
        "{text}"
    );
}
