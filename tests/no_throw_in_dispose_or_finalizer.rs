//! Black-box tests of C10 `no-throw-in-dispose-or-finalizer` through `proctor check`, `proctor
//! packs` and `proctor explain` (docs/design/language-rules.md, "CS4
//! `no-throw-in-dispose-or-finalizer`", and "How we'll know it works", tests 2, 3, 4 and 6; CS4
//! was the working name of the rule). Each test makes a throwaway git repository, runs the built
//! binary in it, and reads stdout, stderr, the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 11.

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

const C10_REQUIRED: &str = "no-throw-in-dispose-or-finalizer = \"required\"";

const MESSAGE: &str = "this `throw` can leave a `Dispose` method or a finalizer, which hides the error that was already on its way";
const FIX: &str = "catch the failure inside the method, and record it";

const BAD_CSHARP: &str = "src/rules/no_throw_in_dispose_or_finalizer/examples/csharp/bad.cs";
const GOOD_CSHARP: &str = "src/rules/no_throw_in_dispose_or_finalizer/examples/csharp/good.cs";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the `throw` keyword, which the finding starts at.
const BAD_CSHARP_PLACES: [(usize, usize); 19] = [
    (17, 13),
    (37, 13),
    (49, 9),
    (57, 9),
    (62, 9),
    (74, 13),
    (85, 31),
    (92, 30),
    (97, 52),
    (112, 13),
    (129, 13),
    (150, 13),
    (163, 13),
    (186, 9),
    (208, 17),
    (226, 13),
    (239, 9),
    (251, 13),
    (260, 57),
];

/// The concise line of C10 at `level`, at `line` and `column` in `path`.
fn c10_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C10[no-throw-in-dispose-or-finalizer] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C10 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c10_line(level, path, *line, *column))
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

/// A `Dispose` method with one `throw`: one C10 finding, at line 9, column 9.
const THROW_IN_DISPOSE: &str = "using System;\n\npublic class Orders : IDisposable\n{\n    private Stream stream;\n\n    public void Dispose()\n    {\n        throw new InvalidOperationException(\"closed\");\n    }\n}\n";

/// The line and column of the `throw` in [`THROW_IN_DISPOSE`].
const THROW_IN_DISPOSE_PLACE: (usize, usize) = (9, 9);

/// A class `Orders` with the member `member`. The first line of `member` is line 3.
fn class_with_member(member: &str) -> String {
    format!("public class Orders\n{{\n{member}\n}}\n")
}

/// A class with a method `header` (such as `public void Dispose()`) that holds `body`. The first
/// line of `body` is line 5.
fn class_with_method(header: &str, body: &str) -> String {
    class_with_member(&format!("    {header}\n    {{\n{body}\n    }}"))
}

/// A class with `Dispose()` that holds `body`. The first line of `body` is line 5.
fn dispose_with(body: &str) -> String {
    class_with_method("public void Dispose()", body)
}

/// Check one C# file with the rule on, and give the output.
fn check_csharp(source: &str) -> Output {
    let repo = Repo::with_rules(C10_REQUIRED);
    repo.track("src/Orders.cs", source);
    repo.check(&[])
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
        c10_line("required", "src/Orders.cs", line, column),
        "{source}"
    );
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_throw_and_exits_1() {
    let repo = Repo::with_rules(C10_REQUIRED);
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
    let repo = Repo::with_rules(C10_REQUIRED);
    repo.track("src/Good.cs", &example(GOOD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C10_REQUIRED);
    repo.track("src/Orders.cs", THROW_IN_DISPOSE);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this `throw` can escape `Dispose` or a finalizer"),
        "{text}"
    );
    assert!(
        text.contains("handle the failure inside the method and record it, without throwing"),
        "{text}"
    );
    assert!(text.contains("src/Orders.cs:9"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_throw_covers_the_finding() {
    // The finding starts at `throw`, so the allow sits on the line above it.
    let repo = Repo::with_rules(C10_REQUIRED);
    repo.track(
        "src/Orders.cs",
        &THROW_IN_DISPOSE.replacen(
            "        throw new",
            "        // proctor: allow no-throw-in-dispose-or-finalizer: not a disposable type\n        throw new",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the "Flagged" column of the design.

#[test]
fn a_throw_in_dispose_is_a_finding_at_the_throw_keyword() {
    assert_one_finding(
        THROW_IN_DISPOSE,
        THROW_IN_DISPOSE_PLACE.0,
        THROW_IN_DISPOSE_PLACE.1,
    );
}

#[test]
fn a_throw_in_dispose_with_one_bool_parameter_is_a_finding() {
    assert_one_finding(
        &class_with_method(
            "protected virtual void Dispose(bool disposing)",
            "        throw new NotSupportedException();",
        ),
        5,
        9,
    );
}

#[test]
fn a_throw_in_dispose_async_is_a_finding_also_when_the_method_is_async() {
    assert_one_finding(
        &class_with_method(
            "public ValueTask DisposeAsync()",
            "        throw new NotSupportedException();",
        ),
        5,
        9,
    );
    assert_one_finding(
        &class_with_method(
            "public async ValueTask DisposeAsync()",
            "        await Flush();\n        throw new NotSupportedException();",
        ),
        6,
        9,
    );
}

#[test]
fn a_throw_in_an_explicit_interface_implementation_is_a_finding() {
    assert_one_finding(
        &class_with_method(
            "void IDisposable.Dispose()",
            "        throw new NotSupportedException();",
        ),
        5,
        9,
    );
    assert_one_finding(
        &class_with_method(
            "ValueTask IAsyncDisposable.DisposeAsync()",
            "        throw new NotSupportedException();",
        ),
        5,
        9,
    );
}

#[test]
fn a_throw_in_a_finalizer_is_a_finding() {
    assert_one_finding(
        &class_with_member(
            "    ~Orders()\n    {\n        throw new NotSupportedException();\n    }",
        ),
        5,
        9,
    );
}

#[test]
fn a_throw_expression_or_an_expression_body_in_dispose_is_a_finding_at_the_throw_keyword() {
    assert_one_finding(
        &dispose_with("        var local = stream ?? throw new ObjectDisposedException(\"s\");"),
        5,
        31,
    );
    assert_one_finding(
        &class_with_member("    public void Dispose() => throw new NotSupportedException();"),
        3,
        30,
    );
    assert_one_finding(
        &class_with_member("    ~Orders() => throw new NotSupportedException();"),
        3,
        18,
    );
}

#[test]
fn a_bare_rethrow_in_a_catch_of_dispose_is_a_finding_because_it_leaves_the_method() {
    assert_one_finding(
        &dispose_with(
            "        try\n        {\n            stream.Flush();\n        }\n        catch (IOException)\n        {\n            throw;\n        }",
        ),
        11,
        13,
    );
}

#[test]
fn a_throw_in_the_catch_the_finally_or_after_the_try_is_a_finding() {
    let try_catch = "        try\n        {\n            stream.Flush();\n        }\n        catch (IOException e)\n        {\n";
    assert_one_finding(
        &dispose_with(&format!(
            "{try_catch}            throw new InvalidOperationException(\"x\", e);\n        }}"
        )),
        11,
        13,
    );
    assert_one_finding(
        &dispose_with(
            "        try\n        {\n            stream.Flush();\n        }\n        finally\n        {\n            throw new InvalidOperationException(\"x\");\n        }",
        ),
        11,
        13,
    );
    assert_one_finding(
        &dispose_with(&format!(
            "{try_catch}            Record(e);\n        }}\n        throw new InvalidOperationException(\"x\");"
        )),
        13,
        9,
    );
}

#[test]
fn a_throw_in_a_try_that_has_only_a_finally_is_a_finding_because_nothing_catches_it() {
    assert_one_finding(
        &dispose_with(
            "        try\n        {\n            throw new IOException(\"x\");\n        }\n        finally\n        {\n            stream.Close();\n        }",
        ),
        7,
        13,
    );
}

#[test]
fn a_throw_in_the_catch_of_an_inner_try_is_a_finding_when_the_outer_try_has_no_catch_around_it() {
    // The inner `try` sits in the `catch` of the outer one, not in its block.
    assert_one_finding(
        &dispose_with(
            "        try\n        {\n            stream.Flush();\n        }\n        catch (IOException)\n        {\n            try\n            {\n                stream.Close();\n            }\n            catch (ObjectDisposedException)\n            {\n                throw;\n            }\n        }",
        ),
        17,
        17,
    );
}

// The shapes of the "Not flagged" column of the design.

#[test]
fn a_throw_in_the_try_block_of_a_try_with_a_catch_gives_no_finding() {
    assert_clean(&dispose_with(
        "        try\n        {\n            throw new IOException(\"x\");\n        }\n        catch (IOException e)\n        {\n            Record(e);\n        }",
    ));
    // The `try` also has a `finally`.
    assert_clean(&dispose_with(
        "        try\n        {\n            throw new IOException(\"x\");\n        }\n        catch (IOException e)\n        {\n            Record(e);\n        }\n        finally\n        {\n            stream.Close();\n        }",
    ));
    // A catch with no variable and a catch of another type: the `try` still has a `catch`.
    assert_clean(&dispose_with(
        "        try\n        {\n            throw new IOException(\"x\");\n        }\n        catch\n        {\n            Record(null);\n        }",
    ));
    assert_clean(&dispose_with(
        "        try\n        {\n            throw new IOException(\"x\");\n        }\n        catch (TimeoutException e)\n        {\n            Record(e);\n        }",
    ));
}

#[test]
fn a_throw_deep_in_the_try_block_of_a_try_with_a_catch_gives_no_finding() {
    assert_clean(&dispose_with(
        "        try\n        {\n            if (stream == null)\n            {\n                foreach (var item in items)\n                {\n                    throw new IOException(\"x\");\n                }\n            }\n        }\n        catch (IOException e)\n        {\n            Record(e);\n        }",
    ));
    // A `throw` in the block of an inner `try` that has only a `finally`, inside a `try` with a
    // `catch`, is caught by the outer `catch`.
    assert_clean(&dispose_with(
        "        try\n        {\n            try\n            {\n                throw new IOException(\"x\");\n            }\n            finally\n            {\n                stream.Close();\n            }\n        }\n        catch (IOException e)\n        {\n            Record(e);\n        }",
    ));
}

#[test]
fn a_throw_in_the_try_block_of_a_try_with_a_catch_gives_no_finding_in_every_member_the_rule_reads()
{
    let guarded = "        try\n        {\n            throw new IOException(\"x\");\n        }\n        catch (IOException)\n        {\n        }";
    for header in [
        "public void Dispose(bool disposing)",
        "public ValueTask DisposeAsync()",
        "void IDisposable.Dispose()",
        "~Orders()",
    ] {
        let source = if header.starts_with('~') {
            class_with_member(&format!("    {header}\n    {{\n{guarded}\n    }}"))
        } else {
            class_with_method(header, guarded)
        };
        assert_clean(&source);
    }
}

#[test]
fn a_throw_in_a_lambda_an_anonymous_method_or_a_local_function_in_dispose_gives_no_finding() {
    for body in [
        "        Action later = () => throw new NotSupportedException();",
        "        Action later = () =>\n        {\n            throw new NotSupportedException();\n        };",
        "        Action later = delegate\n        {\n            throw new NotSupportedException();\n        };",
        "        void Later()\n        {\n            throw new NotSupportedException();\n        }",
        "        int Later() => throw new NotSupportedException();",
    ] {
        assert_clean(&dispose_with(body));
    }
    assert_clean(&class_with_member(
        "    ~Orders()\n    {\n        Action later = () => throw new NotSupportedException();\n    }",
    ));
}

#[test]
fn a_throw_after_a_lambda_in_dispose_is_still_a_finding() {
    assert_one_finding(
        &dispose_with(
            "        Action later = () => throw new NotSupportedException();\n        throw new InvalidOperationException(\"x\");",
        ),
        6,
        9,
    );
}

#[test]
fn a_throw_in_another_member_gives_no_finding() {
    for member in [
        "    public Orders()\n    {\n        throw new NotSupportedException();\n    }",
        "    public void Run()\n    {\n        throw new NotSupportedException();\n    }",
        "    public void Close()\n    {\n        throw new NotSupportedException();\n    }",
        "    public int Length\n    {\n        get\n        {\n            throw new NotSupportedException();\n        }\n    }",
        "    public static Orders Open(string path)\n    {\n        throw new FileNotFoundException(path);\n    }",
        "    public void Dispose(int how)\n    {\n        throw new NotSupportedException();\n    }",
        "    public void Dispose(string reason)\n    {\n        throw new NotSupportedException();\n    }",
        "    public void Dispose(bool first, bool second)\n    {\n        throw new NotSupportedException();\n    }",
        "    public void Dispose(bool disposing, int how)\n    {\n        throw new NotSupportedException();\n    }",
        "    public Task DisposeAsync(CancellationToken token)\n    {\n        throw new NotSupportedException();\n    }",
        "    public void DisposeAll()\n    {\n        throw new NotSupportedException();\n    }",
        "    public void dispose()\n    {\n        throw new NotSupportedException();\n    }",
    ] {
        assert_clean(&class_with_member(member));
    }
}

#[test]
fn a_dispose_with_no_throw_gives_no_finding() {
    assert_clean(&dispose_with(
        "        if (stream == null)\n        {\n            return;\n        }\n        stream.Dispose();",
    ));
}

#[test]
fn a_call_that_throws_is_not_read() {
    assert_clean(&dispose_with(
        "        ThrowIfDisposed();\n        ArgumentNullException.ThrowIfNull(stream);",
    ));
}

#[test]
fn the_word_throw_in_a_comment_or_a_string_gives_no_finding() {
    assert_clean(&dispose_with(
        "        // throw new NotSupportedException();\n        var text = \"throw new NotSupportedException();\";",
    ));
}

#[test]
fn two_throws_in_one_dispose_are_two_findings() {
    let output = check_csharp(&dispose_with(
        "        if (stream == null)\n        {\n            throw new InvalidOperationException(\"a\");\n        }\n        throw new InvalidOperationException(\"b\");",
    ));

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/Orders.cs", &[(7, 13), (9, 9)])
    );
}

// The overlap with the other `core` rules. The test turns on `core` with no `[rules]` line,
// reviewed at edition 11, so C10 runs at its recommended level. `--include-report-only` also
// prints each rule that is still on trial, so the line that the test expects is every finding that
// any `core` rule gives.

#[test]
fn a_catch_that_logs_and_rethrows_in_dispose_gives_the_c10_finding_only() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track(
        "src/Orders.cs",
        &dispose_with(
            "        try\n        {\n            stream.Flush();\n        }\n        catch (IOException e)\n        {\n            Log(e);\n            throw;\n        }",
        ),
    );

    let output = repo.check(&["--include-report-only"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        c10_line("required", "src/Orders.cs", 12, 13)
    );
}

// A repository with no C# file (test 4), and the other languages. The rule holds in C# only:
// Java's try-with-resources and TypeScript's `using` keep a failure of the cleanup as a suppressed
// error, and a Rust `drop` cannot return an error.

#[test]
fn a_rules_line_in_a_repository_with_no_csharp_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C10_REQUIRED);
    repo.track(
        "src/lib.rs",
        "pub struct Guard;\n\nimpl Drop for Guard {\n    fn drop(&mut self) {\n        panic!(\"closed\");\n    }\n}\n",
    );
    repo.track(
        "src/Order.java",
        "class Order implements AutoCloseable {\n    public void close() throws Exception {\n        throw new Exception(\"closed\");\n    }\n}\n",
    );
    repo.track(
        "src/view.ts",
        "export class View {\n  [Symbol.dispose](): void {\n    throw new Error('closed');\n  }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 11.

/// The note when `reviewed` is 10: C10 is on trial alone, and `reviewed` moves to 11.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 10. On trial, running report-only: no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_10_the_throw_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(10, "");
    repo.track("src/Orders.cs", THROW_IN_DISPOSE);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c10_line("report-only", "src/Orders.cs", 9, 9)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_11_the_throw_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/Orders.cs", THROW_IN_DISPOSE);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c10_line("required", "src/Orders.cs", 9, 9));
    assert_eq!(notes(&output), secret_trial_note(11));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(10, C10_REQUIRED);
    repo.track("src/Orders.cs", THROW_IN_DISPOSE);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c10_line("required", "src/Orders.cs", 9, 9));
    assert_eq!(notes(&output), secret_trial_note(10));
}

#[test]
fn in_a_repository_with_only_rust_and_java_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(10, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(10).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 10; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_csharp_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(10, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(10));

    repo.dir
        .child("src/Orders.cs")
        .write_str(THROW_IN_DISPOSE)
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
        c10_line("report-only", "src/Orders.cs", 9, 9)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 10; on trial: no-throw-in-dispose-or-finalizer, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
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
    let text = explain("no-throw-in-dispose-or-finalizer");

    assert!(
        text.starts_with("pack: core (edition 11); recommended level: required; languages: C#\n\n"),
        "{text}"
    );
    assert!(
        text.contains("\n# no-throw-in-dispose-or-finalizer (C10)\n"),
        "{text}"
    );
    for language in ["Java", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_11_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C10 no-throw-in-dispose-or-finalizer: recommended level required, edition 11; languages: C#\n"
        ),
        "{text}"
    );
}
