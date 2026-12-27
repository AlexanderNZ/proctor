//! Black-box tests of X1 `no-long-parameter-list` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/size-limits.md, "How we'll know it works"). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr and the exit
//! code.
//!
//! The example test (`tests/rule_examples.rs`) runs the count on the examples (tests 1 to 3), and
//! `tests/rule_speed.rs` holds the speed guard (test 10). These tests check what a user sees: the
//! examples through the binary, the place of a finding, the words with the count and the limit,
//! `allow`, the fingerprint, the pack and the explanation.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const SLUG: &str = "no-long-parameter-list";

/// X1 at `required`, so a finding exits 1.
const X1_REQUIRED: &str = "[rules]\nno-long-parameter-list = \"required\"\n";

/// A Rust function with eight parameters, one past the default of seven: one finding, at the
/// name, line 1, column 4.
const RUST_EIGHT: &str =
    "fn ship(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32) {}\n";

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
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

#[test]
fn a_rust_function_with_eight_parameters_is_a_finding_at_its_name_with_the_count_and_the_limit() {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track("src/lib.rs", RUST_EIGHT);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "src/lib.rs:1:4: required X1[{SLUG}] this function takes 8 parameters, past the limit of 7; fix: group the parameters that travel together into one type, or split the function\n"
        )
    );
}
