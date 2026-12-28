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

const R1_JAVA_BAD: &str = "src/rules/no_swallowed_error/examples/java/bad.java";
const R1_JAVA_GOOD: &str = "src/rules/no_swallowed_error/examples/java/good.java";

const R1_TS_BAD: &str = "src/rules/no_swallowed_error/examples/typescript/bad.ts";
const R1_TS_GOOD: &str = "src/rules/no_swallowed_error/examples/typescript/good.ts";
const R1_TSX_BAD: &str = "src/rules/no_swallowed_error/examples/tsx/bad.tsx";
const R1_TSX_GOOD: &str = "src/rules/no_swallowed_error/examples/tsx/good.tsx";

/// The line and column of each finding that a copy of R1's `bad.ts` gives. Each pair was worked
/// out by hand from the marked lines of the example: the line of the marker, and the column of
/// the `catch` that starts the finding (7 after `} ` in a method, 9 in a nested block, 8 in a
/// call chain).
const BAD_TS_PLACES: [(usize, usize); 18] = [
    (14, 7),
    (20, 7),
    (27, 7),
    (33, 7),
    (41, 7),
    (49, 7),
    (57, 7),
    (65, 7),
    (73, 7),
    (81, 7),
    (94, 9),
    (100, 9),
    (104, 9),
    (108, 9),
    (112, 9),
    (118, 9),
    (122, 9),
    (130, 8),
];

/// The same for a copy of R1's `bad.tsx`.
const BAD_TSX_PLACES: [(usize, usize); 3] = [(18, 8), (24, 7), (30, 7)];

/// The concise output of R1 at each of `places` (line, column) in `path`.
fn r1_concise(path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!(
                "{path}:{line}:{column}: required R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n"
            )
        })
        .collect::<Vec<_>>()
        .concat()
}

const R1_CSHARP_BAD: &str = "src/rules/no_swallowed_error/examples/csharp/bad.cs";
const R1_CSHARP_GOOD: &str = "src/rules/no_swallowed_error/examples/csharp/good.cs";

const R1_MESSAGE: &str = "the error is dropped, not handled";
const R1_FIX: &str =
    "handle the error, pass it to the caller, or say in code why it's safe to ignore";

/// The concise output for a copy of R1's `bad.rs` at `src/bad.rs`. Each line
/// was worked out by hand from the marked lines of the example: the line of the
/// marker, and the column where the dropped handler starts (9 for a match arm
/// in a function, 5 for an `if let` or a statement).
const BAD_RS_CONCISE: &str = "\
src/bad.rs:9:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:16:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:23:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:33:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:41:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:46:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:50:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:59:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:66:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:75:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:83:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:90:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:96:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/bad.rs:100:5: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
";

/// The concise output for a copy of R1's `bad.java` at `src/Bad.java`. Each line
/// was worked out by hand from the marked lines of the example: the line of the
/// marker, and the column of the `catch` (11 after `} ` in a method, 15 in the
/// nested one).
const BAD_JAVA_CONCISE: &str = "\
src/Bad.java:12:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:18:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:25:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:33:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:41:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:49:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:57:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:65:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:73:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:81:11: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.java:94:15: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
";

/// The concise output for a copy of R1's `bad.cs` at `src/Bad.cs`. Each line was
/// worked out by hand from the marked lines of the example: the line of the
/// marker, and the column of the `catch` (9 in a method, 13 in the nested one).
const BAD_CSHARP_CONCISE: &str = "\
src/Bad.cs:17:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:26:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:37:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:46:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:58:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:70:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:82:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:94:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:106:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:118:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:130:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:144:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:156:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/Bad.cs:171:13: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
";

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
    /// The state folder that each `check` run gets, so no test writes to the real one.
    state: TempDir,
}

impl Repo {
    /// An empty repository with no `.proctor/`.
    fn new() -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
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
        self.check_with_env(directory, args, &[])
    }

    /// Run `proctor check` with `env` set. The colour variables of the caller are removed first,
    /// so a test does not depend on the terminal that runs it.
    fn check_with_env(&self, directory: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .args(args)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .envs(env.iter().copied())
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.path().join(directory))
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str]) -> Output {
        self.check_in("", args)
    }

    /// The lines of the findings log: the one file `<state>/proctor/findings/<repository>/<date>.jsonl`.
    /// An empty list when no log exists.
    fn log_lines(&self) -> Vec<String> {
        let findings = self.state.path().join("proctor").join("findings");
        if !findings.exists() {
            return Vec::new();
        }
        let mut files = Vec::new();
        for repository in fs::read_dir(&findings).unwrap() {
            for file in fs::read_dir(repository.unwrap().path()).unwrap() {
                files.push(file.unwrap().path());
            }
        }
        assert_eq!(
            files.len(),
            1,
            "one log file for one repository and day: {files:?}"
        );
        let name = files[0].file_name().unwrap().to_str().unwrap().to_owned();
        let date = name.strip_suffix(".jsonl").unwrap_or_default();
        let digits = date.chars().filter(char::is_ascii_digit).count();
        assert!(
            date.len() == 10
                && date.as_bytes()[4] == b'-'
                && date.as_bytes()[7] == b'-'
                && digits == 8,
            "the log is named <YYYY-MM-DD>.jsonl: {name}"
        );
        fs::read_to_string(&files[0])
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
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
        message.contains("the levels are \"required\", \"flagged\", \"report-only\" and \"off\""),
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
fn the_unknown_key_error_of_the_check_table_lists_the_keys_of_the_test_paths() {
    let repo = Repo::with_config("[check]\ntest-path = [\"spec/**\"]\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    let message = stderr(&output);
    assert!(
        message.contains(
            "check.test-path: unknown key; the table holds `exclude`, `test-paths` and `drop-test-paths`"
        ),
        "{message}"
    );
}

#[test]
fn a_drop_test_paths_glob_that_is_not_in_the_default_list_exits_2_and_names_the_key_and_the_glob() {
    // `**/fixture/**` is a typo of the default glob `**/fixtures/**`: it must not leave the
    // default glob in place with no word.
    let repo = Repo::with_config(&format!(
        "[rules]\n{R1_REQUIRED}\n\n[check]\ndrop-test-paths = [\"**/fixture/**\"]\n"
    ));
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(
        message.contains("config.toml")
            && message.contains("check.drop-test-paths")
            && message.contains("\"**/fixture/**\"")
            && message.contains("is not in the default test paths"),
        "{message}"
    );
}

#[test]
fn a_test_paths_or_drop_test_paths_glob_that_does_not_parse_exits_2_and_names_the_key() {
    for key in ["test-paths", "drop-test-paths"] {
        let repo = Repo::with_config(&format!("[check]\n{key} = [\"src/[\"]\n"));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(2), "{key}");
        let message = stderr(&output);
        assert!(
            message.contains("config.toml") && message.contains(&format!("`check.{key}`")),
            "{key}: {message}"
        );
    }
}

#[test]
fn a_test_paths_glob_that_leaves_the_repository_exits_2_and_names_the_key() {
    let repo = Repo::with_config("[check]\ntest-paths = [\"../spec/**\"]\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("`check.test-paths` holds the glob \"../spec/**\""),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_test_paths_or_drop_test_paths_that_is_not_a_list_of_text_exits_2_and_names_the_key() {
    for (key, value) in [
        ("test-paths", "\"spec/**\""),
        ("drop-test-paths", "[\"**/fixtures/**\", 3]"),
    ] {
        let repo = Repo::with_config(&format!("[check]\n{key} = {value}\n"));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(2), "{key}");
        let message = stderr(&output);
        assert!(
            message.contains(&format!(
                "check.{key}: must be a list of globs, each one text"
            )),
            "{key}: {message}"
        );
    }
}

#[test]
fn test_paths_and_drop_test_paths_that_proctor_accepts_change_no_finding_of_a_rule_that_reads_test_code()
 {
    // R1 does not skip test code, so a file under a default test path, under an added one and
    // under a dropped one each gives its finding, with each valid form of the two keys.
    for check in [
        "[check]\ntest-paths = []\ndrop-test-paths = []\n",
        "[check]\ntest-paths = [\"spec/**\"]\ndrop-test-paths = [\"**/fixtures/**\"]\n",
        "[check]\ntest-paths = [\"./spec/**\"]\ndrop-test-paths = [\"./**/fixtures/**\", \"**/e2e/**\"]\n",
    ] {
        let repo = Repo::with_config(&format!("[rules]\n{R1_REQUIRED}\n\n{check}"));
        repo.track("fixtures/a.rs", SWALLOWS);
        repo.track("spec/a.rs", SWALLOWS);
        repo.track("src/main.rs", SWALLOWS);
        repo.track("src/test/a.rs", SWALLOWS);

        let output = repo.check(&["--format", "concise"]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{check}: {}",
            stderr(&output)
        );
        let findings = stdout(&output);
        let paths: Vec<&str> = findings
            .lines()
            .map(|line| line.split(':').next().unwrap_or_default())
            .collect();
        assert_eq!(
            paths,
            ["fixtures/a.rs", "spec/a.rs", "src/main.rs", "src/test/a.rs"],
            "{check}"
        );
    }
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
            "unknown top-level key `surprise`; the file holds `[[gate]]` tables and the `[rules]`, `[check]`, `[packs]`, `[layers]` and `[thresholds]` tables"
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
fn a_copy_of_the_java_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Bad.java", &example(R1_JAVA_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), BAD_JAVA_CONCISE);
}

#[test]
fn a_copy_of_the_java_good_example_has_no_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Good.java", &example(R1_JAVA_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.ts", &example(R1_TS_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r1_concise("src/bad.ts", &BAD_TS_PLACES));
}

#[test]
fn a_copy_of_the_typescript_good_example_has_no_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/good.ts", &example(R1_TS_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Bad.tsx", &example(R1_TSX_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r1_concise("src/Bad.tsx", &BAD_TSX_PLACES));
}

#[test]
fn a_copy_of_the_tsx_good_example_has_no_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Good.tsx", &example(R1_TSX_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn ts_mts_and_cts_files_are_read_as_typescript() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let source = "try {\n  run();\n} catch (e) {}\n";
    repo.track("src/a.ts", source);
    repo.track("src/b.mts", source);
    repo.track("src/c.cts", source);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        ["src/a.ts", "src/b.mts", "src/c.cts"]
            .iter()
            .map(|path| r1_concise(path, &[(3, 3)]))
            .collect::<String>()
    );
}

#[test]
fn a_tsx_file_is_read_with_the_grammar_that_reads_jsx() {
    // The TypeScript grammar cannot read this JSX, and then it does not find the `catch` after it.
    let repo = Repo::with_rules(R1_REQUIRED);
    let source = "export function view() {\n  const el = <p>hi</p>;\n  try {\n    run();\n  } catch (e) {}\n  return el;\n}\n";
    repo.track("src/view.tsx", source);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r1_concise("src/view.tsx", &[(5, 5)]));
}

#[test]
fn typescript_code_is_not_read_in_a_file_with_another_extension() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("notes.txt", &example(R1_TS_BAD));
    repo.track("src/script.js", "try { run(); } catch (e) {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_block_comment_is_not_an_allow_comment_in_typescript() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/block.ts",
        "try {\n  run();\n/* proctor: allow no-swallowed-error: the block form is not an allow */\n} catch (e) {}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r1_concise("src/block.ts", &[(4, 3)]));
}

#[test]
fn a_reasoned_allow_comment_covers_a_typescript_catch_and_a_promise_catch() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/allowed.ts",
        "export function f(job: Promise<void>) {\n  try {\n    run();\n  // proctor: allow no-swallowed-error: run fails when the cache is cold, which is normal\n  } catch (e) {}\n  job\n    .then(next)\n    // proctor: allow no-swallowed-error: the job reports its own failure\n    .catch(() => {});\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn java_code_is_read_by_its_extension_and_rust_code_is_not_read_as_java() {
    let repo = Repo::with_rules(R1_REQUIRED);
    // An empty catch in a file that is not `.java` is not checked as Java, and Rust syntax in a
    // `.java` file is not a Rust finding.
    repo.track("notes.txt", &example(R1_JAVA_BAD));
    repo.track("src/Wrong.java", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_reasoned_allow_comment_covers_a_java_catch() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/Allowed.java",
        "class A {\n    void f() {\n        try {\n            g();\n        // proctor: allow no-swallowed-error: g fails when the cache is cold, which is normal\n        } catch (RuntimeException e) {}\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Bad.cs", &example(R1_CSHARP_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), BAD_CSHARP_CONCISE);
}

#[test]
fn a_copy_of_the_csharp_good_example_has_no_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/Good.cs", &example(R1_CSHARP_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn csharp_code_is_read_by_its_extension_and_rust_code_is_not_read_as_csharp() {
    let repo = Repo::with_rules(R1_REQUIRED);
    // An empty catch in a file that is not `.cs` is not checked as C#, and Rust syntax in a `.cs`
    // file is not a Rust finding.
    repo.track("notes.txt", &example(R1_CSHARP_BAD));
    repo.track("src/Wrong.cs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_reasoned_allow_comment_covers_a_csharp_catch() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/Allowed.cs",
        "class A\n{\n    void F()\n    {\n        try { G(); }\n        // proctor: allow no-swallowed-error: G fails when the cache is cold, which is normal\n        catch (IOException) { }\n    }\n}\n",
    );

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
        summary.starts_with("1 finding (1 required, 0 flagged, 0 report-only) in 2 files, "),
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

// Report-only, the findings log, the jsonl format and fingerprints
// (docs/design/check-engine.md).

const R1_REPORT_ONLY: &str = "no-swallowed-error = \"report-only\"";

/// Each line of `text` as JSON.
fn json_lines(text: &str) -> Vec<serde_json::Value> {
    text.lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The fingerprint of each finding that `check --format jsonl` printed.
fn fingerprints(output: &Output) -> Vec<String> {
    json_lines(&stdout(output))
        .iter()
        .map(|finding| finding["fingerprint"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_report_only_finding_exits_0_prints_nothing_and_lands_in_the_log() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let log = repo.log_lines();
    assert_eq!(log.len(), 1, "{log:?}");
    let finding = &json_lines(&log[0])[0];
    assert_eq!(finding["schema"], "proctor.finding/1");
    assert_eq!(finding["rule"], "no-swallowed-error");
    assert_eq!(finding["code"], "R1");
    assert_eq!(finding["level"], "report-only");
    assert_eq!(finding["path"], "src/lib.rs");
    assert_eq!(finding["line"], 2);
    assert_eq!(finding["column"], 5);
    assert_eq!(finding["message"], R1_MESSAGE);
    assert_eq!(finding["fix"], R1_FIX);
    let fingerprint = finding["fingerprint"].as_str().unwrap();
    assert!(
        fingerprint.len() == 64 && fingerprint.chars().all(|c| c.is_ascii_hexdigit()),
        "{fingerprint}"
    );
}

#[test]
fn each_run_appends_one_line_per_report_only_finding_to_the_log() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);
    repo.track("src/other.rs", SWALLOWS);

    let _ = repo.check(&[]);
    assert_eq!(repo.log_lines().len(), 2);
    let _ = repo.check(&[]);

    assert_eq!(repo.log_lines().len(), 4);
}

#[test]
fn a_check_with_no_report_only_finding_writes_no_log() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let _ = repo.check(&["--include-report-only"]);

    assert!(!repo.state.path().join("proctor").exists());
}

#[test]
fn include_report_only_prints_each_one_marked_and_still_logs_it() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:2:5: report-only R1[no-swallowed-error] {R1_MESSAGE}; fix: {R1_FIX}\n")
    );
    assert_eq!(repo.log_lines().len(), 1);
}

#[test]
fn include_report_only_never_changes_the_exit_code() {
    // Only report-only findings: 0 with the flag and without it, strict or not.
    let quiet = Repo::with_rules(R1_REPORT_ONLY);
    quiet.track("src/lib.rs", SWALLOWS);
    // A required finding as well: 1 with the flag and without it.
    let loud = Repo::with_rules(&format!("{R1_REQUIRED}\n"));
    loud.track("src/lib.rs", SWALLOWS);

    for args in [
        &["--include-report-only"][..],
        &["--include-report-only", "--strict"][..],
        &["--strict"][..],
        &[][..],
    ] {
        assert_eq!(quiet.check(args).status.code(), Some(0), "{args:?}");
        assert_eq!(loud.check(args).status.code(), Some(1), "{args:?}");
    }
}

#[test]
fn the_summary_counts_report_only_findings_that_were_not_printed() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert!(
        stderr(&output).starts_with("1 finding (0 required, 0 flagged, 1 report-only) in 1 file, "),
        "{}",
        stderr(&output)
    );
}

#[test]
fn format_jsonl_prints_one_object_per_finding_with_schema_level_and_fingerprint() {
    let repo = Repo::with_rules(R1_FLAGGED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(0));
    let found = json_lines(&stdout(&output));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["schema"], "proctor.finding/1");
    assert_eq!(found[0]["level"], "flagged");
    assert_eq!(found[0]["rule"], "no-swallowed-error");
    assert_eq!(found[0]["path"], "src/lib.rs");
    assert_eq!(found[0]["line"], 2);
    assert_eq!(found[0]["fingerprint"].as_str().unwrap().len(), 64);
}

#[test]
fn format_jsonl_leaves_report_only_findings_out_unless_asked() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);

    let quiet = repo.check(&["--format", "jsonl"]);
    let asked = repo.check(&["--format", "jsonl", "--include-report-only"]);

    assert_eq!(stdout(&quiet), "");
    assert_eq!(json_lines(&stdout(&asked)).len(), 1);
}

#[test]
fn an_unknown_format_exits_2() {
    let repo = Repo::with_rules(R1_REQUIRED);

    let output = repo.check(&["--format", "xml"]);

    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn the_log_and_jsonl_with_report_only_write_the_same_lines() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/b.rs", SWALLOWS);
    repo.track("src/a.rs", "fn f(r: Result<(), E>) {\n    r.ok();\n}\n");

    let output = repo.check(&["--format", "jsonl", "--include-report-only"]);

    let printed: Vec<String> = stdout(&output).lines().map(str::to_owned).collect();
    assert_eq!(printed.len(), 2);
    assert_eq!(repo.log_lines(), printed);
}

/// `SWALLOWS` with its swallowed error one function down, and `above` before it.
fn swallows_after(above: &str) -> String {
    format!("{above}fn drop_it(r: Result<(), E>) {{\n    if let Err(_) = r {{}}\n}}\n")
}

#[test]
fn a_finding_keeps_its_fingerprint_when_lines_are_added_above_it() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &swallows_after(""));
    let before = repo.check(&["--format", "jsonl"]);

    repo.write(
        "src/lib.rs",
        &swallows_after("// a comment\n\nfn other() {}\n\n"),
    );
    let after = repo.check(&["--format", "jsonl"]);

    assert_eq!(json_lines(&stdout(&after))[0]["line"], 6);
    assert_eq!(fingerprints(&before).len(), 1);
    assert_eq!(fingerprints(&before), fingerprints(&after));
}

#[test]
fn a_finding_keeps_its_fingerprint_when_only_whitespace_in_the_code_changes() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n",
    );
    let before = repo.check(&["--format", "jsonl"]);

    repo.write(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    if let   Err(_)\n        =  r   {}\n}\n",
    );
    let after = repo.check(&["--format", "jsonl"]);

    assert_eq!(fingerprints(&before).len(), 1);
    assert_eq!(fingerprints(&before), fingerprints(&after));
}

#[test]
fn a_finding_gets_a_new_fingerprint_when_the_offending_code_changes() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n",
    );
    let before = repo.check(&["--format", "jsonl"]);

    repo.write(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    if let Err(_) = other {}\n}\n",
    );
    let after = repo.check(&["--format", "jsonl"]);

    assert_eq!(fingerprints(&after).len(), 1);
    assert_ne!(fingerprints(&before), fingerprints(&after));
}

#[test]
fn the_same_code_in_another_function_or_another_file_has_another_fingerprint() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let body = "(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n";
    repo.track("src/lib.rs", &format!("fn first{body}fn second{body}"));
    repo.track("src/other.rs", &format!("fn first{body}"));

    let all = fingerprints(&repo.check(&["--format", "jsonl"]));

    assert_eq!(all.len(), 3);
    let distinct: std::collections::BTreeSet<&String> = all.iter().collect();
    assert_eq!(distinct.len(), 3, "{all:?}");
}

#[test]
fn the_same_java_catch_in_another_method_or_a_constructor_has_another_fingerprint() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let catch =
        "{\n        try {\n            g();\n        } catch (RuntimeException e) {}\n    }\n";
    repo.track(
        "src/A.java",
        &format!(
            "class A {{\n    A() {catch}    void first() {catch}    void second() {catch}}}\n"
        ),
    );

    let all = fingerprints(&repo.check(&["--format", "jsonl"]));

    assert_eq!(all.len(), 3);
    let distinct: std::collections::BTreeSet<&String> = all.iter().collect();
    assert_eq!(distinct.len(), 3, "{all:?}");
}

#[test]
fn the_same_java_catch_in_a_constructor_and_in_an_initializer_block_has_another_fingerprint() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let catch =
        "{\n        try {\n            g();\n        } catch (RuntimeException e) {}\n    }\n";
    // An initializer block is no method and no constructor, so no function name
    // belongs to it. Only the constructor name can set the two catches apart.
    repo.track(
        "src/A.java",
        &format!("class A {{\n    A() {catch}    {catch}}}\n"),
    );

    let all = fingerprints(&repo.check(&["--format", "jsonl"]));

    assert_eq!(all.len(), 2, "{all:?}");
    assert_ne!(all[0], all[1], "{all:?}");
}

#[test]
fn the_same_typescript_catch_in_another_kind_of_function_has_another_fingerprint() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let catch = "try { g(); } catch (e) {}";
    repo.track(
        "src/a.ts",
        &format!(
            "{catch}\nfunction first() {{ {catch} }}\nfunction* second() {{ {catch} }}\nclass A {{ third() {{ {catch} }} }}\n"
        ),
    );

    let all = fingerprints(&repo.check(&["--format", "jsonl"]));

    assert_eq!(all.len(), 4);
    let distinct: std::collections::BTreeSet<&String> = all.iter().collect();
    assert_eq!(distinct.len(), 4, "{all:?}");
}

#[test]
fn two_promise_catches_in_one_typescript_function_have_other_fingerprints_and_start_at_catch() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/a.ts",
        "function f() {\n  a.catch(() => {});\n  b\n    .catch((e) => console.error(e));\n}\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    let all = fingerprints(&output);
    assert_eq!(all.len(), 2, "{all:?}");
    assert_ne!(all[0], all[1], "{all:?}");
    // The position stays at the word `catch`, whatever code the fingerprint holds.
    let positions: Vec<(u64, u64)> = stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            (
                finding["line"].as_u64().unwrap(),
                finding["column"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(positions, [(2, 5), (4, 6)]);
}

#[test]
fn the_same_csharp_catch_in_another_method_a_constructor_or_a_local_function_has_another_fingerprint()
 {
    let repo = Repo::with_rules(R1_REQUIRED);
    let catch = "{\n        try { G(); }\n        catch (IOException) { }\n    }\n";
    repo.track(
        "src/A.cs",
        &format!(
            "class A\n{{\n    A() {catch}    void First() {catch}    void Second()\n    {{\n        try {{ G(); }}\n        catch (IOException) {{ }}\n        void Local() {catch}    }}\n    int P\n    {{\n        get {catch}    }}\n}}\n"
        ),
    );

    let all = fingerprints(&repo.check(&["--format", "jsonl"]));

    // Each function kind has a catch to differ from. The accessor catch has no
    // function around it. The catch that sits straight in `Second` has the same
    // function as the local function would have without its own kind. So the
    // removal of any one kind makes two fingerprints equal.
    assert_eq!(all.len(), 5);
    let distinct: std::collections::BTreeSet<&String> = all.iter().collect();
    assert_eq!(distinct.len(), 5, "{all:?}");
}

#[test]
fn a_report_only_finding_that_cannot_be_logged_warns_on_stderr_and_still_exits_0() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);
    // A file where the state folder belongs: no log folder can be made inside it.
    let blocker = repo.state.path().join("not-a-folder");
    fs::write(&blocker, "x").unwrap();

    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("check")
        .arg("--strict")
        .env("XDG_STATE_HOME", &blocker)
        .current_dir(repo.path())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(message.contains("warning"), "{message}");
    assert!(message.contains("not-a-folder"), "{message}");
    assert!(
        message.contains("1 finding (0 required, 0 flagged, 1 report-only)"),
        "the summary still ends the run: {message}"
    );
}

#[test]
fn a_report_only_finding_with_no_state_folder_to_name_warns_and_exits_0() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", SWALLOWS);
    let run = || {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .env_remove("XDG_STATE_HOME")
            .env_remove("HOME")
            .env_remove("LOCALAPPDATA")
            .current_dir(repo.path())
            .output()
            .unwrap()
    };

    let output = run();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(stderr(&output).contains("warning"), "{}", stderr(&output));
    assert!(stderr(&output).contains("state"), "{}", stderr(&output));

    // With nothing to log, no state folder is needed and nothing is said.
    repo.write("src/lib.rs", "fn fine() {}\n");
    let quiet = run();
    assert_eq!(quiet.status.code(), Some(0));
    assert!(!stderr(&quiet).contains("warning"), "{}", stderr(&quiet));
}

/// The exact `jsonl` output for one finding. The fingerprint is the SHA-256 of
/// `no-swallowed-error`, `src/lib.rs`, `drop_it` and `if let Err(_) = r {}`, with a
/// zero byte between the parts (design: "The fingerprint"), worked out with `shasum -a 256`.
const SWALLOWS_JSONL: &str = concat!(
    r#"{"schema":"proctor.finding/1","rule":"no-swallowed-error","code":"R1","level":"required","#,
    r#""path":"src/lib.rs","line":2,"column":5,"#,
    r#""message":"the error is dropped, not handled","#,
    r#""fix":"handle the error, pass it to the caller, or say in code why it's safe to ignore","#,
    r#""fingerprint":"e5f32a27193d364c8c435bd36051db23173c0d0002aeef47de158dd718f629bc"}"#,
    "\n"
);

#[test]
fn the_jsonl_output_for_a_finding_is_exactly_the_documented_line() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(stdout(&output), SWALLOWS_JSONL);
}

// Deliberate exceptions: the reasoned allow comment
// (docs/design/pattern-rules.md, "A deliberate exception, said in code").

/// `SWALLOWS` with `comment` on the line before the swallowed error (line 3).
fn allowed_above(comment: &str) -> String {
    format!("fn drop_it(r: Result<(), E>) {{\n    {comment}\n    if let Err(_) = r {{}}\n}}\n")
}

const ALLOW_R1: &str = "// proctor: allow no-swallowed-error: a missing entry is the normal case";

#[test]
fn an_allow_with_a_rule_and_a_reason_on_the_line_before_suppresses_the_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_at_the_end_of_the_line_of_the_finding_suppresses_it() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn drop_it(r: Result<(), E>) {{\n    if let Err(_) = r {{}} {ALLOW_R1}\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_covers_one_line_and_leaves_the_findings_after_it() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    {ALLOW_R1}\n    r.ok();\n    r.ok();\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(
        printed.starts_with("src/lib.rs:4:5: required R1"),
        "{printed}"
    );
    assert_eq!(printed.lines().count(), 1, "{printed}");
}

#[test]
fn an_allow_at_the_end_of_a_line_does_not_cover_the_line_after_it() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    let x = 1; {ALLOW_R1}\n    r.ok();\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(printed.contains("src/lib.rs:3:5: required R1"), "{printed}");
    assert!(
        printed.contains("src/lib.rs:2:16: required A3[allow-suppresses-nothing]"),
        "the allow covers line 2 only, and has nothing to suppress there: {printed}"
    );
}

#[test]
fn an_allow_with_a_blank_line_between_it_and_the_finding_covers_nothing() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    {ALLOW_R1}\n\n    r.ok();\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert!(printed.contains("src/lib.rs:4:5: required R1"), "{printed}");
    assert!(
        printed.contains("src/lib.rs:2:5: required A3[allow-suppresses-nothing]"),
        "{printed}"
    );
}

#[test]
fn one_allow_covers_every_finding_that_starts_on_its_line() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    {ALLOW_R1}\n    r.ok(); r.ok();\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains(", 2 allowed, "),
        "{}",
        stderr(&output)
    );
}

#[test]
fn two_allows_for_one_finding_are_both_used_and_neither_is_stale() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    {ALLOW_R1}\n    r.ok(); {ALLOW_R1}\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn two_allows_for_one_finding_give_the_reason_of_the_first() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        concat!(
            "fn f(r: Result<(), E>) {\n",
            "    // proctor: allow no-swallowed-error: the first reason\n",
            "    r.ok(); // proctor: allow no-swallowed-error: the second reason\n",
            "}\n",
        ),
    );

    let output = repo.check(&["--format", "jsonl"]);

    let lines = json_lines(&stdout(&output));
    assert_eq!(lines.len(), 1, "{}", stdout(&output));
    assert_eq!(lines[0]["reason"], "the first reason");
}

#[test]
fn an_allow_with_no_reason_suppresses_nothing_and_is_a_finding_of_its_own() {
    for comment in [
        "// proctor: allow no-swallowed-error",
        "// proctor: allow no-swallowed-error:",
        "// proctor: allow no-swallowed-error:   ",
        "// proctor: allow no-swallowed-error because it is fine",
    ] {
        let repo = Repo::with_rules(R1_REQUIRED);
        repo.track("src/lib.rs", &allowed_above(comment));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(1), "{comment}");
        let printed = stdout(&output);
        assert_eq!(printed.lines().count(), 2, "{comment}: {printed}");
        assert!(
            printed.contains("src/lib.rs:2:5: required A1[allow-needs-reason] "),
            "{comment}: {printed}"
        );
        assert!(
            printed.contains("src/lib.rs:3:5: required R1[no-swallowed-error] "),
            "the finding it covers stays: {comment}: {printed}"
        );
    }
}

#[test]
fn an_allow_naming_an_unknown_rule_suppresses_nothing_and_is_a_finding_of_its_own() {
    for comment in [
        "// proctor: allow no-swalowed-error: a typo",
        "// proctor: allow all: every rule at once",
        "// proctor: allow *: every rule at once",
        "// proctor: allow: no rule at all",
        "// proctor: allow allow-needs-reason: the findings about allow comments are not rules to allow",
    ] {
        let repo = Repo::with_rules(R1_REQUIRED);
        repo.track("src/lib.rs", &allowed_above(comment));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(1), "{comment}");
        let printed = stdout(&output);
        assert_eq!(printed.lines().count(), 2, "{comment}: {printed}");
        assert!(
            printed.contains("src/lib.rs:2:5: required A2[allow-names-unknown-rule] "),
            "{comment}: {printed}"
        );
        assert!(
            printed.contains("src/lib.rs:3:5: required R1[no-swallowed-error] "),
            "the finding it covers stays: {comment}: {printed}"
        );
    }
}

#[test]
fn an_allow_that_suppresses_nothing_is_a_finding_of_its_own() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn fine() {{\n    {ALLOW_R1}\n    let x = 1;\n}}\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert_eq!(printed.lines().count(), 1, "{printed}");
    assert!(
        printed.starts_with("src/lib.rs:2:5: required A3[allow-suppresses-nothing] "),
        "{printed}"
    );
}

#[test]
fn the_findings_about_allow_comments_say_what_is_wrong_and_what_to_do() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn f() {\n    // proctor: allow no-swallowed-error\n    // proctor: allow nothing-like-it: x\n    // proctor: allow no-swallowed-error: x\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(
        stdout(&output),
        concat!(
            "src/lib.rs:2:5: required A1[allow-needs-reason] this `proctor: allow` comment gives no reason, so it allows nothing; fix: write the reason after the rule name: `// proctor: allow <rule>: <reason>`\n",
            "src/lib.rs:3:5: required A2[allow-names-unknown-rule] this `proctor: allow` comment names no rule that proctor knows, so it allows nothing; fix: name one rule by its slug, as in `// proctor: allow no-swallowed-error: <reason>`; no comment can allow every rule\n",
            "src/lib.rs:4:5: required A3[allow-suppresses-nothing] this `proctor: allow` comment covers no finding of the rule it names; fix: remove the comment, or put it on the line before the finding or at the end of the line where the finding starts\n",
        )
    );
}

#[test]
fn text_that_looks_like_an_allow_but_is_not_a_line_comment_is_not_an_allow() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        concat!(
            "fn f(r: Result<(), E>) {\n",
            "    let _text = \"// proctor: allow no-swallowed-error: inside a string\";\n",
            "    r.ok();\n",
            "    /// proctor: allow no-swallowed-error: a doc comment is not an allow\n",
            "    r.ok();\n",
            "    // proctor: expect\n",
            "    r.ok();\n",
            "}\n",
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    let printed = stdout(&output);
    assert_eq!(
        printed.lines().count(),
        3,
        "no allow comment, so no finding about one: {printed}"
    );
    assert!(printed.contains("src/lib.rs:3:5: required R1"), "{printed}");
    assert!(printed.contains("src/lib.rs:5:5: required R1"), "{printed}");
    assert!(printed.contains("src/lib.rs:7:5: required R1"), "{printed}");
}

#[test]
fn the_summary_counts_the_allowed_findings_apart_from_the_findings() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));
    repo.track("src/other.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert!(
        stderr(&output).starts_with(
            "1 finding (1 required, 0 flagged, 0 report-only) in 2 files, 1 allowed, "
        ),
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_allowed_finding_never_fails_the_check_even_with_strict() {
    let repo = Repo::with_rules(R1_FLAGGED);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

    let output = repo.check(&["--strict"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

/// The `jsonl` line of the swallowed error of `allowed_above`, line 3, with its reason. The
/// fingerprint is the one of `SWALLOWS_JSONL`: an allow does not change the code or the function.
const ALLOWED_JSONL: &str = concat!(
    r#"{"schema":"proctor.finding/1","rule":"no-swallowed-error","code":"R1","level":"required","#,
    r#""path":"src/lib.rs","line":3,"column":5,"#,
    r#""message":"the error is dropped, not handled","#,
    r#""fix":"handle the error, pass it to the caller, or say in code why it's safe to ignore","#,
    r#""fingerprint":"e5f32a27193d364c8c435bd36051db23173c0d0002aeef47de158dd718f629bc","#,
    r#""allowed":true,"reason":"a missing entry is the normal case"}"#,
    "\n"
);

#[test]
fn jsonl_writes_an_allowed_finding_with_allowed_true_and_its_reason() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), ALLOWED_JSONL);
}

#[test]
fn jsonl_marks_only_the_allowed_findings_as_allowed() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("fn f(r: Result<(), E>) {{\n    {ALLOW_R1}\n    r.ok();\n    r.ok();\n}}\n"),
    );

    let output = repo.check(&["--format", "jsonl"]);

    let lines = json_lines(&stdout(&output));
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["line"], 3);
    assert_eq!(lines[0]["allowed"], true);
    assert_eq!(lines[1]["line"], 4);
    assert!(lines[1].get("allowed").is_none(), "{}", lines[1]);
    assert!(lines[1].get("reason").is_none(), "{}", lines[1]);
}

#[test]
fn an_allowed_report_only_finding_reaches_the_log_as_allowed() {
    let repo = Repo::with_rules(R1_REPORT_ONLY);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

    let output = repo.check(&["--format", "jsonl", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    let lines = json_lines(&stdout(&output));
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["level"], "report-only");
    assert_eq!(lines[0]["allowed"], true);
    assert_eq!(repo.log_lines(), [stdout(&output).trim_end()]);
}

#[test]
fn an_allow_is_left_alone_while_every_rule_is_off_or_not_named() {
    for rules in ["no-swallowed-error = \"off\"", ""] {
        let repo = Repo::with_rules(rules);
        repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

        let output = repo.check(&["--strict"]);

        assert_eq!(output.status.code(), Some(0), "{rules}");
        assert_eq!(stdout(&output), "", "{rules}");
    }
}

#[test]
fn no_allow_comment_is_read_while_no_rule_is_on() {
    let comment = "// proctor: allow no-such-rule: x";
    let quiet = Repo::with_rules("");
    quiet.track("src/lib.rs", &allowed_above(comment));
    assert_eq!(quiet.check(&[]).status.code(), Some(0));

    // The contrast: with a rule on, the same comment is a finding.
    let loud = Repo::with_rules(R1_FLAGGED);
    loud.track("src/lib.rs", &allowed_above(comment));
    assert!(stdout(&loud.check(&[])).contains("A2[allow-names-unknown-rule]"));
}

/// What `--format full` prints for `SWALLOWS` at `src/lib.rs`, with colour off. Worked out by
/// hand from how the Rust compiler shows an error: the title with the rule's code, the place,
/// the code with the problem underlined, the fix as `help:`, and the pointer to `explain`.
const SWALLOWS_FULL: &str = "\
error[R1]: the error is dropped, not handled
 --> src/lib.rs:2:5
  |
2 |     if let Err(_) = r {}
  |     ^^^^^^^^^^^^^^^^^^^^
  |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

";

/// What `--format full` prints for a copy of R1's `bad.rs` at `src/bad.rs`, with colour off.
/// Each block was read against the marked line of the example: the line number, the column
/// where the underline starts, and the first line of the dropped handler under it.
const BAD_RS_FULL: &str = "\
error[R1]: the error is dropped, not handled
 --> src/bad.rs:9:9
  |
9 |         Err(_) => {} // proctor: expect
  |         ^^^^^^^^^^^^
  |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:16:9
   |
16 |         Err(_) => (), // proctor: expect
   |         ^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:23:9
   |
23 |         Err(error) => { // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:33:9
   |
33 |         Err(e) if input.is_empty() => {} // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:41:9
   |
41 |         Result::Err(_) => {} // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:46:5
   |
46 |     if let Err(_) = cache.remove(key) {} // proctor: expect
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:50:5
   |
50 |     if let Err(_) = cache.remove(key) { // proctor: expect
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:59:9
   |
59 |         Err(error) => println!(\"cannot read {path}: {error}\"), // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:66:9
   |
66 |         Err(error) => { // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:75:9
   |
75 |         Err(error) => { // proctor: expect
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:83:5
   |
83 |     if let Err(error) = queue.push(job) { // proctor: expect
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:90:5
   |
90 |     if let Err(error) = queue.push(job) { // proctor: expect
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
  --> src/bad.rs:96:5
   |
96 |     fs::remove_file(path).ok(); // proctor: expect
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

error[R1]: the error is dropped, not handled
   --> src/bad.rs:100:5
    |
100 |     fs::read_dir(dir) // proctor: expect
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

";

#[test]
fn the_full_format_of_the_rule_example_matches_the_saved_example() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));

    let output = repo.check(&["--format", "full"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), BAD_RS_FULL);
}

#[test]
fn the_full_format_shows_the_code_underlined_with_the_fix_and_the_explain_pointer() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "full"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), SWALLOWS_FULL);
}

const ESCAPE: char = '\u{1b}';

#[test]
fn colour_is_off_when_the_output_is_not_a_terminal() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "full"]);

    assert!(!stdout(&output).contains(ESCAPE), "{}", stdout(&output));
}

#[test]
fn colour_is_on_when_the_environment_forces_it_so_the_off_cases_below_are_real() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check_with_env("", &["--format", "full"], &[("CLICOLOR_FORCE", "1")]);

    assert!(stdout(&output).contains(ESCAPE), "{}", stdout(&output));
    // The colour changes how the text looks, not what it says.
    let plain: String = stdout(&output)
        .split(ESCAPE)
        .enumerate()
        .map(|(index, part)| {
            if index == 0 {
                part
            } else {
                part.split_once('m').map_or(part, |(_, text)| text)
            }
        })
        .collect();
    assert_eq!(plain, SWALLOWS_FULL);
}

#[test]
fn no_color_in_the_environment_turns_colour_off() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check_with_env(
        "",
        &["--format", "full"],
        &[("CLICOLOR_FORCE", "1"), ("NO_COLOR", "1")],
    );

    assert_eq!(stdout(&output), SWALLOWS_FULL);
}

#[test]
fn the_no_color_flag_turns_colour_off() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check_with_env(
        "",
        &["--format", "full", "--no-color"],
        &[("CLICOLOR_FORCE", "1")],
    );

    assert_eq!(stdout(&output), SWALLOWS_FULL);
}

#[test]
fn a_flagged_finding_is_a_warning_and_a_report_only_finding_is_marked_report_only() {
    let flagged = Repo::with_rules(R1_FLAGGED);
    flagged.track("src/lib.rs", SWALLOWS);
    assert!(stdout(&flagged.check(&["--format", "full"])).starts_with("warning[R1]: "));

    let report_only = Repo::with_rules(R1_REPORT_ONLY);
    report_only.track("src/lib.rs", SWALLOWS);
    let output = report_only.check(&["--format", "full", "--include-report-only"]);
    assert!(
        stdout(&output).starts_with("report-only[R1]: "),
        "{}",
        stdout(&output)
    );
}

#[test]
fn the_full_format_underlines_from_the_column_when_a_wide_character_comes_first() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn drop_it(r: Result<(), E>) {\n    /* é */ if let Err(_) = r {}\n}\n",
    );

    let output = repo.check(&["--format", "full"]);

    assert_eq!(
        stdout(&output),
        "\
error[R1]: the error is dropped, not handled
 --> src/lib.rs:2:13
  |
2 |     /* é */ if let Err(_) = r {}
  |             ^^^^^^^^^^^^^^^^^^^^
  |
help: handle the error, pass it to the caller, or say in code why it's safe to ignore
see: proctor explain no-swallowed-error

"
    );
}

#[test]
fn the_full_format_has_no_block_for_an_allowed_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &allowed_above(ALLOW_R1));

    let output = repo.check(&["--format", "full"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_pointer_of_a_finding_about_an_allow_comment_leads_to_an_explanation() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        &allowed_above("// proctor: allow no-swallowed-error"),
    );

    let output = repo.check(&["--format", "full"]);

    let text = stdout(&output);
    assert!(text.contains("error[A1]: "), "{text}");
    assert!(
        text.contains("see: proctor explain allow-needs-reason\n"),
        "{text}"
    );
    let explained = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", "allow-needs-reason"])
        .output()
        .unwrap();
    assert_eq!(explained.status.code(), Some(0));
}

#[test]
fn the_full_format_shows_a_finding_far_down_a_file_with_its_own_line_number() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let filler = "// padding\n".repeat(40);
    repo.track("src/lib.rs", &format!("{filler}{SWALLOWS}"));

    let output = repo.check(&["--format", "full"]);

    let text = stdout(&output);
    assert!(text.contains(" --> src/lib.rs:42:5\n"), "{text}");
    assert!(text.contains("42 |     if let Err(_) = r {}\n"), "{text}");
    assert!(!text.contains("padding"), "{text}");
}

// R7b `no-call-without-timeout` (docs/design/limits-flags-and-sleeps.md).

const R7B_REQUIRED: &str = "no-call-without-timeout = \"required\"";

const R7B_RUST_BAD: &str = "src/rules/no_call_without_timeout/examples/rust/bad.rs";
const R7B_RUST_GOOD: &str = "src/rules/no_call_without_timeout/examples/rust/good.rs";

/// The concise output of R7b at each of `places` (line, column) in `path`.
fn r7b_concise(path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!(
                "{path}:{line}:{column}: required R7b[no-call-without-timeout] this HTTP client or call has no time limit; fix: give it a timeout\n"
            )
        })
        .collect::<Vec<_>>()
        .concat()
}

/// The line and column of each finding that a copy of R7b's `bad.rs` gives. Each pair was worked
/// out by hand from the marked lines of the example: the line of the marker, and the column where
/// the call starts (5 in a function body, 19 after `let builder = `, 20 after `Pool::register(`,
/// 13 after `let _ = `).
const R7B_BAD_RS_PLACES: [(usize, usize); 16] = [
    (11, 5),
    (15, 5),
    (19, 5),
    (23, 5),
    (31, 5),
    (38, 19),
    (43, 5),
    (47, 5),
    (51, 5),
    (55, 5),
    (61, 20),
    (67, 5),
    (68, 13),
    (69, 13),
    (70, 13),
    (71, 13),
];

#[test]
fn a_copy_of_the_r7b_rust_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/bad.rs", &example(R7B_RUST_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        r7b_concise("src/bad.rs", &R7B_BAD_RS_PLACES)
    );
}

#[test]
fn a_copy_of_the_r7b_rust_good_example_has_no_finding() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/good.rs", &example(R7B_RUST_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_flags_a_client_without_the_reqwest_prefix_when_a_use_line_imports_it_alone() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/lib.rs",
        "use reqwest::ClientBuilder;\n\nfn client() -> reqwest::Result<reqwest::Client> {\n    ClientBuilder::new().build()\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r7b_concise("src/lib.rs", &[(4, 5)]));
}

#[test]
fn r7b_flags_a_client_builder_without_the_reqwest_prefix_when_a_grouped_use_line_imports_it() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/lib.rs",
        "use reqwest::{ClientBuilder, Url};\n\nfn client(_base: Url) -> reqwest::Result<reqwest::Client> {\n    ClientBuilder::new().build()\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r7b_concise("src/lib.rs", &[(4, 5)]));
}

#[test]
fn r7b_flags_each_async_reqwest_path_written_from_the_crate_root() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/lib.rs",
        "async fn fetch(url: &str) -> reqwest::Result<()> {\n    \
         ::reqwest::get(url).await?;\n    \
         let _ = ::reqwest::Client::new();\n    \
         let _ = ::reqwest::Client::default();\n    \
         let _ = ::reqwest::Client::builder().build()?;\n    \
         let _ = ::reqwest::ClientBuilder::new().build()?;\n    \
         Ok(())\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        r7b_concise("src/lib.rs", &[(2, 5), (3, 13), (4, 13), (5, 13), (6, 13)])
    );
}

#[test]
fn r7b_leaves_the_blocking_client_alone_when_a_use_line_imports_it() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/lib.rs",
        "use reqwest::blocking::Client;\n\nfn client() -> Client {\n    Client::new()\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_leaves_a_client_type_of_the_file_alone_when_no_use_line_imports_reqwest() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/lib.rs",
        "struct Client;\n\nimpl Client {\n    fn new() -> Self {\n        Self\n    }\n}\n\nfn client() -> Client {\n    Client::new()\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

const R7B_JAVA_BAD: &str = "src/rules/no_call_without_timeout/examples/java/bad.java";
const R7B_JAVA_GOOD: &str = "src/rules/no_call_without_timeout/examples/java/good.java";

/// The same for a copy of R7b's `bad.java`: the column of `HttpRequest`, or of `java` in
/// `java.net.http.HttpRequest` (16 after `return `, 13 in an argument list on its own line, 25
/// after `return calls.of(`).
const R7B_BAD_JAVA_PLACES: [(usize, usize); 5] = [(13, 16), (17, 16), (31, 13), (39, 25), (45, 16)];

#[test]
fn a_copy_of_the_r7b_java_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/Bad.java", &example(R7B_JAVA_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        r7b_concise("src/Bad.java", &R7B_BAD_JAVA_PLACES)
    );
}

#[test]
fn a_copy_of_the_r7b_java_good_example_has_no_finding() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/Good.java", &example(R7B_JAVA_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

const R7B_TS_BAD: &str = "src/rules/no_call_without_timeout/examples/typescript/bad.ts";
const R7B_TS_GOOD: &str = "src/rules/no_call_without_timeout/examples/typescript/good.ts";
const R7B_TSX_BAD: &str = "src/rules/no_call_without_timeout/examples/tsx/bad.tsx";
const R7B_TSX_GOOD: &str = "src/rules/no_call_without_timeout/examples/tsx/good.tsx";

/// The same for a copy of R7b's `bad.ts`: the column of `axios` (3 at the start of a statement, 9
/// after `await `), or 3 for `await axios.get<string>(url)`, which the grammar reads as a call of
/// `await axios.get`.
const R7B_BAD_TS_PLACES: [(usize, usize); 24] = [
    (13, 3),
    (14, 9),
    (15, 9),
    (16, 3),
    (17, 9),
    (18, 9),
    (19, 9),
    (20, 9),
    (21, 9),
    (22, 9),
    (27, 3),
    (28, 9),
    (29, 9),
    (30, 9),
    (31, 9),
    (32, 9),
    (33, 9),
    (34, 9),
    (35, 9),
    (36, 9),
    (37, 9),
    (42, 9),
    (47, 9),
    (52, 9),
];

/// The same for a copy of R7b's `bad.tsx`: 5 in the effect, 11 after `await `.
const R7B_BAD_TSX_PLACES: [(usize, usize); 3] = [(12, 5), (16, 11), (18, 11)];

#[test]
fn a_copy_of_the_r7b_typescript_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/bad.ts", &example(R7B_TS_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        r7b_concise("src/bad.ts", &R7B_BAD_TS_PLACES)
    );
}

#[test]
fn a_copy_of_the_r7b_typescript_good_example_has_no_finding() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/good.ts", &example(R7B_TS_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_copy_of_the_r7b_tsx_bad_example_reports_every_marked_case_and_exits_1() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/Bad.tsx", &example(R7B_TSX_BAD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        r7b_concise("src/Bad.tsx", &R7B_BAD_TSX_PLACES)
    );
}

#[test]
fn a_copy_of_the_r7b_tsx_good_example_has_no_finding() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track("src/Good.tsx", &example(R7B_TSX_GOOD));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_leaves_a_same_named_get_alone_in_a_typescript_file_that_does_not_import_axios() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/client.ts",
        "const axios = { get: (url: string) => url };\n\nexport function load(url: string): string {\n  return axios.get(url);\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_leaves_a_get_alone_when_the_name_axios_is_imported_from_another_module() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/client.ts",
        "import axios from \"./http\";\n\nexport async function load(url: string): Promise<void> {\n  await axios.get(url);\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_flags_a_get_with_no_config_when_a_const_requires_axios() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/client.ts",
        "const axios = require(\"axios\");\n\nexport async function load(url: string): Promise<void> {\n  await axios.get(url);\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r7b_concise("src/client.ts", &[(4, 9)]));
}

#[test]
fn r7b_flags_a_get_with_no_config_when_an_import_requires_axios() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/client.ts",
        "import axios = require(\"axios\");\n\nexport async function load(url: string): Promise<void> {\n  await axios.get(url);\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), r7b_concise("src/client.ts", &[(4, 9)]));
}

#[test]
fn r7b_leaves_a_get_alone_when_the_name_axios_requires_another_module() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/client.ts",
        "const axios = require(\"./http\");\nimport other = require(\"axios\");\n\nexport async function load(url: string): Promise<void> {\n  await axios.get(url);\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn r7b_has_no_csharp_pattern_so_a_new_http_client_gives_no_finding() {
    let repo = Repo::with_rules(R7B_REQUIRED);
    repo.track(
        "src/Fetch.cs",
        "using System.Net.Http;\n\nclass Fetch\n{\n    readonly HttpClient client = new HttpClient();\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

// Packs (docs/design/packs.md, "Switching a pack on" and "The level of one rule").

/// A source file with one finding of each of three rules of `core`: R1 on line 2 (recommended
/// level `required`), R7a on line 5 (`flagged`) and R7b on line 10 (`required`).
const THREE_RULES: &str = "\
fn drop_it(r: Result<(), E>) {
    if let Err(_) = r {}
}
fn spin() {
    loop {
        poll();
    }
}
fn call() -> reqwest::Client {
    reqwest::Client::new()
}
";

/// A configuration with the `[packs]` line `core` at `level`, reviewed at edition 1, and
/// `rules` as the `[rules]` table.
fn core_at(level: &str, rules: &str) -> String {
    format!("[packs]\ncore = {{ level = \"{level}\", reviewed = 1 }}\n\n[rules]\n{rules}\n")
}

/// The level and code of each finding that `config` gives for `THREE_RULES`, in the order that
/// `check` prints them, with the exit code. Report-only findings are included.
fn levels_under(config: &str) -> (Vec<String>, Option<i32>) {
    let repo = Repo::with_config(config);
    repo.track("src/lib.rs", THREE_RULES);
    let output = repo.check(&["--include-report-only", "--format", "concise"]);
    let levels = stdout(&output)
        .lines()
        .map(|line| {
            let (_, words) = line.split_once(": ").unwrap();
            let mut words = words.split_whitespace();
            let level = words.next().unwrap();
            let code = words.next().unwrap().split('[').next().unwrap();
            format!("{level} {code}")
        })
        .collect();
    (levels, output.status.code())
}

#[test]
fn core_at_required_runs_each_rule_at_its_recommended_level() {
    let (levels, code) = levels_under(&core_at("required", ""));

    assert_eq!(levels, ["required R1", "flagged R7a", "required R7b"]);
    assert_eq!(code, Some(1));
}

#[test]
fn core_at_flagged_runs_each_rule_at_flagged_and_fails_no_build() {
    let (levels, code) = levels_under(&core_at("flagged", ""));

    assert_eq!(levels, ["flagged R1", "flagged R7a", "flagged R7b"]);
    assert_eq!(code, Some(0));
}

#[test]
fn core_at_report_only_runs_each_rule_at_report_only_and_fails_no_build() {
    let (levels, code) = levels_under(&core_at("report-only", ""));

    assert_eq!(
        levels,
        ["report-only R1", "report-only R7a", "report-only R7b"]
    );
    assert_eq!(code, Some(0));
}

#[test]
fn a_rules_line_raises_a_rule_above_the_level_of_its_pack() {
    let (levels, _) = levels_under(&core_at("required", "no-endless-loop = \"required\""));

    assert_eq!(levels, ["required R1", "required R7a", "required R7b"]);
}

#[test]
fn a_rules_line_raises_a_rule_from_a_pack_at_report_only() {
    let (levels, code) = levels_under(&core_at(
        "report-only",
        "no-call-without-timeout = \"required\"",
    ));

    assert_eq!(
        levels,
        ["report-only R1", "report-only R7a", "required R7b"]
    );
    assert_eq!(code, Some(1));
}

#[test]
fn a_rules_line_lowers_a_rule_below_the_level_of_its_pack() {
    let (levels, code) = levels_under(&core_at("required", "no-swallowed-error = \"flagged\""));

    assert_eq!(levels, ["flagged R1", "flagged R7a", "required R7b"]);
    assert_eq!(code, Some(1));
}

#[test]
fn a_rules_line_of_off_switches_one_rule_of_a_pack_off() {
    let (levels, _) = levels_under(&core_at("required", "no-endless-loop = \"off\""));

    assert_eq!(levels, ["required R1", "required R7b"]);
}

#[test]
fn a_rules_line_of_off_beats_a_pack_at_each_level() {
    for level in ["required", "flagged", "report-only"] {
        let (levels, _) = levels_under(&core_at(level, "no-call-without-timeout = \"off\""));

        assert_eq!(levels.len(), 2, "{level}: {levels:?}");
        assert!(
            !levels.iter().any(|found| found.ends_with("R7b")),
            "{level}"
        );
    }
}

#[test]
fn rules_lines_alone_run_the_rules_that_they_name_and_no_other() {
    let (levels, _) = levels_under("[rules]\nno-endless-loop = \"flagged\"\n");

    assert_eq!(levels, ["flagged R7a"]);
}

#[test]
fn a_pack_that_is_on_with_no_rules_table_runs_its_rules() {
    let (levels, _) = levels_under("[packs]\ncore = { level = \"flagged\", reviewed = 1 }\n");

    assert_eq!(levels, ["flagged R1", "flagged R7a", "flagged R7b"]);
}

#[test]
fn a_reviewed_edition_later_than_the_pack_is_accepted() {
    let (levels, code) = levels_under("[packs]\ncore = { level = \"required\", reviewed = 20 }\n");

    assert_eq!(levels, ["required R1", "flagged R7a", "required R7b"]);
    assert_eq!(code, Some(1));
}

const AHEAD_NOTE: &str =
    "proctor: packs.core.reviewed is 20, and this proctor's core is at edition 19\n";

#[test]
fn a_reviewed_ahead_of_this_proctor_prints_its_note_once_on_stderr_before_the_summary() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 20 }\n");
    repo.track("src/lib.rs", THREE_RULES);

    let output = repo.check(&["--format", "concise"]);

    let text = stderr(&output);
    assert!(text.starts_with(AHEAD_NOTE), "{text}");
    assert_eq!(text.matches("reviewed is 20").count(), 1, "{text}");
    assert!(!stdout(&output).contains("reviewed"), "{}", stdout(&output));
}

#[test]
fn a_reviewed_ahead_of_this_proctor_prints_no_note_with_the_agent_format() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 20 }\n");
    repo.track("src/lib.rs", THREE_RULES);

    let output = repo.check(&["--format", "agent"]);

    assert!(!stderr(&output).contains("reviewed"), "{}", stderr(&output));
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_reviewed_equal_to_the_edition_prints_no_note() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 19 }\n");
    repo.track("src/lib.rs", THREE_RULES);

    let output = repo.check(&["--format", "concise"]);

    assert!(!stderr(&output).contains("reviewed"), "{}", stderr(&output));
}

#[test]
fn a_pack_at_report_only_still_gives_a_required_finding_for_an_allow_comment_with_no_reason() {
    let repo = Repo::with_config(&core_at("report-only", ""));
    repo.track(
        "src/lib.rs",
        "fn drop_it(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error\n    if let Err(_) = r {}\n}\n",
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.starts_with("src/lib.rs:2:5: required A1[allow-needs-reason] "),
        "{text}"
    );
    // The finding of R1 is report-only, so it is not printed.
    assert_eq!(text.lines().count(), 1, "{text}");
}

#[test]
fn allow_comments_are_read_when_a_pack_makes_a_rule_run_and_not_when_no_rule_runs() {
    let source = "fn drop_it(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error\n    if let Err(_) = r {}\n}\n";
    let every_rule_off = "no-swallowed-error = \"off\"\nno-sleep-to-wait = \"off\"\nno-endless-loop = \"off\"\nno-flag-argument = \"off\"\nno-call-without-timeout = \"off\"\nno-catch-all = \"off\"\nno-wait-outside-loop = \"off\"\nno-unsafe-double-checked-locking = \"off\"\nno-interrupt-swallow = \"off\"\nno-lock-without-finally-unlock = \"off\"\nno-equals-without-hashcode = \"off\"\nno-async-void = \"off\"\nno-lock-on-public-object = \"off\"\nno-throw-ex = \"off\"\nno-throw-in-dispose-or-finalizer = \"off\"\nno-object-wrapper-types = \"off\"\nno-any-return-type = \"off\"\nno-object-literal-assertion = \"off\"\nno-unsafe-without-safety-comment = \"off\"\nno-hardcoded-secret = \"off\"\nno-return-null-collection = \"off\"\nno-float-literal-equality = \"off\"\nno-assertion-side-effects = \"off\"";

    // The pack is on, and every rule of it is off: no rule runs, so no comment is read.
    let none = Repo::with_config(&core_at("required", every_rule_off));
    none.track("src/lib.rs", source);
    let output = none.check(&[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");

    // One rule runs, so the comment is read.
    let one = Repo::with_config(&core_at(
        "required",
        &every_rule_off.replace(
            "no-sleep-to-wait = \"off\"",
            "no-sleep-to-wait = \"flagged\"",
        ),
    ));
    one.track("src/lib.rs", source);
    let output = one.check(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("allow-needs-reason"));
}

/// The error that `check` gives for a repository whose configuration is `config`: it must exit
/// 2, print nothing on stdout and name the configuration file.
fn error_of(config: &str) -> String {
    let repo = Repo::with_config(config);
    repo.track("src/lib.rs", SWALLOWS);
    let output = repo.check(&[]);
    assert_eq!(output.status.code(), Some(2), "{config}");
    assert_eq!(stdout(&output), "", "{config}");
    let message = stderr(&output);
    assert!(message.contains("config.toml"), "{message}");
    message
}

#[test]
fn an_unknown_pack_exits_2_and_names_it_and_the_known_packs() {
    let message = error_of("[packs]\nnope = { level = \"required\", reviewed = 1 }\n");

    assert!(message.contains("packs.nope: unknown pack"), "{message}");
    assert!(message.contains("the packs are core"), "{message}");
}

#[test]
fn a_pack_with_no_level_exits_2_and_names_the_key() {
    let message = error_of("[packs]\ncore = { reviewed = 1 }\n");

    assert!(message.contains("packs.core.level: missing"), "{message}");
}

#[test]
fn a_pack_with_no_reviewed_exits_2_and_names_the_key() {
    let message = error_of("[packs]\ncore = { level = \"required\" }\n");

    assert!(
        message.contains("packs.core.reviewed: missing"),
        "{message}"
    );
}

#[test]
fn a_pack_level_that_is_not_a_level_word_exits_2_and_names_the_key_and_the_levels() {
    for level in ["strict", "Required", ""] {
        let message = error_of(&format!(
            "[packs]\ncore = {{ level = \"{level}\", reviewed = 1 }}\n"
        ));

        assert!(
            message.contains("packs.core.level: unknown level"),
            "{message}"
        );
        assert!(
            message.contains("the levels are \"required\", \"flagged\" and \"report-only\""),
            "{message}"
        );
    }
}

#[test]
fn a_pack_level_of_off_exits_2_and_says_to_remove_the_line() {
    let message = error_of("[packs]\ncore = { level = \"off\", reviewed = 1 }\n");

    assert!(
        message.contains("packs.core.level: unknown level"),
        "{message}"
    );
    assert!(message.contains("remove the line"), "{message}");
}

#[test]
fn a_pack_level_that_is_not_text_exits_2_and_names_the_key() {
    let message = error_of("[packs]\ncore = { level = 1, reviewed = 1 }\n");

    assert!(
        message.contains("packs.core.level: unknown level"),
        "{message}"
    );
}

#[test]
fn a_reviewed_that_is_not_a_whole_number_of_1_or_more_exits_2_and_names_the_key() {
    for reviewed in ["0", "-1", "1.5", "\"1\"", "true", "4294967296"] {
        let message = error_of(&format!(
            "[packs]\ncore = {{ level = \"required\", reviewed = {reviewed} }}\n"
        ));

        assert!(
            message.contains("packs.core.reviewed: must be a whole number of 1 or more"),
            "{reviewed}: {message}"
        );
    }
}

#[test]
fn the_largest_reviewed_that_fits_is_accepted() {
    let repo =
        Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 4294967295 }\n");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn an_unknown_key_in_a_pack_line_exits_2_and_names_it() {
    let message = error_of("[packs]\ncore = { level = \"required\", reviewed = 1, review = 2 }\n");

    assert!(
        message.contains("packs.core.review: unknown key"),
        "{message}"
    );
}

#[test]
fn a_pack_line_that_is_not_a_table_exits_2_and_names_the_pack() {
    let message = error_of("[packs]\ncore = \"required\"\n");

    assert!(message.contains("packs.core: must be a table"), "{message}");
}

#[test]
fn a_packs_entry_that_is_not_a_table_exits_2() {
    let message = error_of("packs = 1\n");

    assert!(message.contains("`packs` must be a table"), "{message}");
}

#[test]
fn a_broken_pack_line_stops_the_check_even_when_rules_would_run() {
    let message = error_of(
        "[packs]\ncore = { level = \"required\" }\n\n[rules]\nno-swallowed-error = \"required\"\n",
    );

    assert!(
        message.contains("packs.core.reviewed: missing"),
        "{message}"
    );
}

#[test]
fn a_pack_and_rules_lines_that_say_the_same_print_the_same_in_every_format() {
    // The same repository with `[rules]` lines and with `[packs]` that gives the same levels:
    // each format prints the same findings, so the output depends on the levels and not on
    // how the configuration says them.
    let rules_only = Repo::with_rules(
        "no-swallowed-error = \"required\"\nno-endless-loop = \"flagged\"\nno-call-without-timeout = \"required\"",
    );
    let with_pack = Repo::with_config(&core_at("required", ""));
    for repo in [&rules_only, &with_pack] {
        repo.track("src/lib.rs", THREE_RULES);
    }

    for format in ["full", "concise", "agent", "jsonl"] {
        let one = rules_only.check(&["--format", format]);
        let other = with_pack.check(&["--format", format]);

        assert_eq!(stdout(&one), stdout(&other), "{format}");
        assert_eq!(one.status.code(), other.status.code(), "{format}");
    }
}
