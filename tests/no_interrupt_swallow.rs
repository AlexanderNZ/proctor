//! Black-box tests of C4 `no-interrupt-swallow` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "J3 `no-interrupt-swallow`", and "How we'll
//! know it works", tests 3, 4, 6 and 7; J3 was the working name of the rule). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr, the exit code
//! and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the overlap with R1 `no-swallowed-error`, and the trial of
//! a rule that joined `core` at edition 5.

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

const C4_REQUIRED: &str = "no-interrupt-swallow = \"required\"";

const MESSAGE: &str =
    "this `catch` swallows the interrupt, so the code that asked this thread to stop can't see it";
const FIX: &str = "call `Thread.currentThread().interrupt()` in the `catch`, or rethrow";

const R1_MESSAGE: &str = "the error is dropped, not handled";
const R1_FIX: &str =
    "handle the error, pass it to the caller, or say in code why it's safe to ignore";

const BAD_JAVA: &str = "src/rules/no_interrupt_swallow/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_interrupt_swallow/examples/java/good.java";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the word `catch`, which the finding starts at.
const BAD_JAVA_PLACES: [(usize, usize); 19] = [
    (14, 11),
    (22, 11),
    (32, 11),
    (41, 11),
    (50, 11),
    (59, 11),
    (68, 11),
    (77, 11),
    (90, 11),
    (100, 15),
    (112, 11),
    (124, 15),
    (137, 11),
    (148, 11),
    (161, 15),
    (172, 19),
    (186, 11),
    (199, 19),
    (216, 19),
];

/// The concise line of C4 at `level`, at `line` and `column` in `path`.
fn c4_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C4[no-interrupt-swallow] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C4 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c4_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

/// The concise line of R1 at `line` and `column` in `path`, at the level `required`.
fn r1_line(path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: required R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n")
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

/// A `catch` of `InterruptedException` with an empty body: one C4 finding and one R1 finding,
/// both at line 5, column 11.
const EMPTY_CATCH: &str = "class Job {\n    void run() {\n        try {\n            queue.take();\n        } catch (InterruptedException e) {}\n    }\n}\n";

/// The same `catch` with a `return` in its body: R1 finds nothing, and C4 finds the lost
/// interrupt, at line 6, column 11.
const RETURNING_CATCH: &str = "class Job {\n    boolean run() {\n        try {\n            queue.take();\n            return true;\n        } catch (InterruptedException e) {\n            return false;\n        }\n    }\n}\n";

/// The same `catch` that restores the interrupt: no finding.
const RESTORING_CATCH: &str = "class Job {\n    void run() {\n        try {\n            queue.take();\n        } catch (InterruptedException e) {\n            Thread.currentThread().interrupt();\n        }\n    }\n}\n";

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_catch_and_exits_1() {
    let repo = Repo::with_rules(C4_REQUIRED);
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
    let repo = Repo::with_rules(C4_REQUIRED);
    repo.track("src/Good.java", &example(GOOD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C4_REQUIRED);
    repo.track("src/Job.java", RETURNING_CATCH);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this `catch` clears the thread's interrupt and doesn't restore it"),
        "{text}"
    );
    assert!(
        text.contains("call `Thread.currentThread().interrupt()` in the `catch`, or rethrow it"),
        "{text}"
    );
    assert!(text.contains("src/Job.java:6"), "{text}");
}

// The overlap with R1 and C1 (test 7, and docs/design/language-rules.md, "Where these rules meet R1
// and C1"). Each test turns on `core` with no `[rules]` line, reviewed at edition 5, so C4 runs at
// its recommended level. `--include-report-only` also prints each rule that is still on trial, so
// each line that a test expects is every finding that any `core` rule gives.

/// `proctor check` with every `core` rule printed, also the rules on trial.
const ALL_OF_CORE: [&str; 1] = ["--include-report-only"];

#[test]
fn an_empty_catch_of_interrupted_exception_gives_one_r1_and_one_c4_finding() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track("src/Job.java", EMPTY_CATCH);

    let output = repo.check(&ALL_OF_CORE);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines.contains(&r1_line("src/Job.java", 5, 11).trim_end()),
        "{text}"
    );
    assert!(
        lines.contains(&c4_line("required", "src/Job.java", 5, 11).trim_end()),
        "{text}"
    );
}

#[test]
fn an_allow_that_names_r1_covers_r1_only_and_the_c4_finding_stays() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track(
        "src/Job.java",
        "class Job {\n    void run() {\n        try {\n            queue.take();\n        // proctor: allow no-swallowed-error: the job stops at the next tick anyway\n        } catch (InterruptedException e) {}\n    }\n}\n",
    );

    let output = repo.check(&ALL_OF_CORE);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c4_line("required", "src/Job.java", 6, 11));
}

#[test]
fn an_allow_that_names_c4_covers_c4_only_and_the_r1_finding_stays() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track(
        "src/Job.java",
        "class Job {\n    void run() {\n        try {\n            queue.take();\n        // proctor: allow no-interrupt-swallow: this job owns its thread\n        } catch (InterruptedException e) {}\n    }\n}\n",
    );

    let output = repo.check(&ALL_OF_CORE);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r1_line("src/Job.java", 6, 11));
}

#[test]
fn a_catch_that_only_logs_gives_both_findings_and_one_that_returns_gives_c4_only() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track(
        "src/Logs.java",
        "class Logs {\n    void run() {\n        try {\n            queue.take();\n        } catch (InterruptedException e) {\n            log.warn(\"interrupted\");\n        }\n    }\n}\n",
    );
    repo.track("src/Job.java", RETURNING_CATCH);

    let output = repo.check(&ALL_OF_CORE);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "{text}");
    assert!(
        lines.contains(&r1_line("src/Logs.java", 5, 11).trim_end()),
        "{text}"
    );
    assert!(
        lines.contains(&c4_line("required", "src/Logs.java", 5, 11).trim_end()),
        "{text}"
    );
    assert!(
        lines.contains(&c4_line("required", "src/Job.java", 6, 11).trim_end()),
        "{text}"
    );
}

#[test]
fn a_catch_that_restores_the_interrupt_gives_no_finding_from_any_core_rule() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track("src/Job.java", RESTORING_CATCH);

    let output = repo.check(&ALL_OF_CORE);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no Java file (test 4). The rule holds in Java only: C#'s `Thread.Interrupt`
// is a candidate for a later language edition, and TypeScript and Rust have no thread interrupt.

#[test]
fn a_rules_line_in_a_repository_with_no_java_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C4_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");
    repo.track("src/Job.cs", "class Job { Helper h; }\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_catch_of_thread_interrupted_exception_in_a_csharp_file_is_no_finding_because_the_rule_has_no_pattern()
 {
    let repo = Repo::with_rules(C4_REQUIRED);
    repo.track(
        "src/Job.cs",
        "class Job {\n    void Run() {\n        try {\n            Work();\n        } catch (ThreadInterruptedException e) {\n            Cleanup();\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The trial of a rule that joined `core` at edition 5. C5 `no-lock-without-finally-unlock`
// (edition 6) and C6 `no-equals-without-hashcode` (edition 7) joined later, so they are on trial
// beside C4 until `reviewed` is 7.

/// The note when `reviewed` is 4: C4, C5 and C6 are on trial, and `reviewed` moves to 7.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 4. On trial, running report-only: no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when a `[rules]` line has taken C4 out of the trial: C5 and C6 are on trial.
const TRIAL_NOTE_C5_AND_C6: &str = "proctor: core is at edition 19 and you reviewed edition 4. On trial, running report-only: no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_4_the_catch_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(4, "");
    repo.track("src/Job.java", RETURNING_CATCH);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c4_line("report-only", "src/Job.java", 6, 11));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_9_the_catch_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/Job.java", RETURNING_CATCH);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c4_line("required", "src/Job.java", 6, 11));
    assert_eq!(notes(&output), secret_trial_note(9));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(4, C4_REQUIRED);
    repo.track("src/Job.java", RETURNING_CATCH);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c4_line("required", "src/Job.java", 6, 11));
    assert_eq!(notes(&output), TRIAL_NOTE_C5_AND_C6);
}

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(4, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(4));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 4; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(4, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(4));

    repo.dir
        .child("src/Job.java")
        .write_str(RETURNING_CATCH)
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
        c4_line("report-only", "src/Job.java", 6, 11)
    );
    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 4; on trial: no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"),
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
    let text = explain("no-interrupt-swallow");

    assert!(
        text.starts_with(
            "pack: core (edition 5); recommended level: required; languages: Java\n\n"
        ),
        "{text}"
    );
    assert!(text.contains("\n# no-interrupt-swallow (C4)\n"), "{text}");
    for language in ["C#", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    assert!(text.contains("Thread.Interrupt"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_5_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C4 no-interrupt-swallow: recommended level required, edition 5; languages: Java\n"
        ),
        "{text}"
    );
}
