//! Black-box tests of R7a `no-endless-loop` through `proctor check`
//! (docs/design/limits-flags-and-sleeps.md, "R7a `no-endless-loop`" and "How rules are
//! tested"). Each test makes a throwaway git repository, runs the built binary in it, and reads
//! stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples. These
//! tests check what a user sees.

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

const R7A_REQUIRED: &str = "no-endless-loop = \"required\"";

const MESSAGE: &str = "this loop has no stated limit";
const FIX: &str = "end the loop on a bound, such as a counter or a deadline";

const BAD_RS: &str = "src/rules/no_endless_loop/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_endless_loop/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_endless_loop/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_endless_loop/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_endless_loop/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_endless_loop/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_endless_loop/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_endless_loop/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_endless_loop/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_endless_loop/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out by hand from the marked lines of the example: the line of the marker, and the column where
// the loop starts (after the label, in Java, TypeScript and C#).
const BAD_RS_PLACES: [(usize, usize); 10] = [
    (5, 5),
    (11, 5),
    (17, 5),
    (25, 5),
    (33, 5),
    (34, 9),
    (42, 9),
    (50, 17),
    (57, 5),
    (64, 9),
];
const BAD_JAVA_PLACES: [(usize, usize); 11] = [
    (6, 9),
    (12, 9),
    (18, 9),
    (24, 9),
    (32, 9),
    (40, 9),
    (48, 9),
    (54, 16),
    (55, 13),
    (63, 13),
    (71, 9),
];
const BAD_TS_PLACES: [(usize, usize); 12] = [
    (5, 3),
    (11, 3),
    (17, 3),
    (23, 3),
    (31, 3),
    (39, 3),
    (47, 3),
    (53, 3),
    (59, 10),
    (60, 5),
    (67, 3),
    (74, 5),
];
const BAD_TSX_PLACES: [(usize, usize); 3] = [(6, 5), (14, 3), (21, 3)];
const BAD_CS_PLACES: [(usize, usize); 12] = [
    (8, 9),
    (16, 9),
    (24, 9),
    (32, 9),
    (43, 9),
    (54, 9),
    (65, 9),
    (73, 9),
    (78, 9),
    (88, 13),
    (98, 9),
    (100, 13),
];

/// The concise output of R7a at each of `places` (line, column) in `path`.
fn concise(path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!("{path}:{line}:{column}: required R7a[no-endless-loop] {MESSAGE}; fix: {FIX}\n")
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
    /// A repository whose `.proctor/config.toml` turns the given rules on.
    fn with_rules(rules: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        repo.dir
            .child(".proctor/config.toml")
            .write_str(&format!("[rules]\n{rules}\n"))
            .unwrap();
        repo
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

    fn check(&self) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .output()
            .unwrap()
    }

    /// Check one file with the rule `required`: the output of `proctor check`.
    fn check_file(file: &str, text: &str) -> Output {
        let repo = Self::with_rules(R7A_REQUIRED);
        repo.track(file, text);
        repo.check()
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

/// Run `proctor check` on a copy of the bad example `bad`, put at `path`.
fn check_copy_of(bad: &str, path: &str) -> Output {
    Repo::check_file(path, &example(bad))
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_loop_and_exits_1() {
    let output = check_copy_of(BAD_RS, "src/bad.rs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.rs", &BAD_RS_PLACES));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_loop_and_exits_1() {
    let output = check_copy_of(BAD_JAVA, "src/Bad.java");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.java", &BAD_JAVA_PLACES));
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_loop_and_exits_1() {
    let output = check_copy_of(BAD_TS, "src/bad.ts");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.ts", &BAD_TS_PLACES));
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_loop_and_exits_1() {
    let output = check_copy_of(BAD_TSX, "src/Bad.tsx");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.tsx", &BAD_TSX_PLACES));
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_loop_and_exits_1() {
    let output = check_copy_of(BAD_CS, "src/Bad.cs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.cs", &BAD_CS_PLACES));
}

#[test]
fn a_copy_of_each_good_example_has_no_finding() {
    let repo = Repo::with_rules(R7A_REQUIRED);
    repo.track("src/good.rs", &example(GOOD_RS));
    repo.track("src/Good.java", &example(GOOD_JAVA));
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/Good.tsx", &example(GOOD_TSX));
    repo.track("src/Good.cs", &example(GOOD_CS));

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_flagged_finding_prints_and_exits_0_which_is_the_recommended_level() {
    let repo = Repo::with_rules("no-endless-loop = \"flagged\"");
    repo.track(
        "src/lib.rs",
        "fn f() {\n    loop {\n        poll();\n    }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:2:5: flagged R7a[no-endless-loop] {MESSAGE}; fix: {FIX}\n")
    );
}

#[test]
fn a_break_inside_an_endless_loop_does_not_make_it_bounded() {
    let output = Repo::check_file(
        "src/lib.rs",
        "fn f(ready: &Ready) {\n    loop {\n        if ready.is_set() {\n            break;\n        }\n    }\n}\n",
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/lib.rs", &[(2, 5)]));
}

#[test]
fn a_reasoned_allow_comment_covers_a_loop_that_runs_until_shutdown() {
    let repo = Repo::with_rules(R7A_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn serve() {\n    // proctor: allow no-endless-loop: the server runs until it gets the shutdown signal\n    loop {\n        accept();\n    }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("1 allowed"), "{}", stderr(&output));
}

#[test]
fn a_reasoned_allow_comment_covers_a_typescript_loop_that_runs_until_shutdown() {
    let repo = Repo::with_rules(R7A_REQUIRED);
    repo.track(
        "src/serve.ts",
        "export function serve() {\n  // proctor: allow no-endless-loop: the server runs until it gets the shutdown signal\n  for (;;) {\n    accept();\n  }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("1 allowed"), "{}", stderr(&output));
}
