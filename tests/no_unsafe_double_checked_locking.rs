//! Black-box tests of C3 `no-unsafe-double-checked-locking` through `proctor check`, `proctor
//! packs` and `proctor explain` (docs/design/language-rules.md, "J2
//! `no-unsafe-double-checked-locking`", and "How we'll know it works", tests 3, 4 and 6; J2 was
//! the working name of the rule). Each test makes a throwaway git repository, runs the built
//! binary in it, and reads stdout, stderr, the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, and the trial of a rule that joined `core` at edition 4.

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

const C3_REQUIRED: &str = "no-unsafe-double-checked-locking = \"required\"";

const MESSAGE: &str = "this double-checked lock reads a field that isn't `volatile`, so another thread can see an object before it's built";
const FIX: &str = "declare the field `volatile`, or use a holder class";

const BAD_JAVA: &str = "src/rules/no_unsafe_double_checked_locking/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_unsafe_double_checked_locking/examples/java/good.java";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the word `synchronized`, which the finding starts at.
const BAD_JAVA_PLACES: [(usize, usize); 12] = [
    (25, 13),
    (37, 13),
    (49, 13),
    (62, 13),
    (76, 13),
    (89, 13),
    (100, 13),
    (111, 13),
    (124, 13),
    (136, 13),
    (157, 17),
    (176, 13),
];

/// The concise output of C3 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!(
                "{path}:{line}:{column}: {level} C3[no-unsafe-double-checked-locking] {MESSAGE}; fix: {FIX}\n"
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

/// A class whose lazy field is not `volatile`: one finding, at line 7, column 13. The logger
/// is declared first, so a pattern that read the first field that is not `volatile` would
/// miss it.
const LAZY_IN_JAVA: &str = "class Registry {\n    private static final Logger LOG = null;\n    private static Helper instance;\n\n    static Helper get() {\n        if (instance == null) {\n            synchronized (Registry.class) {\n                if (instance == null) {\n                    instance = new Helper();\n                }\n            }\n        }\n        return instance;\n    }\n}\n";

/// The same class with a `volatile` field: no finding.
const VOLATILE_IN_JAVA: &str = "class Registry {\n    private static final Logger LOG = null;\n    private static volatile Helper instance;\n\n    static Helper get() {\n        if (instance == null) {\n            synchronized (Registry.class) {\n                if (instance == null) {\n                    instance = new Helper();\n                }\n            }\n        }\n        return instance;\n    }\n}\n";

/// The place of the one finding of [`LAZY_IN_JAVA`].
const LAZY_PLACE: [(usize, usize); 1] = [(7, 13)];

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_lock_and_exits_1() {
    let repo = Repo::with_rules(C3_REQUIRED);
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
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track("src/Good.java", &example(GOOD_JAVA));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_lazy_field_behind_a_logger_is_a_finding_and_the_same_field_with_volatile_is_not() {
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track("src/Registry.java", LAZY_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Registry.java", &LAZY_PLACE)
    );

    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track("src/Registry.java", VOLATILE_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track("src/Registry.java", LAZY_IN_JAVA);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this double-checked lock is unsafe: the field isn't `volatile`"),
        "{text}"
    );
    assert!(
        text.contains(
            "declare the field `volatile`, or replace the lazy field with a holder class"
        ),
        "{text}"
    );
    assert!(text.contains("src/Registry.java:7"), "{text}");
}

#[test]
fn an_allow_that_names_the_rule_covers_the_lock_on_the_next_line() {
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track(
        "src/Registry.java",
        "class Registry {\n    private static Helper instance;\n\n    static Helper get() {\n        if (instance == null) {\n            // proctor: allow no-unsafe-double-checked-locking: Helper has only final fields\n            synchronized (Registry.class) {\n                if (instance == null) {\n                    instance = new Helper();\n                }\n            }\n        }\n        return instance;\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no Java file (test 4). The rule holds in Java only: C#'s memory model and
// its `Lazy<T>` idiom differ, TypeScript has no shared-memory threads, and safe Rust has no data
// race.

#[test]
fn a_rules_line_in_a_repository_with_no_java_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/view.tsx", "export const view = () => <p />;\n");
    repo.track("src/Job.cs", "class Job { Helper h; }\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn double_checked_locking_in_a_csharp_or_typescript_file_is_no_finding_because_the_rule_has_no_pattern()
 {
    let repo = Repo::with_rules(C3_REQUIRED);
    repo.track(
        "src/Registry.cs",
        "class Registry {\n    private static Helper instance;\n    static Helper Get() {\n        if (instance == null) {\n            lock (gate) {\n                if (instance == null) {\n                    instance = new Helper();\n                }\n            }\n        }\n        return instance;\n    }\n}\n",
    );
    repo.track(
        "src/registry.ts",
        "let instance: Helper | null = null;\nexport function get(): Helper {\n  if (instance === null) {\n    instance = new Helper();\n  }\n  return instance;\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The trial of a rule that joined `core` at edition 4. C4 `no-interrupt-swallow` (edition 5) and
// C5 `no-lock-without-finally-unlock` (edition 6) and C6 `no-equals-without-hashcode` (edition 7)
// joined later, so they are on trial beside C3 until `reviewed` is 7.

/// The note when a `[rules]` line has taken C3 out of the trial: C4, C5 and C6 are on trial.
const TRIAL_NOTE_C4_TO_C6: &str = "proctor: core is at edition 19 and you reviewed edition 3. On trial, running report-only: no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 3: C3 to C6 are on trial, and `reviewed` moves to 7.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 3. On trial, running report-only: no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_3_the_lock_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(3, "");
    repo.track("src/Registry.java", LAZY_IN_JAVA);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        concise_at("report-only", "src/Registry.java", &LAZY_PLACE)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_9_the_lock_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/Registry.java", LAZY_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Registry.java", &LAZY_PLACE)
    );
    assert_eq!(notes(&output), secret_trial_note(9));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(3, C3_REQUIRED);
    repo.track("src/Registry.java", LAZY_IN_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Registry.java", &LAZY_PLACE)
    );
    assert_eq!(notes(&output), TRIAL_NOTE_C4_TO_C6);
}

#[test]
fn in_a_repository_with_only_rust_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(3, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(notes(&check), rust_trial_note(3));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 3; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_java_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(3, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(3));

    repo.dir
        .child("src/Registry.java")
        .write_str(LAZY_IN_JAVA)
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
        concise_at("report-only", "src/Registry.java", &LAZY_PLACE)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 3; on trial: no-unsafe-double-checked-locking, no-interrupt-swallow, no-lock-without-finally-unlock, no-equals-without-hashcode, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
    let text = explain("no-unsafe-double-checked-locking");

    assert!(
        text.starts_with(
            "pack: core (edition 4); recommended level: required; languages: Java\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-unsafe-double-checked-locking (C3)\n"),
        "{text}"
    );
    for language in ["C#", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    assert!(text.contains("OnceLock"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_4_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C3 no-unsafe-double-checked-locking: recommended level required, edition 4; languages: Java\n"
        ),
        "{text}"
    );
}
