//! Black-box tests of C7 `no-async-void` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "CS1 `no-async-void`", and "How we'll know it
//! works", tests 2, 3, 4 and 6; CS1 was the working name of the rule). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr, the exit code
//! and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 8.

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

const C7_REQUIRED: &str = "no-async-void = \"required\"";

const MESSAGE: &str = "this `async void` method hides its errors from every caller";
const FIX: &str = "return `Task`, and await it";

const BAD_CSHARP: &str = "src/rules/no_async_void/examples/csharp/bad.cs";
const GOOD_CSHARP: &str = "src/rules/no_async_void/examples/csharp/good.cs";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was
// worked out by hand from the marked lines of the example: the line of the marker, and the
// column of the name of the method, which the finding starts at.
const BAD_CSHARP_PLACES: [(usize, usize); 17] = [
    (10, 23),
    (15, 16),
    (20, 30),
    (25, 23),
    (27, 23),
    (33, 23),
    (38, 34),
    (44, 9),
    (49, 25),
    (56, 23),
    (61, 23),
    (66, 23),
    (71, 23),
    (76, 23),
    (81, 23),
    (90, 20),
    (95, 27),
];

/// The concise line of C7 at `level`, at `line` and `column` in `path`.
fn c7_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C7[no-async-void] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C7 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c7_line(level, path, *line, *column))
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

/// One `async void` method that is not an event handler: one C7 finding, at line 5, column 23.
const ASYNC_VOID: &str = "using System.Threading.Tasks;\n\npublic class Orders\n{\n    public async void Save(string path)\n    {\n        await WriteAsync(path);\n    }\n}\n";

/// Check one C# file with the rule on, and give the output.
fn check_csharp(source: &str) -> Output {
    let repo = Repo::with_rules(C7_REQUIRED);
    repo.track("src/Orders.cs", source);
    repo.check(&[])
}

/// A class `Orders` that holds `member`, and the line of its first line is 5.
fn class_with(member: &str) -> String {
    format!("public class Orders\n{{\n{member}\n}}\n")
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
        c7_line("required", "src/Orders.cs", line, column),
        "{source}"
    );
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_method_and_exits_1() {
    let repo = Repo::with_rules(C7_REQUIRED);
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
    let repo = Repo::with_rules(C7_REQUIRED);
    repo.track("src/Good.cs", &example(GOOD_CSHARP));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C7_REQUIRED);
    repo.track("src/Orders.cs", ASYNC_VOID);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("nobody can await this `async void` method or see its errors"),
        "{text}"
    );
    assert!(
        text.contains(
            "return `Task` and await the call; if a framework needs this exact signature, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/Orders.cs:5"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_name_covers_the_finding() {
    // The finding starts at the name of the method, so the allow sits on the line above it.
    let repo = Repo::with_rules(C7_REQUIRED);
    repo.track(
        "src/Orders.cs",
        &ASYNC_VOID.replacen(
            "    public async void",
            "    // proctor: allow no-async-void: the framework fixes this signature\n    public async void",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn an_async_void_method_is_a_finding_at_the_name_of_the_method() {
    assert_one_finding(ASYNC_VOID, 5, 23);
}

#[test]
fn an_async_void_local_function_is_a_finding_at_its_name() {
    assert_one_finding(
        &class_with(
            "    public async Task Run()\n    {\n        async void Inner()\n        {\n            await Task.Delay(1);\n        }\n        Inner();\n    }",
        ),
        5,
        20,
    );
}

#[test]
fn a_method_that_returns_a_task_or_a_value_task_gives_no_finding() {
    for returns in ["Task", "Task<int>", "ValueTask", "ValueTask<int>"] {
        assert_clean(&class_with(&format!(
            "    public async {returns} Run()\n    {{\n        await Task.Delay(1);\n    }}"
        )));
    }
}

#[test]
fn a_void_method_that_is_not_async_gives_no_finding() {
    assert_clean(&class_with("    public void Run()\n    {\n    }"));
}

#[test]
fn a_method_with_async_in_its_name_but_no_async_modifier_gives_no_finding() {
    assert_clean(&class_with("    public void RunAsync()\n    {\n    }"));
}

#[test]
fn an_event_handler_gives_no_finding() {
    for parameters in [
        "object sender, EventArgs e",
        "object? sender, RoutedEventArgs e",
        "object sender, System.EventArgs e",
        "object sender, ClickEventArgs? e",
        "object sender, DataEventArgs<string> e",
        "object sender, RoutedPropertyChangedEventArgs<double> e",
        "object sender, System.Data.DataEventArgs<string> e",
        "object sender, DataEventArgs<string>? e",
        "object sender, global::EventArgs e",
        "object sender, global::ClickEventArgs e",
        "object sender, global::DataEventArgs<string> e",
        "object sender, global::ClickEventArgs? e",
    ] {
        assert_clean(&class_with(&format!(
            "    private async void OnClick({parameters})\n    {{\n        await Task.Delay(1);\n    }}"
        )));
    }
}

#[test]
fn an_event_handler_local_function_gives_no_finding() {
    assert_clean(&class_with(
        "    public async Task Run()\n    {\n        async void OnClick(object sender, EventArgs e)\n        {\n            await Task.Delay(1);\n        }\n    }",
    ));
}

#[test]
fn a_method_that_is_nearly_an_event_handler_is_a_finding() {
    for parameters in [
        "EventArgs e",
        "object sender, string text",
        "EventArgs e, object sender",
        "object sender, EventArgs e, int extra",
        "object sender, EventArgsFactory factory",
        "object sender, Wrapper<EventArgs> wrapper",
        "object sender, System.Wrapper<EventArgs> wrapper",
        "object sender, Wrapper<EventArgs>? wrapper",
        "object sender, global::Wrapper<EventArgs> wrapper",
        "object sender, global::EventArgsFactory factory",
        "",
    ] {
        assert_one_finding(
            &class_with(&format!(
                "    public async void Run({parameters})\n    {{\n        await Task.Delay(1);\n    }}"
            )),
            3,
            23,
        );
    }
}

#[test]
fn an_override_gives_no_finding_because_the_base_class_fixes_the_signature() {
    assert_clean(&class_with(
        "    protected override async void OnLoaded()\n    {\n        await Task.Delay(1);\n    }",
    ));
}

#[test]
fn a_virtual_method_is_a_finding_because_it_is_not_an_override() {
    assert_one_finding(
        &class_with(
            "    protected virtual async void OnLoaded()\n    {\n        await Task.Delay(1);\n    }",
        ),
        3,
        34,
    );
}

#[test]
fn an_async_lambda_that_becomes_an_action_gives_no_finding_because_it_has_no_written_return_type() {
    assert_clean(&class_with(
        "    public void Wire(Button button, List<int> list)\n    {\n        button.Click += async (s, e) => await Task.Delay(1);\n        list.ForEach(async x => await Task.Delay(x));\n        button.Click += async delegate { await Task.Delay(1); };\n    }",
    ));
}

#[test]
fn a_method_with_an_expression_body_is_a_finding() {
    assert_one_finding(
        &class_with("    public async void Run() => await Task.Delay(1);"),
        3,
        23,
    );
}

// A repository with no C# file (test 4), and the other languages. The rule holds in C# only: Java
// and Rust have no `async void`, and a TypeScript `async` function always returns a `Promise`.

#[test]
fn a_rules_line_in_a_repository_with_no_csharp_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C7_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {\n    void save() {}\n}\n");
    repo.track(
        "src/view.ts",
        "export async function save(): Promise<void> {}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 8.

/// The note when `reviewed` is 7: C7 and the later C8 `no-lock-on-public-object` (edition 9), C9
/// `no-throw-ex` (edition 10) and C10 `no-throw-in-dispose-or-finalizer` (edition 11) are on trial,
/// and `reviewed` moves to 11.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 7. On trial, running report-only: no-async-void, no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 7 and a `[rules]` line names C7: C8, C9 and C10 are on trial.
const TRIAL_NOTE_C8_TO_C10: &str = "proctor: core is at edition 19 and you reviewed edition 7. On trial, running report-only: no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_7_the_async_void_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(7, "");
    repo.track("src/Orders.cs", ASYNC_VOID);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c7_line("report-only", "src/Orders.cs", 5, 23)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_11_the_async_void_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note()
 {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/Orders.cs", ASYNC_VOID);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c7_line("required", "src/Orders.cs", 5, 23));
    assert_eq!(notes(&output), secret_trial_note(11));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(7, C7_REQUIRED);
    repo.track("src/Orders.cs", ASYNC_VOID);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c7_line("required", "src/Orders.cs", 5, 23));
    // C8 `no-lock-on-public-object` (edition 9), C9 `no-throw-ex` (edition 10) and C10
    // `no-throw-in-dispose-or-finalizer` (edition 11) are still on trial.
    assert_eq!(notes(&output), TRIAL_NOTE_C8_TO_C10);
}

#[test]
fn in_a_repository_with_only_rust_and_java_files_the_rule_is_not_on_trial_and_no_note_names_it() {
    let repo = Repo::with_core_reviewed(7, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(7).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 7; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_csharp_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(7, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(7));

    repo.dir
        .child("src/Orders.cs")
        .write_str(ASYNC_VOID)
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
        c7_line("report-only", "src/Orders.cs", 5, 23)
    );
    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 7; on trial: no-async-void, no-lock-on-public-object, no-throw-ex, no-throw-in-dispose-or-finalizer, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"),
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
    let text = explain("no-async-void");

    assert!(
        text.starts_with("pack: core (edition 8); recommended level: required; languages: C#\n\n"),
        "{text}"
    );
    assert!(text.contains("\n# no-async-void (C7)\n"), "{text}");
    for language in ["Java", "Rust", "TypeScript"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_8_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains("  C7 no-async-void: recommended level required, edition 8; languages: C#\n"),
        "{text}"
    );
}
