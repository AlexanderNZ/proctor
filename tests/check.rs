//! Black-box tests of `proctor check` (docs/design/check-engine.md): each test
//! makes a throwaway git repository, runs the built binary in it, and reads
//! stdout, stderr, the exit code and the files.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// A source file that R1 flags once, on line 2.
const SWALLOWS: &str = "fn drop_it(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n";

const R1_BAD: &str = "src/rules/no_swallowed_error/examples/rust/bad.rs";
const R1_GOOD: &str = "src/rules/no_swallowed_error/examples/rust/good.rs";

const R1_MESSAGE: &str = "the error is matched and dropped";
const R1_FIX: &str = "handle the error, return it with `?`, or say in code why it's safe to ignore";

/// The concise output for a copy of R1's `bad.rs` at `src/bad.rs`. Each line
/// was worked out by hand from the marked lines of the example: the line of the
/// marker, and the column where the dropped handler starts (9 for a match arm
/// in a function, 5 for an `if let` or a statement).
const BAD_RS_CONCISE: &str = "\
src/bad.rs:9:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:16:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:23:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:33:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:41:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:46:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:50:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:59:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:66:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:75:9: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:83:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:90:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:96:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
src/bad.rs:100:5: required R1[no-swallowed-error] the error is matched and dropped; fix: handle the error, return it with `?`, or say in code why it's safe to ignore
";

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
}

impl Repo {
    /// An empty repository with no `.proctor/`.
    fn new() -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        repo
    }

    /// A repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self::new();
        repo.write(".proctor/config.toml", config);
        repo
    }

    /// A repository that turns the given rules on.
    fn with_rules(rules: &str) -> Self {
        Self::with_config(&format!("[rules]\n{rules}\n"))
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn git(&self, args: &[&str]) {
        let output = Process::new("git")
            .args(args)
            .current_dir(self.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} failed: {output:?}");
    }

    fn write(&self, file: &str, text: &str) {
        self.dir.child(file).write_str(text).unwrap();
    }

    /// Write a file and stage it, so git tracks it.
    fn track(&self, file: &str, text: &str) {
        self.write(file, text);
        self.git(&["add", file]);
    }

    /// Run `proctor check` with `args` in `directory` of the repository.
    fn check_in(&self, directory: &str, args: &[&str]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .args(args)
            .current_dir(self.path().join(directory))
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str]) -> Output {
        self.check_in("", args)
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

const R1_REQUIRED: &str = "no-swallowed-error = \"required\"";
const R1_FLAGGED: &str = "no-swallowed-error = \"flagged\"";

#[test]
fn a_repository_with_no_proctor_folder_gets_one_line_on_stderr_and_exit_0() {
    let repo = Repo::new();
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    let notice = stderr(&output);
    assert_eq!(notice.lines().count(), 1, "{notice}");
    assert!(notice.contains("not opted in"), "{notice}");
}

#[test]
fn an_unknown_rule_name_exits_2_and_names_the_file_and_the_key() {
    let repo = Repo::with_rules("no-such-rule = \"required\"");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(message.contains("config.toml"), "{message}");
    assert!(message.contains("no-such-rule"), "{message}");
}

#[test]
fn an_unknown_level_exits_2_and_names_the_file_and_the_key() {
    let repo = Repo::with_rules("no-swallowed-error = \"strict\"");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(message.contains("config.toml"), "{message}");
    assert!(message.contains("no-swallowed-error"), "{message}");
    assert!(message.contains("strict"), "{message}");
    assert!(
        message.contains("the levels are \"required\", \"flagged\" and \"off\""),
        "{message}"
    );
}

#[test]
fn a_level_that_is_not_text_exits_2_and_names_the_key() {
    let repo = Repo::with_rules("no-swallowed-error = true");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("no-swallowed-error"));
}

#[test]
fn the_level_report_only_is_not_available_yet_so_it_exits_2() {
    let repo = Repo::with_rules("no-swallowed-error = \"report-only\"");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("report-only"));
}

#[test]
fn a_rules_entry_that_is_not_a_table_exits_2() {
    let repo = Repo::with_config("rules = \"all\"\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("rules"));
}

#[test]
fn a_configuration_that_is_not_toml_exits_2_and_names_the_file() {
    let repo = Repo::with_config("[rules\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("config.toml"));
}

#[test]
fn a_configuration_with_a_gate_and_rules_is_valid() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{R1_REQUIRED}\n\n[[gate]]\nid = \"search-first\"\nguards = \"code-search\"\nopens-on = {{ command = [\"prepare\", \"session\"] }}\nreason = \"Prepare first.\"\n"
    ));
    repo.track("src/lib.rs", "fn fine() {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn files_that_match_an_exclude_glob_are_not_checked() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{R1_REQUIRED}\n\n[check]\nexclude = [\"fixtures/**\", \"*.generated.rs\"]\n"
    ));
    repo.track("fixtures/deep/bad.rs", SWALLOWS);
    repo.track("api.generated.rs", SWALLOWS);
    repo.track("src/kept.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let findings = stdout(&output);
    assert!(findings.starts_with("src/kept.rs:2:5: "), "{findings}");
    assert_eq!(findings.lines().count(), 1, "{findings}");
    assert!(
        stderr(&output).contains(" in 1 file, "),
        "an excluded file is not counted: {}",
        stderr(&output)
    );
}

#[test]
fn an_exclude_glob_that_does_not_parse_exits_2_and_names_the_key() {
    let repo = Repo::with_config("[check]\nexclude = [\"src/[\"]\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(
        message.contains("config.toml") && message.contains("check.exclude"),
        "{message}"
    );
}

#[test]
fn an_exclude_that_is_not_a_list_of_text_exits_2_and_names_the_key() {
    let repo = Repo::with_config("[check]\nexclude = \"src/**\"\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("check.exclude"));
}

#[test]
fn an_unknown_key_in_the_check_table_exits_2_and_names_it() {
    let repo = Repo::with_config("[check]\nexlude = [\"src/**\"]\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("exlude"));
}

#[test]
fn a_configuration_with_an_unknown_top_level_key_exits_2() {
    let repo = Repo::with_config("[surprise]\nkey = 1\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(
        message.contains("config.toml") && message.contains("surprise"),
        "{message}"
    );
    assert!(
        message.contains(
            "unknown top-level key `surprise`; the file holds `[[gate]]` tables and the `[rules]` and `[check]` tables"
        ),
        "{message}"
    );
}

#[test]
fn a_configuration_with_no_rules_checks_nothing_and_exits_0() {
    let repo = Repo::with_config("");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_proctor_folder_with_no_configuration_file_turns_no_rule_on() {
    let repo = Repo::new();
    repo.write(".proctor/notes.md", "no configuration yet\n");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(!stderr(&output).contains("not opted in"));
}

#[test]
fn a_configuration_file_that_cannot_be_read_exits_2_and_names_the_file() {
    let repo = Repo::new();
    // A folder where the file belongs: reading it fails, and it is not "missing".
    fs::create_dir_all(repo.path().join(".proctor/config.toml")).unwrap();

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("config.toml"));
}

#[test]
fn a_required_finding_exits_1_and_is_printed_on_stdout() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:2:5: required R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n")
    );
}

#[test]
fn a_flagged_finding_is_printed_and_exits_0() {
    let repo = Repo::with_rules(R1_FLAGGED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:2:5: flagged R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n")
    );
}

#[test]
fn a_flagged_finding_exits_1_with_strict() {
    let repo = Repo::with_rules(R1_FLAGGED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("flagged R1[no-swallowed-error]"));
}

#[test]
fn strict_with_no_finding_still_exits_0() {
    let repo = Repo::with_rules(R1_FLAGGED);
    repo.track("src/lib.rs", "fn fine() {}\n");

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_off_rule_does_not_run() {
    let repo = Repo::with_rules("no-swallowed-error = \"off\"");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_rule_that_is_not_named_does_not_run() {
    let repo = Repo::with_rules("");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_copy_of_the_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), BAD_RS_CONCISE);
}

#[test]
fn a_copy_of_the_good_example_has_no_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/good.rs", &example(R1_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn findings_are_sorted_by_file_then_line_and_the_same_on_every_run() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let twice = "fn a(r: Result<(), E>) {\n    r.ok();\n}\nfn b(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n";
    // Written in the reverse of the expected order.
    repo.track("src/z.rs", SWALLOWS);
    repo.track("src/a.rs", twice);
    repo.track("lib/m.rs", SWALLOWS);

    let first = repo.check(&[]);
    let second = repo.check(&[]);

    let locations: Vec<String> = stdout(&first)
        .lines()
        .map(|line| line.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        locations,
        [
            "lib/m.rs:2:5:",
            "src/a.rs:2:5:",
            "src/a.rs:5:5:",
            "src/z.rs:2:5:"
        ]
    );
    assert_eq!(stdout(&first), stdout(&second));
}

#[test]
fn a_column_counts_characters_not_bytes() {
    let repo = Repo::with_rules(R1_REQUIRED);
    // The two-byte letter in the string before the statement starts it at character 18, byte 19.
    repo.track(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    let s = \"\u{e9}\"; r.ok();\n}\n",
    );

    let output = repo.check(&[]);

    assert!(
        stdout(&output).starts_with("src/lib.rs:2:18: "),
        "{}",
        stdout(&output)
    );
}

#[test]
fn only_findings_go_to_stdout_and_the_summary_goes_to_stderr() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);
    repo.track("src/other.rs", "fn fine() {}\n");

    let output = repo.check(&[]);

    assert_eq!(stdout(&output).lines().count(), 1);
    let summary = stderr(&output);
    assert!(
        summary.starts_with("1 finding (1 required, 0 flagged) in 2 files, "),
        "{summary}"
    );
}

#[test]
fn files_in_a_language_proctor_does_not_check_are_skipped() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("notes.txt", SWALLOWS);
    repo.track("script.py", "try:\n    f()\nexcept Exception:\n    pass\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_new_file_that_is_not_ignored_is_checked_and_an_ignored_one_is_not() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(".gitignore", "ignored.rs\n");
    // Written, never staged.
    repo.write("untracked.rs", SWALLOWS);
    repo.write("ignored.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let findings = stdout(&output);
    assert!(findings.starts_with("untracked.rs:2:5: "), "{findings}");
    assert_eq!(findings.lines().count(), 1, "{findings}");
}

#[test]
fn a_tracked_file_that_was_deleted_from_the_working_tree_is_skipped() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/gone.rs", SWALLOWS);
    fs::remove_file(repo.path().join("src/gone.rs")).unwrap();

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_file_that_is_not_utf8_exits_2_and_names_the_file() {
    let repo = Repo::with_rules(R1_REQUIRED);
    fs::create_dir_all(repo.path().join("src")).unwrap();
    fs::write(repo.path().join("src/binary.rs"), [0xff, 0xfe, 0x00]).unwrap();

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("src/binary.rs"));
}

#[test]
fn check_run_in_a_subfolder_checks_the_whole_repository_with_paths_from_its_top() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check_in("src", &[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).starts_with("src/lib.rs:2:5: "));
}

#[test]
fn check_outside_a_git_repository_exits_2() {
    let directory = TempDir::new().unwrap();

    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("check")
        .current_dir(directory.path())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("git repository"));
}

/// Every file under `root` with its text, sorted by path.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(directory: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    let mut found = Vec::new();
    walk(root, &mut found);
    found.sort();
    found
}

#[test]
fn check_leaves_every_file_of_the_repository_as_it_was() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));
    repo.track("src/lib.rs", SWALLOWS);
    repo.write("untracked.rs", SWALLOWS);
    let before = snapshot(repo.path());

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(snapshot(repo.path()), before);
}
