//! Black-box tests of C14 `no-unsafe-without-safety-comment` through `proctor check`,
//! `proctor packs` and `proctor explain` (docs/design/language-rules.md, "RS1
//! `no-unsafe-without-safety-comment`", and "How we'll know it works", tests 2, 3, 4, 6 and 8; RS1
//! was the working name of the rule). Each test makes a throwaway git repository, runs the built
//! binary in it, and reads stdout, stderr, the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the placements of the "Not flagged" column, and the trial
//! of a rule that joined `core` at edition 15.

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

const C14_REQUIRED: &str = "no-unsafe-without-safety-comment = \"required\"";

const MESSAGE: &str = "this `unsafe` has no `SAFETY:` comment that says why it is sound";
const FIX: &str = "write a `// SAFETY:` comment above it that names the invariant it relies on";

const BAD_RS: &str = "src/rules/no_unsafe_without_safety_comment/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_unsafe_without_safety_comment/examples/rust/good.rs";

// The line and column of each finding that a copy of the `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column of the first `unsafe` on it.
const BAD_RS_PLACES: [(usize, usize); 27] = [
    (8, 16),
    (13, 5),
    (17, 5),
    (22, 14),
    (30, 9),
    (35, 16),
    (43, 16),
    (49, 17),
    (51, 18),
    (56, 16),
    (62, 16),
    (73, 16),
    (80, 18),
    (85, 16),
    (91, 1),
    (93, 1),
    (98, 1),
    (102, 5),
    (110, 20),
    (116, 17),
    (121, 26),
    (130, 16),
    (135, 13),
    (140, 16),
    (147, 9),
    (157, 9),
    (166, 5),
];

/// The concise line of C14 at `level`, at `line` and `column` in `path`.
fn c14_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C14[no-unsafe-without-safety-comment] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C14 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c14_line(level, path, *line, *column))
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

/// The note when `reviewed` is `reviewed` and a file in a language of C15 `no-hardcoded-secret`
/// (edition 16) puts it on trial, and no Rust file puts C14 on trial: it names that rule alone. A
/// file that is not Rust puts C16 `no-return-null-collection` (edition 17) on trial too: the tests
/// of such a file add it.
fn secret_trial_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-hardcoded-secret, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// One `unsafe` block with no comment: one C14 finding, at line 3, column 16.
const ONE_BLOCK: &str = "fn read(pointer: *const u8) -> u8 {\n    let first = 1;\n    let byte = unsafe { *pointer };\n    byte\n}\n";

/// The line and column of the block in [`ONE_BLOCK`].
const ONE_BLOCK_PLACE: (usize, usize) = (3, 16);

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as a Rust file, gives no finding.
fn assert_clean(source: &str) {
    let output = check_file("src/lib.rs", source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{source}");
}

/// Assert that `source`, as a Rust file, gives one finding for each of `places`.
fn assert_findings(source: &str, places: &[(usize, usize)]) {
    let output = check_file("src/lib.rs", source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/lib.rs", places),
        "{source}"
    );
}

/// `body` as the body of a function, so a test states the shape and not the frame.
fn in_a_function(body: &str) -> String {
    format!("fn f(pointer: *const u8) -> u8 {{\n{body}\n}}\n")
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_bad_example_reports_every_marked_unsafe_and_exits_1() {
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track("src/bad.rs", &example(BAD_RS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.rs", &BAD_RS_PLACES)
    );
}

#[test]
fn a_copy_of_the_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track("src/good.rs", &example(GOOD_RS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track("src/lib.rs", ONE_BLOCK);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this `unsafe` has no `// SAFETY:` comment"),
        "{text}"
    );
    assert!(
        text.contains(
            "write a `// SAFETY:` comment that says which invariant makes it sound; if you can't name one, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/lib.rs:3"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_unsafe_covers_the_finding() {
    // The allow comment is a comment that does not start with `SAFETY:`, so it is the allow, and
    // not a proof, that silences the finding.
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track(
        "src/lib.rs",
        &ONE_BLOCK.replacen(
            "    let byte",
            "    // proctor: allow no-unsafe-without-safety-comment: the proof is in the design note\n    let byte",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn an_unsafe_block_with_no_comment_is_a_finding_at_the_word_unsafe() {
    assert_findings(ONE_BLOCK, &[ONE_BLOCK_PLACE]);
}

#[test]
fn an_unsafe_impl_with_no_comment_is_a_finding_at_the_word_unsafe() {
    assert_findings(
        "struct Handle(*mut u8);\n\nunsafe impl Send for Handle {}\n",
        &[(3, 1)],
    );
}

#[test]
fn an_unsafe_impl_with_a_generic_or_a_where_clause_is_a_finding() {
    assert_findings(
        "unsafe impl<T: Send> Sync for Cell<T> where T: Copy {}\n",
        &[(1, 1)],
    );
}

#[test]
fn a_block_over_several_lines_is_a_finding_at_its_first_line() {
    assert_findings(
        &in_a_function("    let byte = unsafe {\n        *pointer\n    };\n    byte"),
        &[(2, 16)],
    );
}

#[test]
fn each_block_without_a_proof_is_a_finding_of_its_own() {
    assert_findings(
        &in_a_function(
            "    let a = unsafe { *pointer };\n    let b = unsafe { *pointer.add(1) };\n    a + b",
        ),
        &[(2, 13), (3, 13)],
    );
}

#[test]
fn a_comment_above_one_block_does_not_cover_the_next_block_in_a_row() {
    assert_findings(
        &in_a_function(
            "    // SAFETY: the caller passes two live bytes.\n    let a = unsafe { *pointer };\n    let b = unsafe { *pointer.add(1) };\n    a + b",
        ),
        &[(4, 13)],
    );
}

#[test]
fn a_comment_that_does_not_start_with_safety_and_a_colon_is_no_proof() {
    for comment in [
        "// The pointer is live.",
        "// safety: the pointer is live.",
        "// SAFETY the pointer is live.",
        "// Safety: the pointer is live.",
        "// see SAFETY: the pointer is live.",
    ] {
        assert_findings(
            &in_a_function(&format!("    {comment}\n    unsafe {{ *pointer }}")),
            &[(3, 5)],
        );
    }
}

#[test]
fn a_proof_after_the_block_or_after_another_statement_is_no_proof() {
    assert_findings(
        &in_a_function(
            "    let byte = unsafe { *pointer };\n    // SAFETY: the pointer is live.\n    byte",
        ),
        &[(2, 16)],
    );
    assert_findings(
        &in_a_function(
            "    // SAFETY: the pointer is live.\n    let size = 1;\n    let byte = unsafe { *pointer.add(size) };\n    byte",
        ),
        &[(4, 16)],
    );
}

#[test]
fn a_proof_in_a_block_that_does_not_start_with_it_is_no_proof() {
    assert_findings(
        &in_a_function(
            "    let byte = unsafe {\n        let offset = 0;\n        // SAFETY: the pointer is live.\n        *pointer.add(offset)\n    };\n    byte",
        ),
        &[(2, 16)],
    );
}

#[test]
fn unsafe_in_test_code_and_in_an_unsafe_fn_is_a_finding() {
    assert_findings(
        "#[cfg(test)]\nmod tests {\n    #[test]\n    fn read() {\n        let value = 1u8;\n        let byte = unsafe { *(&value as *const u8) };\n        assert_eq!(byte, 1);\n    }\n}\n",
        &[(6, 20)],
    );
    assert_findings(
        "unsafe fn read(pointer: *const u8) -> u8 {\n    unsafe { *pointer }\n}\n",
        &[(2, 5)],
    );
}

#[test]
fn a_proof_placed_where_the_design_says_gives_no_finding() {
    let proof = "// SAFETY: the pointer is live.";
    let placements = [
        // Above a let, above a statement, above a tail expression.
        format!("    {proof}\n    let byte = unsafe {{ *pointer }};\n    byte"),
        format!("    {proof}\n    unsafe {{ pointer.read() }};\n    1"),
        format!("    {proof}\n    unsafe {{ *pointer }}"),
        // Above a match arm, and above the body of an arm.
        format!(
            "    match 1 {{\n        {proof}\n        0 => unsafe {{ *pointer }},\n        _ => 0,\n    }}"
        ),
        format!(
            "    match 1 {{\n        0 =>\n        {proof}\n        unsafe {{ *pointer }},\n        _ => 0,\n    }}"
        ),
        // Above an argument on its own line.
        format!("    combine(\n        1,\n        {proof}\n        unsafe {{ *pointer }},\n    )"),
        // A comment with an attribute between, and a comment with a blank line between.
        format!(
            "    {proof}\n    #[allow(unused_unsafe)]\n    let byte = unsafe {{ *pointer }};\n    byte"
        ),
        format!("    {proof}\n\n    let byte = unsafe {{ *pointer }};\n    byte"),
        // The proof is several lines, and the SAFETY line is the first of them.
        format!(
            "    {proof}\n    // It stays live while the caller holds the lock.\n    let byte = unsafe {{ *pointer }};\n    byte"
        ),
        // A block comment.
        "    /* SAFETY: the pointer is live. */\n    let byte = unsafe { *pointer };\n    byte"
            .to_string(),
        // The first thing in the block.
        format!("    let byte = unsafe {{\n        {proof}\n        *pointer\n    }};\n    byte"),
        // Above the statement that holds the block, which covers two blocks in it.
        format!(
            "    {proof}\n    let sum = unsafe {{ *pointer }} + unsafe {{ *pointer.add(1) }};\n    sum"
        ),
    ];
    for body in placements {
        assert_clean(&in_a_function(&body));
    }
}

#[test]
fn a_proof_above_an_unsafe_impl_gives_no_finding() {
    assert_clean("// SAFETY: a `Handle` owns its byte.\nunsafe impl Send for Handle {}\n");
    assert_clean(
        "/// A handle.\n// SAFETY: a `Handle` owns its byte.\n#[allow(clippy::x)]\nunsafe impl Send for Handle {}\n",
    );
}

#[test]
fn a_proof_above_an_item_covers_a_tail_block_with_nothing_between() {
    assert_clean(
        "// SAFETY: the pointer is live.\nfn read(pointer: *const u8) -> u8 {\n    unsafe { *pointer }\n}\n",
    );
}

#[test]
fn a_declaration_and_other_unsafe_syntax_is_not_read() {
    assert_clean(
        "unsafe fn read(pointer: *const u8) -> u8 {\n    *pointer\n}\n\nunsafe trait Zeroable {}\n\nunsafe extern \"C\" {\n    fn strlen(text: *const u8) -> usize;\n}\n\n#[unsafe(no_mangle)]\npub extern \"C\" fn exported() {}\n",
    );
}

#[test]
fn the_word_in_a_comment_a_string_or_a_name_gives_no_finding() {
    assert_clean(
        "fn words() -> &'static str {\n    let unsafe_count = 0; // not an unsafe block\n    \"unsafe { }\"\n}\n",
    );
}

#[test]
fn an_unsafe_block_in_a_file_that_is_not_rust_is_not_read() {
    for (path, source) in [
        (
            "src/Order.cs",
            "class Order\n{\n    void Read() { unsafe { Touch(); } }\n}\n",
        ),
        ("src/view.ts", "export const unsafe = { x: 1 };\n"),
        (
            "src/Order.java",
            "class Order { void read() { int unsafe = 1; } }\n",
        ),
    ] {
        let output = check_file(path, source);
        assert_eq!(output.status.code(), Some(0), "{path}: {}", stderr(&output));
        assert_eq!(stdout(&output), "", "{path}");
    }
}

#[test]
fn a_rules_line_in_a_repository_with_no_rust_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C14_REQUIRED);
    repo.track(
        "src/Order.cs",
        "class Order\n{\n    void Read() { unsafe { Touch(); } }\n}\n",
    );
    repo.track("src/view.ts", "export const order = 1;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The level of the rule, and the trial of a rule that joined `core` at edition 15 (test 4a).

/// The note when `reviewed` is 14: C14 is on trial, and `reviewed` moves to 15.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 14. On trial, running report-only: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_14_the_unsafe_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/lib.rs", ONE_BLOCK);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(
        stdout(&loud),
        c14_line(
            "report-only",
            "src/lib.rs",
            ONE_BLOCK_PLACE.0,
            ONE_BLOCK_PLACE.1
        )
    );
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_15_the_unsafe_is_a_required_finding_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(15, "");
    repo.track("src/lib.rs", ONE_BLOCK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        c14_line(
            "required",
            "src/lib.rs",
            ONE_BLOCK_PLACE.0,
            ONE_BLOCK_PLACE.1
        )
    );
    assert_eq!(notes(&output), secret_trial_note(15));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(14, C14_REQUIRED);
    repo.track("src/lib.rs", ONE_BLOCK);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        c14_line(
            "required",
            "src/lib.rs",
            ONE_BLOCK_PLACE.0,
            ONE_BLOCK_PLACE.1
        )
    );
    assert_eq!(notes(&output), secret_trial_note(14));
}

#[test]
fn in_a_repository_with_only_java_csharp_and_typescript_files_the_rule_is_not_on_trial_and_no_note_names_it()
 {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/Order.java", "class Order {}\n");
    repo.track("src/Order.cs", "class Order {}\n");
    repo.track("src/view.ts", "export const order = 1;\n");
    repo.track("src/view.tsx", "export const order = 1;\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        secret_trial_note(14).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 14; on trial: no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn a_rust_file_under_check_exclude_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_config(
        "[packs]\ncore = { level = \"required\", reviewed = 14 }\n\n[check]\nexclude = [\"gen/**\"]\n",
    );
    repo.track("gen/bindings.rs", ONE_BLOCK);
    repo.track("src/view.ts", "export const order = 1;\n");

    let check = repo.check(&["--include-report-only"]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(
        notes(&check),
        secret_trial_note(14).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality. See its"
        )
    );
}

#[test]
fn the_first_committable_rust_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/view.ts", "export const order = 1;\n");
    assert_eq!(
        notes(&repo.check(&[])),
        secret_trial_note(14).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality. See its"
        )
    );

    repo.dir.child("src/lib.rs").write_str(ONE_BLOCK).unwrap();
    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    // A TypeScript file is there too, so C16 is on trial.
    assert_eq!(
        notes(&check),
        TRIAL_NOTE.replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality. See its"
        )
    );
    assert_eq!(
        stdout(&check),
        c14_line(
            "report-only",
            "src/lib.rs",
            ONE_BLOCK_PLACE.0,
            ONE_BLOCK_PLACE.1
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 14; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality\n"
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
fn explain_prints_the_pack_edition_level_and_languages_and_names_each_language_it_leaves_out() {
    let text = explain("no-unsafe-without-safety-comment");

    assert!(
        text.starts_with(
            "pack: core (edition 15); recommended level: required; languages: Rust\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-unsafe-without-safety-comment (C14)\n"),
        "{text}"
    );
    for language in ["Java", "TypeScript", "C#"] {
        assert!(text.contains(language), "{language}: {text}");
    }
}

#[test]
fn explain_core_lists_the_rule_at_edition_15_with_its_language() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C14 no-unsafe-without-safety-comment: recommended level required, edition 15; languages: Rust\n"
        ),
        "{text}"
    );
}
