//! Black-box tests of C5 `no-lock-without-finally-unlock` through `proctor check`, `proctor
//! packs` and `proctor explain` (docs/design/language-rules.md, "J4 `no-lock-without-finally-unlock`",
//! and "How we'll know it works", tests 3, 4 and 6; J4 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the condition on the import of the file, and the trial of
//! a rule that joined `core` at edition 6.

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

const C5_REQUIRED: &str = "no-lock-without-finally-unlock = \"required\"";

const MESSAGE: &str = "this lock isn't released in a `finally`, so an exception leaves it held";
const FIX: &str = "follow `lock()` with `try { … } finally { unlock(); }`";

const BAD_JAVA: &str = "src/rules/no_lock_without_finally_unlock/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_lock_without_finally_unlock/examples/java/good.java";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the name of the call (`lock` or `lockInterruptibly`), which the finding starts at.
const BAD_JAVA_PLACES: [(usize, usize); 19] = [
    (14, 14),
    (21, 14),
    (28, 14),
    (39, 14),
    (49, 14),
    (62, 14),
    (72, 15),
    (82, 14),
    (93, 14),
    (105, 14),
    (110, 19),
    (121, 18),
    (131, 18),
    (145, 18),
    (158, 18),
    (167, 18),
    (176, 22),
    (188, 26),
    (195, 14),
];

/// The concise line of C5 at `level`, at `line` and `column` in `path`.
fn c5_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C5[no-lock-without-finally-unlock] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C5 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c5_line(level, path, *line, *column))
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

/// A class with a lock and a `lock()` with no `try` after it: one C5 finding, at line 8,
/// column 14.
const UNGUARDED: &str = "import java.util.concurrent.locks.Lock;\n\nclass Counter {\n    private final Lock lock = null;\n    private int count;\n\n    void increment() {\n        lock.lock();\n        count++;\n        lock.unlock();\n    }\n}\n";

/// The same method with the idiom: no finding.
const GUARDED: &str = "import java.util.concurrent.locks.Lock;\n\nclass Counter {\n    private final Lock lock = null;\n    private int count;\n\n    void increment() {\n        lock.lock();\n        try {\n            count++;\n        } finally {\n            lock.unlock();\n        }\n    }\n}\n";

/// The method of `UNGUARDED` in a file with the import line `import_line`, which can be empty.
fn unguarded_with_import(import_line: &str) -> String {
    UNGUARDED.replacen("import java.util.concurrent.locks.Lock;", import_line, 1)
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_lock_and_exits_1() {
    let repo = Repo::with_rules(C5_REQUIRED);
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
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track("src/Good.java", &example(GOOD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track("src/Counter.java", UNGUARDED);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("a throw between `lock()` and `unlock()` leaves this lock held for good"),
        "{text}"
    );
    assert!(
        text.contains(
            "put the guarded code in a `try` right after `lock()`, and call `unlock()` in its `finally`"
        ),
        "{text}"
    );
    assert!(text.contains("src/Counter.java:8"), "{text}");
}

#[test]
fn the_idiom_gives_no_finding() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track("src/Counter.java", GUARDED);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_that_names_the_rule_covers_the_lock_below_it() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Counter.java",
        &UNGUARDED.replacen(
            "        lock.lock();",
            "        // proctor: allow no-lock-without-finally-unlock: release() unlocks it\n        lock.lock();",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The condition on the import (docs/design/language-rules.md, "The cost of the import
// condition"). A `lock()` method of the domain is not a finding in a file that imports nothing
// from `java.util.concurrent.locks`.

#[test]
fn a_lock_call_in_a_file_with_no_lock_import_is_no_finding() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Freeze.java",
        "class Freeze {\n    void run(Account account) {\n        account.lock();\n        account.audit();\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_import_of_the_package_with_a_star_makes_the_lock_a_finding() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Counter.java",
        &unguarded_with_import("import java.util.concurrent.locks.*;"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 8, 14)
    );
}

#[test]
fn an_import_of_a_type_from_the_package_makes_the_lock_a_finding() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Counter.java",
        &unguarded_with_import("import java.util.concurrent.locks.ReentrantLock;"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 8, 14)
    );
}

#[test]
fn a_static_import_from_the_package_makes_the_lock_a_finding() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Counter.java",
        &unguarded_with_import("import static java.util.concurrent.locks.LockSupport.park;"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 8, 14)
    );
}

#[test]
fn imports_of_other_packages_leave_the_lock_alone() {
    // `java.util.concurrent` and its other packages, and a package whose name only starts with
    // `locks`, are not the lock package.
    for import_line in [
        "import java.util.concurrent.*;",
        "import java.util.concurrent.atomic.AtomicInteger;",
        "import java.util.concurrent.locksmith.Key;",
        "import com.example.java.util.concurrent.locks.Lock;",
    ] {
        let repo = Repo::with_rules(C5_REQUIRED);
        repo.track("src/Counter.java", &unguarded_with_import(import_line));

        let output = repo.check(&[]);

        assert_eq!(
            output.status.code(),
            Some(0),
            "{import_line}: {}",
            stdout(&output)
        );
        assert_eq!(stdout(&output), "", "{import_line}");
    }
}

#[test]
fn the_import_may_come_after_the_package_line_and_other_imports() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Counter.java",
        &UNGUARDED.replacen(
            "import java.util.concurrent.locks.Lock;",
            "package com.example.counter;\n\nimport java.util.List;\nimport java.util.concurrent.locks.Lock;\nimport java.util.Map;",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 12, 14)
    );
}

// A repository with no Java file (test 4). The rule holds in Java only: C#'s `Monitor.Enter` is a
// candidate for a later language edition, TypeScript has no lock, and a Rust guard releases its
// lock when it is dropped.

#[test]
fn a_rules_line_in_a_repository_with_no_java_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");
    repo.track("src/Job.cs", "class Job { Helper h; }\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_monitor_enter_in_a_csharp_file_is_no_finding_because_the_rule_has_no_pattern() {
    let repo = Repo::with_rules(C5_REQUIRED);
    repo.track(
        "src/Job.cs",
        "using System.Threading;\n\nclass Job {\n    void Run(object gate) {\n        Monitor.Enter(gate);\n        Work();\n        Monitor.Exit(gate);\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The trial of a rule that joined `core` at edition 6.

/// The note when `reviewed` is 5: C5 and C6 are on trial, and `reviewed` moves to 7.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 5. On trial, running report-only: no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when a `[rules]` line has taken C5 out of the trial: C6 is on trial alone.
const TRIAL_NOTE_C6_ONLY: &str = "proctor: core is at edition 19 and you reviewed edition 5. On trial, running report-only: no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_5_the_lock_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track("src/Counter.java", UNGUARDED);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c5_line("report-only", "src/Counter.java", 8, 14)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_9_the_lock_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/Counter.java", UNGUARDED);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 8, 14)
    );
    assert_eq!(notes(&output), secret_trial_note(9));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(5, C5_REQUIRED);
    repo.track("src/Counter.java", UNGUARDED);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c5_line("required", "src/Counter.java", 8, 14)
    );
    assert_eq!(notes(&output), TRIAL_NOTE_C6_ONLY);
}

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(5));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 5; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(5, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(5));

    repo.dir
        .child("src/Counter.java")
        .write_str(UNGUARDED)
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
        c5_line("report-only", "src/Counter.java", 8, 14)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 5; on trial: no-lock-without-finally-unlock, no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
    let text = explain("no-lock-without-finally-unlock");

    assert!(
        text.starts_with(
            "pack: core (edition 6); recommended level: required; languages: Java\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-lock-without-finally-unlock (C5)\n"),
        "{text}"
    );
    for language in ["C#", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    assert!(text.contains("Monitor.Enter"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_6_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C5 no-lock-without-finally-unlock: recommended level required, edition 6; languages: Java\n"
        ),
        "{text}"
    );
}
