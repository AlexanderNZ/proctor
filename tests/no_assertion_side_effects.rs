//! Black-box tests of C18 `no-assertion-side-effects` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/values-and-secrets.md, "V3 `no-assertion-side-effects`", and
//! "How we'll know it works", tests 1 to 3, 5 and 7; V3 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 1), and `tests/rule_speed.rs` holds the speed guard (test 6). These tests check what a
//! user sees: the places of the findings, the shapes of the "Flagged inside it" and "Not flagged"
//! columns, the trial of a rule that joined `core` at edition 19, and the explanation.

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

const C18_REQUIRED: &str = "no-assertion-side-effects = \"required\"";

const MESSAGE: &str = "this assertion changes state, and some builds remove assertions";
const FIX: &str = "do the work on its own line, and assert on the result";

const BAD_JAVA: &str = "src/rules/no_assertion_side_effects/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_assertion_side_effects/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_assertion_side_effects/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_assertion_side_effects/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column of the start of the assertion, which is the word `assert` in Java and the first
// word of the call (`Debug`, `System` or `global`) in C#.
const BAD_JAVA_PLACES: [(usize, usize); 29] = [
    (10, 9),
    (14, 9),
    (18, 9),
    (22, 9),
    (26, 9),
    (30, 9),
    (34, 9),
    (38, 9),
    (42, 9),
    (46, 9),
    (50, 9),
    (54, 9),
    (58, 9),
    (62, 9),
    (66, 9),
    (70, 9),
    (74, 9),
    (78, 9),
    (82, 9),
    (86, 9),
    (90, 9),
    (94, 9),
    (98, 9),
    (103, 9),
    (107, 9),
    (117, 13),
    (125, 17),
    (134, 9),
    (138, 9),
];

const BAD_CS_PLACES: [(usize, usize); 32] = [
    (12, 9),
    (17, 9),
    (22, 9),
    (27, 9),
    (32, 9),
    (37, 9),
    (42, 9),
    (47, 9),
    (52, 9),
    (57, 9),
    (62, 9),
    (67, 9),
    (72, 9),
    (77, 9),
    (82, 9),
    (87, 9),
    (92, 9),
    (97, 9),
    (102, 9),
    (107, 9),
    (112, 9),
    (117, 9),
    (122, 9),
    (127, 9),
    (132, 9),
    (137, 9),
    (145, 9),
    (150, 9),
    (157, 13),
    (166, 13),
    (176, 13),
    (183, 9),
];

/// The concise line of C18 at `level`, at `line` and `column` in `path`.
fn c18_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C18[no-assertion-side-effects] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C18 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c18_line(level, path, *line, *column))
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

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C18_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path}\n{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{path}\n{source}");
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings(path: &str, source: &str, places: &[(usize, usize)]) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{path}\n{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        concise_at("required", path, places),
        "{path}\n{source}"
    );
}

/// The Java file of one method, `body`, in a class.
fn java(body: &str) -> String {
    format!("class Queue {{\n    void run() {{\n{body}\n    }}\n}}\n")
}

/// The C# file of one method, `body`, in a class.
fn csharp(body: &str) -> String {
    format!("class Queue\n{{\n    void Run()\n    {{\n{body}\n    }}\n}}\n")
}

// The examples, through the binary (test 3).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(C18_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_assert_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/Bad.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_assertion_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/Bad.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C18_REQUIRED);
    repo.track("src/main/java/com/example/Good.java", &example(GOOD_JAVA));
    repo.track("src/Orders/Good.cs", &example(GOOD_CS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C18_REQUIRED);
    repo.track("src/Queue.java", &java("        assert size++ > 0;"));

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this assertion changes state, so the code does something else when assertions are off, as they are in production"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "do the assignment or the increment in its own statement, keep the result in a variable, and assert on the variable"
        ),
        "{text}"
    );
    assert!(text.contains("src/Queue.java:3"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_assertion_covers_the_finding() {
    assert_clean(
        "src/Queue.java",
        &java(
            "        // proctor: allow no-assertion-side-effects: only this assertion reads n\n        assert (n = parts.length) > 0 : n;",
        ),
    );
    assert_clean(
        "src/Queue.cs",
        &csharp(
            "        // proctor: allow no-assertion-side-effects: only this assertion reads n\n        Debug.Assert((n = parts.Length) > 0);",
        ),
    );
}

#[test]
fn one_assertion_with_two_side_effects_gives_one_finding_and_two_assertions_have_two_fingerprints()
{
    let repo = Repo::with_rules(C18_REQUIRED);
    repo.track(
        "src/Queue.java",
        &java("        assert (size = 1) > size++;\n        assert (size = 2) > size--;"),
    );
    repo.track(
        "src/Queue.cs",
        &csharp("        Debug.Assert((size = 1) > size++);"),
    );

    let output = repo.check(&["--format", "jsonl"]);

    let findings: Vec<serde_json::Value> = stdout(&output)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    // Two assertions in the Java file and one in the C# file, each with two side effects: one
    // finding for each assertion.
    assert_eq!(findings.len(), 3, "{findings:?}");
    let prints: Vec<&str> = findings
        .iter()
        .map(|finding| finding["fingerprint"].as_str().unwrap())
        .collect();
    assert!(prints.iter().all(|print| print.len() == 64));
    assert_ne!(prints[0], prints[1]);
    assert_ne!(prints[0], prints[2]);
    assert_ne!(prints[1], prints[2]);
}

// The Java shapes, one by one (the first table of "V3").

#[test]
fn java_flags_each_assignment_operator_and_each_increment_and_decrement() {
    for condition in [
        "(n = 1) > 0",
        "(n += 1) > 0",
        "(n -= 1) > 0",
        "(n *= 1) > 0",
        "(n /= 1) > 0",
        "(n %= 1) > 0",
        "(n <<= 1) > 0",
        "(n >>= 1) > 0",
        "(n >>>= 1) > 0",
        "(n &= 1) > 0",
        "(n |= 1) > 0",
        "(n ^= 1) > 0",
        "n++ > 0",
        "++n > 0",
        "n-- > 0",
        "--n > 0",
        "(this.n = 1) > 0",
        "(slots[0] = 1) > 0",
    ] {
        assert_findings(
            "src/Queue.java",
            &java(&format!("        assert {condition};")),
            &[(3, 9)],
        );
    }
}

#[test]
fn java_flags_a_side_effect_in_the_message_of_the_assertion() {
    assert_findings(
        "src/Queue.java",
        &java("        assert ready : n++;"),
        &[(3, 9)],
    );
    assert_findings(
        "src/Queue.java",
        &java("        assert ready : \"count \" + (n = 1);"),
        &[(3, 9)],
    );
}

#[test]
fn java_does_not_flag_a_lambda_or_an_anonymous_class_in_the_assertion_and_flags_work_beside_them() {
    assert_clean(
        "src/Queue.java",
        &java(
            "        assert run(() -> n++) > 0;\n        assert run(() -> { n = 1; return n; }) > 0;",
        ),
    );
    assert_clean(
        "src/Queue.java",
        &java("        assert new Task() { int get() { n++; return 1; } }.get() > 0;"),
    );
    assert_findings(
        "src/Queue.java",
        &java("        assert run(() -> n++) > 0 && n++ > 0;"),
        &[(3, 9)],
    );
    assert_findings(
        "src/Queue.java",
        &java("        assert new Task() { int get() { n++; return 1; } }.get() > n++;"),
        &[(3, 9)],
    );
}

#[test]
fn java_does_not_flag_a_method_call_that_may_change_state_a_comparison_or_a_library_assertion() {
    assert_clean(
        "src/Queue.java",
        &java(
            "        assert seen.add(id);\n        assert it.next() != null;\n        assertEquals(n++, 1);\n        assert n == 1 : \"n\";\n        assert n - -1 > 0;",
        ),
    );
}

#[test]
fn the_words_of_the_rule_in_a_comment_or_a_string_give_no_finding() {
    assert_clean(
        "src/Queue.java",
        &java("        // assert n++ > 0;\n        String text = \"assert (n = 1) > 0\";"),
    );
    assert_clean(
        "src/Queue.cs",
        &csharp("        // Debug.Assert(n++ > 0);\n        var text = \"Debug.Assert(n++ > 0)\";"),
    );
}

#[test]
fn a_java_assert_that_starts_on_one_line_and_ends_on_the_next_is_a_finding_at_the_word_assert() {
    assert_findings(
        "src/Queue.java",
        &java("        assert\n            n++ > 0;"),
        &[(3, 9)],
    );
}

// The C# shapes, one by one (the second table of "V3").

#[test]
fn csharp_flags_each_assignment_operator_and_each_increment_and_decrement() {
    for condition in [
        "(n = 1) > 0",
        "(n += 1) > 0",
        "(n -= 1) > 0",
        "(n *= 1) > 0",
        "(n /= 1) > 0",
        "(n %= 1) > 0",
        "(n <<= 1) > 0",
        "(n >>= 1) > 0",
        "(n &= 1) > 0",
        "(n |= 1) > 0",
        "(n ^= 1) > 0",
        "(s ??= \"x\").Length > 0",
        "n++ > 0",
        "++n > 0",
        "n-- > 0",
        "--n > 0",
        "(this.n = 1) > 0",
        "(slots[0] = 1) > 0",
    ] {
        assert_findings(
            "src/Queue.cs",
            &csharp(&format!("        Debug.Assert({condition});")),
            &[(5, 9)],
        );
    }
}

#[test]
fn csharp_reads_each_spelling_of_debug_assert_and_each_argument_of_it() {
    for call in [
        "Debug.Assert(n++ > 0)",
        "System.Diagnostics.Debug.Assert(n++ > 0)",
        "global::System.Diagnostics.Debug.Assert(n++ > 0)",
        "Debug . Assert(n++ > 0)",
        "Debug.Assert(ready, n++)",
        "Debug.Assert(ready, \"m\", $\"{n++}\")",
        "Debug.Assert(message: \"m\", condition: n++ > 0)",
    ] {
        assert_findings(
            "src/Queue.cs",
            &csharp(&format!("        {call};")),
            &[(5, 9)],
        );
    }
}

#[test]
fn csharp_does_not_flag_trace_assert_another_class_or_a_bare_assert() {
    assert_clean(
        "src/Queue.cs",
        &csharp(
            "        Trace.Assert(n++ > 0);\n        System.Diagnostics.Trace.Assert(n++ > 0);\n        Contracts.Debug.Assert(n++ > 0);\n        Checks.Assert(n++ > 0);\n        Assert(n++ > 0);\n        Debug.WriteLine(n++);\n        Debug.Fail($\"{n++}\");",
        ),
    );
}

#[test]
fn csharp_does_not_flag_a_pattern_variable_an_out_variable_a_call_or_the_null_forgiving_operator() {
    assert_clean(
        "src/Queue.cs",
        &csharp(
            "        Debug.Assert(value is Order o && o.Paid);\n        Debug.Assert(queue.TryDequeue(out var job));\n        Debug.Assert(seen.Add(id));\n        Debug.Assert(order!.Paid);\n        Debug.Assert(n - -1 > 0 && !ready && ~n != 0);\n        Debug.Assert(condition: n > 0, message: \"n\");",
        ),
    );
}

#[test]
fn csharp_does_not_flag_a_lambda_or_an_anonymous_method_in_the_assertion_and_flags_work_beside_them()
 {
    assert_clean(
        "src/Queue.cs",
        &csharp(
            "        Debug.Assert(Run(() => n++) > 0);\n        Debug.Assert(Run(() => { n = 1; return n; }) > 0);\n        Debug.Assert(Run(delegate { n++; return 1; }) > 0);",
        ),
    );
    assert_findings(
        "src/Queue.cs",
        &csharp("        Debug.Assert(Run(() => n++) > 0 && n++ > 0);"),
        &[(5, 9)],
    );
    assert_findings(
        "src/Queue.cs",
        &csharp("        Debug.Assert(Run(delegate { n++; return 1; }) > n++);"),
        &[(5, 9)],
    );
}

#[test]
fn a_csharp_assertion_that_starts_on_one_line_and_ends_on_the_next_is_a_finding_at_its_first_word()
{
    assert_findings(
        "src/Queue.cs",
        &csharp("        Debug.Assert(\n            n++ > 0);"),
        &[(5, 9)],
    );
}

// TypeScript and Rust have no pattern (the table of "V3", and language-rules.md).

#[test]
fn a_typescript_a_tsx_a_javascript_and_a_rust_file_are_not_read() {
    let typescript =
        "export function run(n: number) {\n  console.assert(n++ > 0);\n  assert((n = 1) > 0);\n}\n";
    assert_clean("src/view.ts", typescript);
    assert_clean("src/view.tsx", typescript);
    assert_clean("src/view.js", typescript);
    assert_clean(
        "src/lib.rs",
        "pub fn run(mut n: u32) {\n    debug_assert!({ n += 1; n > 0 });\n    assert!({ n += 1; n > 0 });\n}\n",
    );
}

// The levels, the trial and the packs (test 7).

/// The note when `reviewed` is 18 and a file in a language of the rule is checked.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 18. On trial, running report-only: no-assertion-side-effects. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

const ONE_ASSERT: &str = "class Queue {\n    void run() {\n        assert size++ > 0;\n    }\n}\n";

#[test]
fn with_core_reviewed_at_18_the_assert_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(18, "");
    repo.track("src/Queue.java", ONE_ASSERT);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c18_line("report-only", "src/Queue.java", 3, 9)
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_19_the_assert_is_a_required_finding_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(19, "");
    repo.track("src/Queue.java", ONE_ASSERT);
    repo.track("src/Queue.cs", &csharp("        Debug.Assert(size++ > 0);"));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}{}",
            c18_line("required", "src/Queue.cs", 5, 9),
            c18_line("required", "src/Queue.java", 3, 9)
        )
    );
    assert_eq!(notes(&output), "");
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(18, C18_REQUIRED);
    repo.track("src/Queue.java", ONE_ASSERT);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c18_line("required", "src/Queue.java", 3, 9)
    );
    assert_eq!(notes(&output), "");
}

#[test]
fn a_java_and_a_csharp_file_put_the_rule_on_trial_and_a_typescript_and_a_rust_file_do_not() {
    for (path, text) in [
        ("src/Queue.java", "class Queue {}\n"),
        ("src/Queue.cs", "class Queue {}\n"),
    ] {
        let repo = Repo::with_core_reviewed(18, "");
        repo.track(path, text);

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stderr(&output));
        assert_eq!(notes(&output), TRIAL_NOTE, "{path}");
    }

    for (path, text) in [
        ("src/view.ts", "export const order = 1;\n"),
        ("src/view.tsx", "export const order = 1;\n"),
        ("src/lib.rs", "pub fn run() {}\n"),
    ] {
        let repo = Repo::with_core_reviewed(18, "");
        repo.track(path, text);

        let output = repo.check(&[]);

        assert_eq!(
            notes(&output),
            "",
            "{path}: no pattern of the rule reads it"
        );
        let packs = repo.run("packs", &[]);
        assert!(
            !stdout(&packs).contains("no-assertion-side-effects"),
            "{path}: {}",
            stdout(&packs)
        );
    }
}

#[test]
fn proctor_packs_lists_the_rule_on_trial_when_a_java_file_is_there() {
    let repo = Repo::with_core_reviewed(18, "");
    repo.track("src/Queue.java", "class Queue {}\n");

    let packs = repo.run("packs", &[]);

    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 18; on trial: no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

// The explanation (test 5, and docs/design/language-rules.md, "The policy").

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
fn explain_prints_the_pack_edition_level_and_languages_and_says_why_typescript_and_rust_have_no_pattern()
 {
    let text = explain("no-assertion-side-effects");

    assert!(
        text.starts_with(
            "pack: core (edition 19); recommended level: required; languages: Java, C#\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-assertion-side-effects (C18)\n"),
        "{text}"
    );
    assert!(
        text.contains("## Why TypeScript has no pattern\n\n`console.assert` and Node's `assert` run in every build."),
        "{text}"
    );
    assert!(
        text.contains(
            "## Why Rust has no pattern\n\n`debug_assert!` is removed from release builds"
        ),
        "{text}"
    );
    assert!(text.contains("a pattern there needs types"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_19_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C18 no-assertion-side-effects: recommended level required, edition 19; languages: Java, C#\n"
        ),
        "{text}"
    );
}
