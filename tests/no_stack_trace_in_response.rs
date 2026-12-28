//! Black-box tests of H1 `no-stack-trace-in-response` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/stack-trace-in-response.md, "How we'll know it works", tests 1 to
//! 6). Each test makes a throwaway git repository, runs the built binary in it, and reads stdout,
//! stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 1), and `tests/rule_speed.rs` holds the speed guard (test 7). These tests check what a
//! user sees: the example copies, the place of each finding, the level and the pack, the words, the
//! interplay with C1, `allow`, the fingerprint and the explanation.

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

const H1_REQUIRED: &str = "no-stack-trace-in-response = \"required\"";

const MESSAGE: &str = "this response sends an error's stack trace or full text to the caller";
const FIX: &str = "send a fixed message and an error code, and write the stack trace to the log";

const BAD_JAVA: &str = "src/rules/no_stack_trace_in_response/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_stack_trace_in_response/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_stack_trace_in_response/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_stack_trace_in_response/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_stack_trace_in_response/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_stack_trace_in_response/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_stack_trace_in_response/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_stack_trace_in_response/examples/tsx/good.tsx";
const BAD_RS: &str = "src/rules/no_stack_trace_in_response/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_stack_trace_in_response/examples/rust/good.rs";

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

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

fn h1_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} H1[no-stack-trace-in-response] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The lines of `source` that end with the marker of an example.
fn marked_lines(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_end().ends_with("// proctor: expect"))
        .map(|(index, _)| index + 1)
        .collect()
}

/// The `(line, column)` of each finding of H1 in a `check` of `source` at `path`.
fn places_of(path: &str, source: &str) -> Vec<(usize, usize)> {
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(path, source);

    let output = repo.check(&[]);

    stdout(&output)
        .lines()
        .map(|line| {
            let mut parts = line.splitn(4, ':');
            let _path = parts.next().unwrap();
            let line_number = parts.next().unwrap().parse().unwrap();
            let column = parts.next().unwrap().parse().unwrap();
            (line_number, column)
        })
        .collect()
}

/// The fingerprint of each finding of a `jsonl` run of `proctor check` on `source` at `path`.
fn fingerprints(path: &str, source: &str) -> Vec<String> {
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(path, source);

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            finding["fingerprint"].as_str().unwrap().to_owned()
        })
        .collect()
}

// The examples, through the binary (test 3).

/// A copy of the `bad` example at `path` gives a finding at the line of each marker, with the words
/// of the rule, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str) {
    let source = example(example_file);
    let lines = marked_lines(&source);
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(path, &source);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found: Vec<usize> = stdout(&output)
        .lines()
        .map(|line| line.split(':').nth(1).unwrap().parse().unwrap())
        .collect();
    assert_eq!(found, lines, "{}", stdout(&output));
    for line in stdout(&output).lines() {
        assert!(
            line.starts_with(&format!("{path}:"))
                && line.ends_with(&format!(
                    ": required H1[no-stack-trace-in-response] {MESSAGE}; fix: {FIX}"
                )),
            "{line}"
        );
    }
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/orders/web/OrderController.java",
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/Web/OrdersController.cs");
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/routes/orders.ts");
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/routes/orders.tsx");
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_RS, "src/web/errors.rs");
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    for (example_file, path) in [
        (
            GOOD_JAVA,
            "src/main/java/com/example/orders/web/OrderController.java",
        ),
        (GOOD_CS, "src/Orders/Web/OrdersController.cs"),
        (GOOD_TS, "src/routes/orders.ts"),
        (GOOD_TSX, "src/routes/orders.tsx"),
        (GOOD_RS, "src/web/errors.rs"),
    ] {
        let repo = Repo::with_rules(H1_REQUIRED);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
        assert_eq!(notes(&output), "", "{path}");
    }
}

// The place of a finding: it starts at the stack form (test 3).

const JAVA_PATH: &str = "src/main/java/com/example/orders/web/OrderController.java";

const JAVA_ONE_LEAK: &str = "class OrderController {\n    Object f() {\n        try {\n            return ok();\n        } catch (RuntimeException e) {\n            return ResponseEntity.status(500).body(e.getStackTrace());\n        }\n    }\n}\n";

const CS_ONE_LEAK: &str = "class Orders {\n    IActionResult Get() {\n        try {\n            return Ok();\n        } catch (InvalidOperationException e) {\n            return Problem(e.ToString());\n        }\n    }\n}\n";

const TS_ONE_LEAK: &str = "export function f(res: any) {\n  try {\n    run();\n  } catch (e) {\n    res.status(500).json({ stack: (e as Error).stack });\n  }\n}\n";

const RS_ONE_LEAK: &str = "fn f(r: Result<String, anyhow::Error>) -> Response {\n    match r {\n        Ok(v) => v.into_response(),\n        Err(e) => (StatusCode::BAD_REQUEST, format!(\"{e:?}\")).into_response(),\n    }\n}\n";

#[test]
fn a_finding_starts_at_the_stack_form_in_each_language() {
    // Java: the `e` of `e.getStackTrace()`. TypeScript: the `(` of the cast that holds the read.
    // C#: the `e` of `e.ToString()`. Rust: the opening quote of the string with the placeholder.
    assert_eq!(places_of(JAVA_PATH, JAVA_ONE_LEAK), [(6, 52)]);
    assert_eq!(places_of("src/Orders.cs", CS_ONE_LEAK), [(6, 28)]);
    assert_eq!(places_of("src/routes/orders.ts", TS_ONE_LEAK), [(5, 35)]);
    assert_eq!(places_of("src/routes/orders.tsx", TS_ONE_LEAK), [(5, 35)]);
    assert_eq!(places_of("src/web.rs", RS_ONE_LEAK), [(4, 53)]);
}

#[test]
fn two_stack_forms_in_one_response_are_two_findings() {
    let source = "class OrderController {\n    Object f() {\n        try {\n            return ok();\n        } catch (RuntimeException e) {\n            return ResponseEntity.status(500).body(Map.of(\"a\", e.getStackTrace(), \"b\", ExceptionUtils.getStackTrace(e)));\n        }\n    }\n}\n";

    let places = places_of(JAVA_PATH, source);

    assert_eq!(places, [(6, 64), (6, 88)]);
}

// The level, the pack and its edition (test 5 and the design's "Turning it on").

const ONE_LEAK_LINE: usize = 6;

#[test]
fn the_rule_is_off_until_the_repository_switches_the_http_pack_on() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 19 }\n");
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_http_pack_at_edition_1_asks_for_the_rule_at_once_with_no_trial_and_no_note() {
    let repo = Repo::with_config("[packs]\nhttp = { level = \"required\", reviewed = 1 }\n");
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        h1_line("required", JAVA_PATH, ONE_LEAK_LINE, 52)
    );
    assert_eq!(notes(&output), "");
}

#[test]
fn a_pack_ceiling_of_flagged_lowers_the_level_and_only_strict_exits_1() {
    let repo = Repo::with_config("[packs]\nhttp = { level = \"flagged\", reviewed = 1 }\n");
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(
        stdout(&plain),
        h1_line("flagged", JAVA_PATH, ONE_LEAK_LINE, 52)
    );
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
}

#[test]
fn a_pack_at_report_only_prints_the_finding_only_when_asked() {
    let repo = Repo::with_config("[packs]\nhttp = { level = \"report-only\", reviewed = 1 }\n");
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(loud.status.code(), Some(0), "{}", stderr(&loud));
    assert_eq!(
        stdout(&loud),
        h1_line("report-only", JAVA_PATH, ONE_LEAK_LINE, 52)
    );
}

#[test]
fn a_rules_line_gives_the_level_with_no_pack_switched_on() {
    let repo = Repo::with_rules("no-stack-trace-in-response = \"flagged\"");
    repo.track("src/Orders.cs", CS_ONE_LEAK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        h1_line("flagged", "src/Orders.cs", ONE_LEAK_LINE, 28)
    );
}

#[test]
fn a_finding_in_test_code_is_still_a_finding_because_the_rule_does_not_skip_test_paths() {
    let path = "src/test/java/com/example/orders/web/OrderControllerTest.java";
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(path, JAVA_ONE_LEAK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        h1_line("required", path, ONE_LEAK_LINE, 52)
    );
}

#[test]
fn proctor_packs_shows_the_http_pack_on_with_its_level_and_no_trial() {
    let repo = Repo::with_config("[packs]\nhttp = { level = \"required\", reviewed = 1 }\n");
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(
            "http (edition 1): code that serves HTTP responses: an API or pages\n  needs: nothing\n  here: on, level required, reviewed 1\n  found: nothing to set up\n"
        ),
        "{}",
        stdout(&output)
    );
}

// The words and the agent format.

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(JAVA_PATH, JAVA_ONE_LEAK);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this response sends an error's stack trace or full text to the caller, who can read the server's internals from it"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "send a fixed message, an error code and a correlation id, and write the stack trace to the log; if this response only runs in development, say so in your report"
        ),
        "{text}"
    );
    assert!(
        text.contains(&format!("{JAVA_PATH}:{ONE_LEAK_LINE}")),
        "{text}"
    );
}

// C1 and H1 on one `catch` (test 4).

const C1_MESSAGE: &str = "this catches every error, also the ones nobody expected";
const C1_FIX: &str = "catch the errors you expect, and rethrow the rest";

const CATCH_ALL_LEAK: &str = "class Orders {\n    IActionResult Get() {\n        try {\n            return Ok();\n        } catch (Exception e) {\n            return Problem(e.ToString());\n        }\n    }\n}\n";

const BOTH_RULES: &str = "no-catch-all = \"required\"\nno-stack-trace-in-response = \"required\"";

#[test]
fn a_catch_of_every_error_that_leaks_gives_one_c1_finding_and_one_h1_finding() {
    let repo = Repo::with_rules(BOTH_RULES);
    repo.track("src/Orders.cs", CATCH_ALL_LEAK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines.contains(
            &format!("src/Orders.cs:5:11: required C1[no-catch-all] {C1_MESSAGE}; fix: {C1_FIX}")
                .as_str()
        ),
        "{text}"
    );
    assert!(
        lines.contains(&h1_line("required", "src/Orders.cs", 6, 28).trim_end()),
        "{text}"
    );
}

#[test]
fn an_allow_that_names_h1_covers_h1_only() {
    let repo = Repo::with_rules(BOTH_RULES);
    repo.track(
        "src/Orders.cs",
        "class Orders {\n    IActionResult Get() {\n        try {\n            return Ok();\n        } catch (Exception e) {\n            // proctor: allow no-stack-trace-in-response: an internal tool, its callers are its developers\n            return Problem(e.ToString());\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("src/Orders.cs:5:11: required C1[no-catch-all] {C1_MESSAGE}; fix: {C1_FIX}\n")
    );
}

#[test]
fn an_allow_that_names_c1_covers_c1_only() {
    let repo = Repo::with_rules(BOTH_RULES);
    repo.track(
        "src/Orders.cs",
        "class Orders {\n    IActionResult Get() {\n        try {\n            return Ok();\n        // proctor: allow no-catch-all: the last line of defence of the endpoint\n        } catch (Exception e) {\n            return Problem(e.ToString());\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), h1_line("required", "src/Orders.cs", 7, 28));
}

#[test]
fn an_allow_on_the_line_before_the_stack_form_covers_the_finding() {
    let repo = Repo::with_rules(H1_REQUIRED);
    repo.track(
        JAVA_PATH,
        "class OrderController {\n    Object f() {\n        try {\n            return ok();\n        } catch (RuntimeException e) {\n            // proctor: allow no-stack-trace-in-response: this handler runs only in development\n            return ResponseEntity.status(500).body(e.getStackTrace());\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The fingerprint holds the text of the stack form.

#[test]
fn two_stack_forms_of_one_file_have_two_fingerprints_and_a_form_keeps_its_fingerprint_when_it_moves()
 {
    let head = "class OrderController {\n    Object f() {\n        try {\n            return ok();\n        } catch (RuntimeException e) {\n";
    let one = "            return ResponseEntity.status(500).body(e.getStackTrace());\n";
    let two =
        "            return ResponseEntity.status(500).body(ExceptionUtils.getStackTrace(e));\n";
    let tail = "        }\n    }\n}\n";
    let both = format!("{head}{one}{two}{tail}");
    let moved = format!("{head}\n\n{one}{tail}");
    let first_only = format!("{head}{one}{tail}");

    let prints = fingerprints(JAVA_PATH, &both);

    assert_eq!(prints.len(), 2, "{prints:?}");
    assert_ne!(prints[0], prints[1]);
    // The form moved two lines down, and the other form left: it is the same one.
    assert_eq!(
        fingerprints(JAVA_PATH, &moved),
        fingerprints(JAVA_PATH, &first_only)
    );
    assert_eq!(fingerprints(JAVA_PATH, &first_only)[0], prints[0]);
}

// The near misses that the design names, through the binary, in a few lines each (test 2).

/// The number of findings of H1 in `source` at `path`.
fn count_of(path: &str, source: &str) -> usize {
    places_of(path, source).len()
}

#[test]
fn the_message_the_text_and_the_log_are_not_findings_in_each_language() {
    let java = |body: &str| {
        format!(
            "class A {{\n    Object f() {{\n        try {{\n            return ok();\n        }} catch (RuntimeException e) {{\n            {body}\n        }}\n    }}\n}}\n"
        )
    };
    let cs = |body: &str| {
        format!(
            "class A {{\n    IActionResult F() {{\n        try {{\n            return Ok();\n        }} catch (InvalidOperationException e) {{\n            {body}\n        }}\n    }}\n}}\n"
        )
    };
    let ts = |body: &str| {
        format!(
            "export function f(res: any) {{\n  try {{\n    run();\n  }} catch (e) {{\n    {body}\n  }}\n}}\n"
        )
    };
    let rs = |body: &str| {
        format!(
            "fn f(r: Result<String, anyhow::Error>) -> Response {{\n    match r {{\n        Ok(v) => v.into_response(),\n        Err(e) => {body},\n    }}\n}}\n"
        )
    };

    for (path, source) in [
        (JAVA_PATH, java("return ResponseEntity.ok(e.getMessage());")),
        (JAVA_PATH, java("return ResponseEntity.ok(e.toString());")),
        (
            JAVA_PATH,
            java("log.error(ExceptionUtils.getStackTrace(e));"),
        ),
        (
            JAVA_PATH,
            java("System.out.println(ExceptionUtils.getStackTrace(e));"),
        ),
        (
            JAVA_PATH,
            java("return ResponseEntity.ok(Map.of(\"error\", e.getMessage()));"),
        ),
        (
            JAVA_PATH,
            java("throw new ResponseStatusException(HttpStatus.X, \"could not save\", e);"),
        ),
        (JAVA_PATH, java("response.getWriter().print(e);")),
        ("src/A.cs", cs("return Problem(e.Message);")),
        ("src/A.cs", cs("logger.LogError(e.ToString());")),
        ("src/A.cs", cs("return Ok(e);")),
        ("src/a.ts", ts("res.json({ error: (e as Error).message });")),
        ("src/a.ts", ts("res.send(String(e));")),
        ("src/a.ts", ts("res.send(`${e}`);")),
        ("src/a.ts", ts("res.json(e);")),
        ("src/a.ts", ts("logger.error((e as Error).stack);")),
        (
            "src/a.rs",
            rs("(StatusCode::BAD_REQUEST, format!(\"{e}\")).into_response()"),
        ),
        (
            "src/a.rs",
            rs("(StatusCode::BAD_REQUEST, e.to_string()).into_response()"),
        ),
        (
            "src/a.rs",
            rs("(StatusCode::BAD_REQUEST, format!(\"{e:#}\")).into_response()"),
        ),
    ] {
        assert_eq!(count_of(path, &source), 0, "{path}: {source}");
    }
}

#[test]
fn a_stack_form_of_a_name_that_the_catch_did_not_bind_or_outside_the_scope_is_not_a_finding() {
    let other_name =
        JAVA_ONE_LEAK.replace("body(e.getStackTrace())", "body(other.getStackTrace())");
    let after_the_catch = "class A {\n    Object f() {\n        Object trace = null;\n        try {\n            ok();\n        } catch (RuntimeException e) {\n            trace = e.getStackTrace();\n        }\n        return ResponseEntity.status(500).body(trace);\n    }\n}\n";
    let copied = "class A {\n    void f() {\n        try {\n            ok();\n        } catch (RuntimeException cause) {\n            wrapped.setStackTrace(cause.getStackTrace());\n        }\n    }\n}\n";

    assert_eq!(count_of(JAVA_PATH, &other_name), 0);
    assert_eq!(count_of(JAVA_PATH, after_the_catch), 0);
    assert_eq!(count_of(JAVA_PATH, copied), 0);
}

#[test]
fn the_words_in_a_comment_and_in_a_string_are_not_findings() {
    let java = "class A {\n    // return ResponseEntity.ok(e.getStackTrace());\n    String s = \"ResponseEntity.ok(e.getStackTrace())\";\n}\n";
    let rust = "// Json(format!(\"{e:?}\"))\nconst S: &str = \"Err(e) => Json(format!(\\\"{e:?}\\\"))\";\n";

    assert_eq!(count_of(JAVA_PATH, java), 0);
    assert_eq!(count_of("src/a.rs", rust), 0);
}

#[test]
fn a_rust_debug_placeholder_outside_a_response_or_outside_an_error_place_is_not_a_finding() {
    let ok_arm = "fn f(r: Result<u32, E>) -> Response {\n    match r {\n        Ok(n) => Json(format!(\"{n:?}\")).into_response(),\n        Err(_) => StatusCode::BAD_REQUEST.into_response(),\n    }\n}\n";
    let log_in_err_arm = "fn f(r: Result<u32, E>) -> Response {\n    match r {\n        Ok(n) => Json(n).into_response(),\n        Err(e) => {\n            log::error!(\"{e:?}\");\n            StatusCode::BAD_REQUEST.into_response()\n        }\n    }\n}\n";

    assert_eq!(count_of("src/a.rs", ok_arm), 0);
    assert_eq!(count_of("src/a.rs", log_in_err_arm), 0);
}

// The explanation and the pack (tests 5 and 6).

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
fn explain_prints_the_pack_edition_level_and_languages_of_the_rule() {
    let text = explain("no-stack-trace-in-response");

    assert!(
        text.starts_with(
            "pack: http (edition 1); recommended level: required; languages: Rust, Java, TypeScript, TSX, C#\n\n# no-stack-trace-in-response (H1)\n"
        ),
        "{text}"
    );
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_gives_the_false_alarms_and_the_misses_that_the_design_names() {
    let text = explain("no-stack-trace-in-response");

    for part in [
        "## What it catches",
        "## Why it matters",
        "## False alarms and what to do",
        "## What it misses, by design",
        "@ExceptionHandler",
        "NestJS",
        "IntoResponse",
        "C1 and H1 on one `catch`",
        "Patterns for API Design",
        "development",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn explain_http_prints_the_pack_with_its_one_rule() {
    assert_eq!(
        explain("http"),
        "\
http (edition 1): code that serves HTTP responses: an API or pages
  needs: nothing

rules:
  H1 no-stack-trace-in-response: recommended level required, edition 1; languages: Rust, Java, TypeScript, TSX, C#
"
    );
}
