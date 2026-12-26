//! Black-box tests of C9 `no-throw-ex` through `proctor check`, `proctor packs` and `proctor
//! explain` (docs/design/language-rules.md, "CS3 `no-throw-ex`", and "How we'll know it works",
//! tests 2, 3, 4, 6 and 7; CS3 was the working name of the rule). Each test makes a throwaway git
//! repository, runs the built binary in it, and reads stdout, stderr, the exit code and the
//! findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, the
//! overlap with R1 and C1, and the trial of a rule that joined `core` at edition 10.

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

const C9_REQUIRED: &str = "no-throw-ex = \"required\"";

const MESSAGE: &str =
    "this `throw` starts the stack trace again here, so the place the error began is lost";
const FIX: &str = "rethrow with `throw;`";

const BAD_CSHARP: &str = "src/rules/no_throw_ex/examples/csharp/bad.cs";
const GOOD_CSHARP: &str = "src/rules/no_throw_ex/examples/csharp/good.cs";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the `throw` keyword, which the finding starts at.
const BAD_CSHARP_PLACES: [(usize, usize); 14] = [
    (22, 13),
    (34, 13),
    (46, 13),
    (60, 17),
    (77, 21),
    (95, 17),
    (118, 17),
    (137, 17),
    (150, 13),
    (154, 13),
    (166, 13),
    (180, 17),
    (196, 17),
    (212, 17),
];

/// The concise line of C9 at `level`, at `line` and `column` in `path`.
fn c9_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C9[no-throw-ex] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C9 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c9_line(level, path, *line, *column))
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

/// One `throw e;` in a `catch`: one C9 finding, at line 10, column 13.
const THROW_E: &str = "using System;\n\npublic class Orders\n{\n    public void Add()\n    {\n        try\n        {\n            Save();\n        }\n        catch (IOException e)\n        {\n            Log(e);\n            throw e;\n        }\n    }\n}\n";

/// The line and column of the `throw` in [`THROW_E`].
const THROW_E_PLACE: (usize, usize) = (14, 13);

/// Check one C# file with the rule on, and give the output.
fn check_csharp(source: &str) -> Output {
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track("src/Orders.cs", source);
    repo.check(&[])
}

/// A class `Orders` that holds the method `Run` with `body`. The first line of `body` is line 5.
fn class_with_body(body: &str) -> String {
    format!("public class Orders\n{{\n    public void Run()\n    {{\n{body}\n    }}\n}}\n")
}

/// A `try` whose `catch` has `catch_head` and `catch_body`, in the method `Run`. The `try` starts
/// at line 5, so the first line of `catch_body` is line 11.
fn try_catch(catch_head: &str, catch_body: &str) -> String {
    class_with_body(&format!(
        "        try\n        {{\n            Save();\n        }}\n        {catch_head}\n        {{\n{catch_body}\n        }}"
    ))
}

/// Assert that `source` gives no finding.
fn assert_clean(source: &str) {
    let output = check_csharp(source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{source}");
}

/// Assert that `source` gives one finding, at `line` and `column`.
fn assert_one_finding(source: &str, line: usize, column: usize) {
    let output = check_csharp(source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        c9_line("required", "src/Orders.cs", line, column),
        "{source}"
    );
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_throw_and_exits_1() {
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track("src/Bad.cs", &example(BAD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Bad.cs", &BAD_CSHARP_PLACES)
    );
}

#[test]
fn a_copy_of_the_csharp_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track("src/Good.cs", &example(GOOD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track("src/Orders.cs", THROW_E);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("rethrowing the caught error by name drops its original stack trace"),
        "{text}"
    );
    assert!(
        text.contains(
            "rethrow with `throw;`, or wrap it in a new error that takes this one as its inner error"
        ),
        "{text}"
    );
    assert!(text.contains("src/Orders.cs:14"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_throw_covers_the_finding() {
    // The finding starts at `throw`, so the allow sits on the line above it.
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track(
        "src/Orders.cs",
        &THROW_E.replacen(
            "            throw e;",
            "            // proctor: allow no-throw-ex: the trace is logged above\n            throw e;",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn a_throw_of_the_variable_of_its_catch_is_a_finding_at_the_throw_keyword() {
    assert_one_finding(THROW_E, THROW_E_PLACE.0, THROW_E_PLACE.1);
}

#[test]
fn the_name_of_the_variable_does_not_matter_and_a_filter_or_a_bare_type_does_not_hide_it() {
    for head in [
        "catch (Exception ex)",
        "catch (System.IO.IOException error)",
        "catch (IOException e) when (Retry())",
        "catch (Exception exception) when (exception.Message.Length > 0)",
    ] {
        let variable = head
            .trim_start_matches("catch (")
            .split(')')
            .next()
            .unwrap()
            .rsplit(' ')
            .next()
            .unwrap();
        assert_one_finding(
            &try_catch(head, &format!("            throw {variable};")),
            11,
            13,
        );
    }
}

#[test]
fn a_throw_in_a_branch_a_switch_or_a_nested_try_of_the_catch_is_a_finding() {
    assert_one_finding(
        &try_catch(
            "catch (IOException e)",
            "            if (Strict)\n            {\n                throw e;\n            }",
        ),
        13,
        17,
    );
    assert_one_finding(
        &try_catch(
            "catch (IOException e)",
            "            switch (mode)\n            {\n                case 1:\n                    throw e;\n            }",
        ),
        14,
        21,
    );
    assert_one_finding(
        &try_catch(
            "catch (IOException e)",
            "            try\n            {\n                Flush();\n                throw e;\n            }\n            finally\n            {\n                Close();\n            }",
        ),
        14,
        17,
    );
}

#[test]
fn a_bare_throw_gives_no_finding() {
    assert_clean(&try_catch(
        "catch (IOException e)",
        "            Log(e);\n            throw;",
    ));
    assert_clean(&try_catch("catch (IOException)", "            throw;"));
    assert_clean(&try_catch("catch", "            throw;"));
}

#[test]
fn a_throw_of_a_new_exception_or_of_another_variable_gives_no_finding() {
    for body in [
        "            throw new StoreException(\"failed\", e);",
        "            throw other;",
        "            throw stored;",
        "            throw e.InnerException;",
        "            throw Wrap(e);",
        "            throw (e);",
        "            ExceptionDispatchInfo.Capture(e).Throw();",
    ] {
        assert_clean(&try_catch("catch (IOException e)", body));
    }
}

#[test]
fn a_throw_that_names_a_variable_that_no_catch_around_it_declares_gives_no_finding() {
    assert_clean(&class_with_body("        throw e;"));
    assert_clean(&try_catch("catch (IOException io)", "            throw e;"));
    // The name of the `try` block is not the name of the `catch`.
    assert_clean(&class_with_body(
        "        try\n        {\n            throw e;\n        }\n        catch (IOException)\n        {\n            throw;\n        }",
    ));
    // After the `catch`, its variable is out of scope.
    assert_clean(&class_with_body(
        "        Exception e = null;\n        try\n        {\n            Save();\n        }\n        catch (IOException io)\n        {\n            e = io;\n        }\n        throw e;",
    ));
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(&try_catch(
        "catch (IOException e)",
        "            // throw e;\n            var text = \"throw e;\";\n            throw;",
    ));
}

#[test]
fn a_throw_expression_of_the_variable_is_not_read() {
    assert_clean(&try_catch(
        "catch (IOException e)",
        "            var value = Cached() ?? throw e;",
    ));
}

#[test]
fn a_throw_in_a_lambda_an_anonymous_method_or_a_local_function_in_the_catch_gives_no_finding() {
    for body in [
        "            Action later = () => throw e;",
        "            Action later = () =>\n            {\n                throw e;\n            };",
        "            Action later = delegate\n            {\n                throw e;\n            };",
        "            void Later()\n            {\n                throw e;\n            }",
    ] {
        assert_clean(&try_catch("catch (IOException e)", body));
    }
}

#[test]
fn a_catch_inside_a_lambda_a_local_function_or_an_anonymous_method_is_judged_by_its_own_variable() {
    let inner_catch = "try\n{\n    Save();\n}\ncatch (IOException e)\n{\n    throw e;\n}";
    for wrapper in [
        "        Action run = () =>\n        {\n@\n        };",
        "        void Run()\n        {\n@\n        }",
        "        Action run = delegate\n        {\n@\n        };",
    ] {
        let indented = inner_catch
            .lines()
            .map(|line| format!("            {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        // The `throw` is on the seventh line of the inner block, which starts on line 7.
        assert_one_finding(&class_with_body(&wrapper.replace('@', &indented)), 13, 17);
    }
}

#[test]
fn an_inner_catch_that_throws_the_variable_of_the_outer_catch_is_a_finding_at_that_throw() {
    assert_one_finding(
        &try_catch(
            "catch (IOException outer)",
            "            try\n            {\n                Flush();\n            }\n            catch (TimeoutException inner)\n            {\n                throw outer;\n            }",
        ),
        17,
        17,
    );
}

#[test]
fn an_inner_catch_that_throws_a_third_name_gives_no_finding() {
    assert_clean(&try_catch(
        "catch (IOException outer)",
        "            try\n            {\n                Flush();\n            }\n            catch (TimeoutException inner)\n            {\n                throw other;\n            }",
    ));
}

#[test]
fn each_catch_of_one_try_is_judged_by_its_own_variable() {
    let source = class_with_body(
        "        try\n        {\n            Save();\n        }\n        catch (IOException first)\n        {\n            throw second;\n        }\n        catch (TimeoutException second)\n        {\n            throw first;\n        }",
    );

    assert_clean(&source);
}

// The overlap with R1 and C1 (test 7, and docs/design/language-rules.md, "Where these rules meet
// R1 and C1"). The test turns on `core` with no `[rules]` line, reviewed at edition 11, so C9 runs
// at its recommended level. `--include-report-only` also prints each rule that is still on trial,
// so the line that the test expects is every finding that any `core` rule gives.

#[test]
fn a_catch_that_logs_and_throws_its_variable_gives_the_c9_finding_only() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track(
        "src/Orders.cs",
        "using System;\n\npublic class Orders\n{\n    public void Add()\n    {\n        try\n        {\n            Save();\n        }\n        catch (Exception e)\n        {\n            Log(e);\n            throw e;\n        }\n    }\n}\n",
    );

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        c9_line("required", "src/Orders.cs", 14, 13)
    );
}

// A repository with no C# file (test 4), and the other languages. The rule holds in C# only:
// Java and TypeScript keep the original stack trace when a caught exception is thrown again by
// name, and Rust has no `throw`.

#[test]
fn a_rules_line_in_a_repository_with_no_csharp_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C9_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track(
        "src/Order.java",
        "class Order {\n    void save() throws Exception {\n        try {\n            run();\n        } catch (Exception e) {\n            throw e;\n        }\n    }\n}\n",
    );
    repo.track(
        "src/view.ts",
        "export function save(): void {\n  try {\n    run();\n  } catch (e) {\n    throw e;\n  }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 10.

/// The note when `reviewed` is 9: C9 and the later C10 `no-throw-in-dispose-or-finalizer` (edition
/// 11) are on trial, and `reviewed` moves to 11.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 9. On trial, running report-only: no-throw-ex, no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 9 and a `[rules]` line names C9: C10 is on trial alone.
const TRIAL_NOTE_C10_ONLY: &str = "proctor: core is at edition 19 and you reviewed edition 9. On trial, running report-only: no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_9_the_throw_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/Orders.cs", THROW_E);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c9_line("report-only", "src/Orders.cs", 14, 13)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_11_the_throw_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/Orders.cs", THROW_E);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c9_line("required", "src/Orders.cs", 14, 13)
    );
    assert_eq!(notes(&output), secret_trial_note(11));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(9, C9_REQUIRED);
    repo.track("src/Orders.cs", THROW_E);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c9_line("required", "src/Orders.cs", 14, 13)
    );
    // C10 `no-throw-in-dispose-or-finalizer` (edition 11) is still on trial, and the note names it
    // alone.
    assert_eq!(notes(&output), TRIAL_NOTE_C10_ONLY);
}

#[test]
fn in_a_repository_with_only_rust_and_java_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(9).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 9; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_csharp_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(9, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(9));

    repo.dir.child("src/Orders.cs").write_str(THROW_E).unwrap();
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
        c9_line("report-only", "src/Orders.cs", 14, 13)
    );
    assert!(
        stdout(&packs).contains("  here: on, level required, reviewed 9; on trial: no-throw-ex, no-throw-in-dispose-or-finalizer, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"),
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
    let text = explain("no-throw-ex");

    assert!(
        text.starts_with("pack: core (edition 10); recommended level: required; languages: C#\n\n"),
        "{text}"
    );
    assert!(text.contains("\n# no-throw-ex (C9)\n"), "{text}");
    for language in ["Java", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_10_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains("  C9 no-throw-ex: recommended level required, edition 10; languages: C#\n"),
        "{text}"
    );
}
