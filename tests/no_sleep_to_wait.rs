//! Black-box tests of F7 `no-sleep-to-wait` through `proctor check`
//! (docs/design/limits-flags-and-sleeps.md, "F7 `no-sleep-to-wait`" and "How rules are
//! tested"). Each test makes a throwaway git repository, runs the built binary in it, and reads
//! stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples. These
//! tests check what a user sees, and the cases that need their own imports, so they cannot share
//! the good file.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::process::{Command as Process, Output};
use std::time::{Duration, Instant};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const F7_REQUIRED: &str = "no-sleep-to-wait = \"required\"";

const MESSAGE: &str = "this call pauses for a fixed time";
const FIX: &str = "wait for the thing itself, such as a channel, a signal or a condition";

const BAD_RS: &str = "src/rules/no_sleep_to_wait/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_sleep_to_wait/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_sleep_to_wait/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_sleep_to_wait/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_sleep_to_wait/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_sleep_to_wait/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_sleep_to_wait/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_sleep_to_wait/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_sleep_to_wait/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_sleep_to_wait/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out by hand from the marked lines of the example: the line of the marker, and the column where
// the call starts (5 for a statement in a function, 9 inside a loop or a test method, and so on).
const BAD_RS_PLACES: [(usize, usize); 8] = [
    (12, 5),
    (16, 5),
    (20, 5),
    (24, 5),
    (28, 5),
    (33, 9),
    (38, 5),
    (50, 9),
];
const BAD_JAVA_PLACES: [(usize, usize); 6] = [(8, 9), (12, 9), (16, 9), (21, 13), (26, 9), (33, 9)];
const BAD_TS_PLACES: [(usize, usize); 12] = [
    (9, 9),
    (13, 9),
    (17, 9),
    (25, 9),
    (29, 9),
    (33, 9),
    (37, 9),
    (42, 11),
    (47, 9),
    (52, 3),
    (57, 9),
    (65, 11),
];
const BAD_TSX_PLACES: [(usize, usize); 2] = [(16, 11), (29, 9)];
const BAD_CS_PLACES: [(usize, usize); 7] = [
    (11, 9),
    (16, 15),
    (21, 15),
    (28, 13),
    (34, 9),
    (42, 21),
    (50, 15),
];

/// The concise output of F7 at each of `places` (line, column) in `path`.
fn concise(path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| {
            format!("{path}:{line}:{column}: required F7[no-sleep-to-wait] {MESSAGE}; fix: {FIX}\n")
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
        self.check_command().output().unwrap()
    }

    /// The `proctor check` command for this repository, not yet run.
    fn check_command(&self) -> Command {
        let mut command = Command::cargo_bin("proctor").unwrap();
        let _ = command
            .arg("check")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path());
        command
    }

    /// Check one file with the rule `required`: the output of `proctor check`.
    fn check_file(file: &str, text: &str) -> Output {
        let repo = Self::with_rules(F7_REQUIRED);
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
fn a_copy_of_the_rust_bad_example_reports_every_marked_call_and_exits_1() {
    let output = check_copy_of(BAD_RS, "src/bad.rs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.rs", &BAD_RS_PLACES));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_call_and_exits_1() {
    let output = check_copy_of(BAD_JAVA, "src/Bad.java");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.java", &BAD_JAVA_PLACES));
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_call_and_exits_1() {
    let output = check_copy_of(BAD_TS, "src/bad.ts");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/bad.ts", &BAD_TS_PLACES));
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_call_and_exits_1() {
    let output = check_copy_of(BAD_TSX, "src/Bad.tsx");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.tsx", &BAD_TSX_PLACES));
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_call_and_exits_1() {
    let output = check_copy_of(BAD_CS, "src/Bad.cs");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Bad.cs", &BAD_CS_PLACES));
}

#[test]
fn a_copy_of_each_good_example_has_no_finding() {
    let repo = Repo::with_rules(F7_REQUIRED);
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
    let repo = Repo::with_rules("no-sleep-to-wait = \"flagged\"");
    repo.track("src/lib.rs", "fn f() {\n    std::thread::sleep(d);\n}\n");

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        format!("src/lib.rs:2:5: flagged F7[no-sleep-to-wait] {MESSAGE}; fix: {FIX}\n")
    );
}

// The cases that need their own imports.

#[test]
fn settimeout_imported_as_sleep_from_node_timers_promises_is_flagged() {
    let output = Repo::check_file(
        "src/wait.ts",
        "import { setTimeout as sleep } from 'node:timers/promises';\nexport async function wait() {\n  await sleep(1000);\n}\n",
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/wait.ts", &[(3, 9)]));
}

#[test]
fn settimeout_imported_under_its_own_name_from_node_timers_promises_is_flagged() {
    let output = Repo::check_file(
        "src/wait.ts",
        "import { setTimeout } from \"node:timers/promises\";\nexport async function wait() {\n  await setTimeout(1000);\n}\n",
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/wait.ts", &[(3, 9)]));
}

#[test]
fn the_promise_and_cypress_shapes_are_flagged_in_a_tsx_file() {
    let output = Repo::check_file(
        "src/Wait.tsx",
        "export async function wait() {\n  await new Promise((r) => setTimeout(r, 1000));\n  cy.wait(500);\n  return <p>done</p>;\n}\n",
    );

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), concise("src/Wait.tsx", &[(2, 9), (3, 3)]));
}

#[test]
fn a_call_with_the_name_sleep_is_not_flagged_when_it_is_not_the_timers_promises_function() {
    // `sleep` comes from a helper, and `setTimeout` is the global one: neither is a wait that
    // this rule knows.
    let output = Repo::check_file(
        "src/wait.ts",
        "import { sleep } from './helpers';\nimport { setTimeout as later } from 'node:timers';\nexport async function wait(tick: () => void) {\n  await sleep(1000);\n  later(tick, 1000);\n  setTimeout(tick, 1000);\n}\n",
    );

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_global_settimeout_is_not_flagged_when_only_another_name_is_imported_from_timers_promises() {
    let output = Repo::check_file(
        "src/wait.ts",
        "import { setTimeout as sleep } from 'node:timers/promises';\nexport function wait(tick: () => void) {\n  setTimeout(tick, 1000);\n}\n",
    );

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_bare_rust_sleep_with_no_matching_import_is_not_flagged() {
    let output = Repo::check_file(
        "src/lib.rs",
        "use std::time::Duration;\n\nfn sleep(d: Duration) {}\n\nfn wait() {\n    sleep(Duration::from_secs(1));\n}\n",
    );

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_bare_rust_sleep_is_flagged_when_a_use_line_imports_sleep() {
    for import in [
        "use std::thread::sleep;",
        "use tokio::time::sleep;",
        "use async_std::task::sleep;",
        "use std::thread::{self, sleep};",
        "use tokio::time::{sleep, Duration};",
        "use tokio::time::{\n    Duration,\n    sleep,\n};",
        "pub use std::thread::sleep;",
        "use std::{thread::sleep, time::Duration};",
        "use std::{time::Duration, thread::sleep};",
        "use std::{thread::{self, sleep}, time::Duration};",
        "use tokio::{time::sleep, sync::mpsc};",
        "use tokio::{sync::{mpsc, oneshot}, time::{sleep, Duration}};",
        "use async_std::{task::sleep, io};",
        "use std::thread::*;",
        "use tokio::time::*;",
        "use tokio::{time::*, sync::mpsc};",
    ] {
        let source = format!("{import}\n\nfn wait() {{\n    sleep(Duration::from_secs(1));\n}}\n");
        let output = Repo::check_file("src/lib.rs", &source);

        // The import, a blank line, `fn wait() {`, then the call.
        let call_line = import.lines().count() + 3;
        assert_eq!(output.status.code(), Some(1), "{import}");
        assert_eq!(
            stdout(&output),
            concise("src/lib.rs", &[(call_line, 5)]),
            "{import}"
        );
    }
}

#[test]
fn a_bare_rust_sleep_is_not_flagged_when_the_use_line_imports_something_else() {
    for import in [
        "use std::thread::sleep_ms;",
        "use std::thread::{self, spawn};",
        "use tokio::time::{timeout, Duration};",
        "use std::thread::sleep as nap;",
        "use other::sleep;",
        "use other::time::{sleep, Duration};",
        "use std::{thread::spawn, other::sleep};",
        "use std::{thread::sleep as nap, time::Duration};",
        "use tokio::{sync::mpsc, other::time::sleep};",
        "use std::*;",
        "use tokio::sync::*;",
    ] {
        let source = format!("{import}\n\nfn wait() {{\n    sleep(Duration::from_secs(1));\n}}\n");
        let output = Repo::check_file("src/lib.rs", &source);

        assert_eq!(output.status.code(), Some(0), "{import}");
        assert_eq!(stdout(&output), "", "{import}");
    }
}

#[test]
fn a_reasoned_allow_comment_covers_a_deliberate_pause() {
    let repo = Repo::with_rules(F7_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn backoff() {\n    // proctor: allow no-sleep-to-wait: the API allows one request each second\n    std::thread::sleep(std::time::Duration::from_secs(1));\n}\n",
    );

    let output = repo.check();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
    assert!(stderr(&output).contains("1 allowed"), "{}", stderr(&output));
}

// The cost of the forms that depend on an import.

const R1_REQUIRED: &str = "no-swallowed-error = \"required\"";

/// Each this many functions of the large file, one makes a call of the renamed `setTimeout`.
const FUNCTIONS_PER_SLEEP: usize = 40;

/// A TSX file of at least 250 KB: the `node:timers/promises` import, then many functions that each
/// make three ordinary calls. One function in each `FUNCTIONS_PER_SLEEP` also calls the renamed
/// `setTimeout`. Few calls are findings, as in real code: the cost of a finding is not the subject.
fn large_tsx_with_the_timers_import() -> String {
    let mut text =
        String::from("import { setTimeout as sleep } from \"node:timers/promises\";\n\n");
    let mut index = 0;
    while text.len() < 260_000 {
        let sleep = if index % FUNCTIONS_PER_SLEEP == 0 {
            "  await sleep(10);\n"
        } else {
            ""
        };
        let _ = write!(
            text,
            "export async function step{index}(page: Page) {{\n  const value = compute({index});\n  render(value, page);\n  log(\"step {index}\");\n{sleep}  return <p>{{value}}</p>;\n}}\n\n"
        );
        index += 1;
    }
    text
}

/// A repository that holds `text` at `file`, with `rules` on.
fn repo_of(rules: &str, file: &str, text: &str) -> Repo {
    let repo = Repo::with_rules(rules);
    repo.track(file, text);
    repo
}

/// The wall time of `proctor check` in `repo`, or `None` when it runs longer than `limit` and is
/// stopped.
fn time_of_check(repo: &Repo, limit: Duration) -> Option<Duration> {
    let start = Instant::now();
    let output = repo.check_command().timeout(limit).output().ok()?;
    // A run that the limit stops has no exit code: a signal ended it.
    output.status.code().map(|_| start.elapsed())
}

/// F7 may take this many times as long as R1 on the same file.
const F7_TIME_LIMIT_IN_R1_TIMES: u32 = 4;

#[test]
fn a_large_tsx_file_with_the_timers_import_takes_at_most_a_small_multiple_of_the_time_of_r1_on_it()
{
    let text = large_tsx_with_the_timers_import();
    assert!(text.len() >= 250_000, "the file holds {} bytes", text.len());

    // A busy machine only makes a run longer, so the shortest run of R1 is the fair base, and the
    // first run of F7 within the limit is enough.
    let r1_repo = repo_of(R1_REQUIRED, "src/Large.tsx", &text);
    let r1 = (0..3)
        .filter_map(|_| time_of_check(&r1_repo, Duration::from_secs(60)))
        .min()
        .expect("R1 finishes within a minute");
    let limit = r1 * F7_TIME_LIMIT_IN_R1_TIMES;
    let f7_repo = repo_of(F7_REQUIRED, "src/Large.tsx", &text);

    let f7 = (0..2).find_map(|_| time_of_check(&f7_repo, limit));

    assert!(
        f7.is_some(),
        "F7 took more than {limit:?}, which is {F7_TIME_LIMIT_IN_R1_TIMES} times the {r1:?} of R1, on the same {} byte file",
        text.len()
    );
}

#[test]
fn a_large_tsx_file_with_the_timers_import_still_reports_each_renamed_call() {
    let text = large_tsx_with_the_timers_import();
    let calls = text.matches("await sleep(10);").count();
    assert!(calls > 1, "the file holds {calls} calls of `sleep`");

    let output = Repo::check_file("src/Large.tsx", &text);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output).lines().count(), calls);
}
