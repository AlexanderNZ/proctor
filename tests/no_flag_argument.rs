//! Black-box tests of F2 `no-flag-argument` through `proctor check`
//! (docs/design/limits-flags-and-sleeps.md, "F2 `no-flag-argument`" and "How rules are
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

const F2_REQUIRED: &str = "no-flag-argument = \"required\"";

const MESSAGE: &str = "this public function is two functions chosen by a boolean argument";
const FIX: &str = "split it into two functions whose names say what each does";

const BAD_RS: &str = "src/rules/no_flag_argument/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_flag_argument/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_flag_argument/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_flag_argument/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_flag_argument/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_flag_argument/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_flag_argument/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_flag_argument/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_flag_argument/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_flag_argument/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out by hand from the marked lines of the example: the line of the marker, and the column where
// the function starts. That is `pub` in Rust, the first modifier or annotation in Java and C#,
// `function` or the arrow after `export` in TypeScript, and the method itself in a class.
const BAD_RS_PLACES: [(usize, usize); 21] = [
    (5, 1),
    (13, 1),
    (21, 1),
    (29, 1),
    (37, 1),
    (45, 1),
    (54, 1),
    (63, 1),
    (75, 1),
    (81, 1),
    (85, 1),
    (87, 1),
    (95, 1),
    (99, 1),
    (107, 1),
    (116, 1),
    (126, 1),
    (135, 5),
    (143, 5),
    (153, 5),
    (161, 5),
];
const BAD_JAVA_PLACES: [(usize, usize); 17] = [
    (6, 5),
    (14, 5),
    (22, 5),
    (30, 5),
    (38, 5),
    (46, 5),
    (55, 5),
    (64, 5),
    (72, 5),
    (76, 5),
    (84, 5),
    (92, 5),
    (101, 5),
    (109, 5),
    (117, 5),
    (120, 5),
    (131, 9),
];
const BAD_TS_PLACES: [(usize, usize); 28] = [
    (6, 8),
    (14, 8),
    (22, 8),
    (30, 8),
    (38, 8),
    (46, 8),
    (55, 8),
    (64, 8),
    (72, 8),
    (80, 8),
    (88, 8),
    (96, 8),
    (104, 8),
    (109, 8),
    (119, 16),
    (127, 32),
    (135, 37),
    (143, 53),
    (151, 44),
    (159, 36),
    (167, 28),
    (176, 3),
    (184, 3),
    (192, 3),
    (200, 3),
    (208, 3),
    (218, 3),
    (228, 3),
];
const BAD_TSX_PLACES: [(usize, usize); 5] = [(4, 8), (12, 21), (21, 3), (30, 8), (38, 8)];
const BAD_CS_PLACES: [(usize, usize); 19] = [
    (7, 5),
    (19, 5),
    (31, 5),
    (43, 5),
    (55, 5),
    (67, 5),
    (80, 5),
    (93, 5),
    (105, 5),
    (110, 5),
    (122, 5),
    (134, 5),
    (146, 5),
    (159, 5),
    (171, 5),
    (174, 5),
    (192, 9),
    (208, 5),
    (223, 5),
];

/// The concise output of F2 at each of `places` (line, column) in `path`.
fn concise(path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!("{path}:{line}:{column}: required F2[no-flag-argument] {MESSAGE}; fix: {FIX}\n")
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
        let repo = Self::with_rules(F2_REQUIRED);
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
fn a_copy_of_the_rust_bad_example_reports_every_marked_function_and_exits_1() {
    let output = check_copy_of(BAD_RS, "src/bad.rs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.rs", &BAD_RS_PLACES));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_function_and_exits_1() {
    let output = check_copy_of(BAD_JAVA, "src/Bad.java");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.java", &BAD_JAVA_PLACES));
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_function_and_exits_1() {
    let output = check_copy_of(BAD_TS, "src/bad.ts");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.ts", &BAD_TS_PLACES));
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_function_and_exits_1() {
    let output = check_copy_of(BAD_TSX, "src/Bad.tsx");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.tsx", &BAD_TSX_PLACES));
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_function_and_exits_1() {
    let output = check_copy_of(BAD_CS, "src/Bad.cs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.cs", &BAD_CS_PLACES));
}

#[test]
fn a_copy_of_each_good_example_has_no_finding() {
    let repo = Repo::with_rules(F2_REQUIRED);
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
    let repo = Repo::with_rules("no-flag-argument = \"flagged\"");
    repo.track(
        "src/lib.rs",
        "pub fn f(flag: bool) {\n    if flag {\n        a();\n    } else {\n        b();\n    }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:1:1: flagged F2[no-flag-argument] {MESSAGE}; fix: {FIX}\n")
    );
}

const MUST_USE_FUNCTION: &str =
    "#[must_use]\npub fn pick(fast: bool) -> u8 {\n    if fast { 1 } else { 2 }\n}\n";

#[test]
fn a_finding_in_rust_starts_at_pub_fn_after_an_attribute() {
    let output = Repo::check_file("src/lib.rs", MUST_USE_FUNCTION);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/lib.rs", &[(2, 1)]));
}

#[test]
fn an_allow_comment_on_the_line_before_pub_fn_after_an_attribute_suppresses_the_finding() {
    let repo = Repo::with_rules(F2_REQUIRED);
    repo.track(
        "src/lib.rs",
        "#[must_use]\n// proctor: allow no-flag-argument: callers pass whether the output is a terminal, never a literal\npub fn pick(fast: bool) -> u8 {\n    if fast { 1 } else { 2 }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("1 allowed"), "{}", stderr(&output));
}

#[test]
fn an_allow_comment_before_the_attribute_does_not_suppress_the_finding() {
    let repo = Repo::with_rules(F2_REQUIRED);
    repo.track(
        "src/lib.rs",
        "// proctor: allow no-flag-argument: callers pass whether the output is a terminal, never a literal\n#[must_use]\npub fn pick(fast: bool) -> u8 {\n    if fast { 1 } else { 2 }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(1));
    assert!(
        stdout(&output).contains(&concise("src/lib.rs", &[(3, 1)])),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_reasoned_allow_comment_covers_a_typescript_function_that_callers_feed_a_computed_value() {
    let repo = Repo::with_rules(F2_REQUIRED);
    repo.track(
        "src/format.ts",
        "// proctor: allow no-flag-argument: callers pass whether the output is a terminal, never a literal\nexport function pick(fast: boolean) {\n  if (fast) {\n    return 1;\n  } else {\n    return 2;\n  }\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("1 allowed"), "{}", stderr(&output));
}

#[test]
fn a_rust_trait_impl_method_is_flagged_only_in_an_inherent_impl() {
    let source = "impl Store {\n    pub fn pick(&self, fast: bool) -> u8 {\n        if fast { 1 } else { 2 }\n    }\n}\nimpl Pick for Store {\n    pub fn pick(&self, fast: bool) -> u8 {\n        if fast { 1 } else { 2 }\n    }\n}\n";

    let output = Repo::check_file("src/lib.rs", source);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/lib.rs", &[(2, 5)]));
}
