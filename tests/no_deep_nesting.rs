//! Black-box tests of X2 `no-deep-nesting` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/size-limits.md, "How we'll know it works"). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr and the exit
//! code.
//!
//! The example test (`tests/rule_examples.rs`) runs the count on the examples (tests 1 to 3), and
//! `tests/rule_speed.rs` holds the speed guard (test 10). The threshold tests (test 4 and the
//! threshold clause of test 7) are in `tests/thresholds.rs`. These tests check what a user sees:
//! the examples through the binary, the place of a finding, the words with the depth and the
//! limit, the pack and its trial, `allow`, the fingerprint and the explanation.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const SLUG: &str = "no-deep-nesting";

/// X2 at `required`, so a finding exits 1.
const X2_REQUIRED: &str = "[rules]\nno-deep-nesting = \"required\"\n";

const FIX: &str = "return early, or move the inner part into a function of its own";

/// A Rust function nested five levels deep, one past the default of four. The fifth `if` is at
/// line 6, column 21.
const RUST_FIVE: &str = "fn f(a: bool, b: bool, c: bool, d: bool, e: bool) {
    if a {
        if b {
            if c {
                if d {
                    if e {
                        run();
                    }
                }
            }
        }
    }
}
";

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

/// The `concise` lines of a `check` of `source` at `path` with X2 on.
fn concise_of(path: &str, source: &str) -> String {
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track(path, source);
    stdout(&repo.check(&["--format", "concise"]))
}

/// The concise line of one finding of X2 at `required` with `depth` levels past the limit of 4.
fn line_of(path: &str, line: usize, column: usize, depth: usize) -> String {
    format!(
        "{path}:{line}:{column}: required X2[{SLUG}] this block takes its function to {depth} levels of nesting, past the limit of 4; fix: {FIX}\n"
    )
}

#[test]
fn the_fifth_level_is_a_finding_at_its_block_with_the_depth_and_the_limit_and_the_fourth_is_not() {
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", RUST_FIVE);
    let four = RUST_FIVE.replace(
        "                    if e {\n                        run();\n                    }\n",
        "                    run();\n",
    );
    let clean = Repo::with_config(X2_REQUIRED);
    clean.track("src/lib.rs", &four);

    let output = repo.check(&["--format", "concise"]);
    let at_the_limit = clean.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), line_of("src/lib.rs", 6, 21, 5));
    assert_eq!(
        at_the_limit.status.code(),
        Some(0),
        "{}",
        stderr(&at_the_limit)
    );
    assert_eq!(stdout(&at_the_limit), "");
}

// The examples through the binary (tests 1 to 3).

const BAD_RUST: &str = "src/rules/no_deep_nesting/examples/rust/bad.rs";
const GOOD_RUST: &str = "src/rules/no_deep_nesting/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_deep_nesting/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_deep_nesting/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_deep_nesting/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_deep_nesting/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_deep_nesting/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_deep_nesting/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_deep_nesting/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_deep_nesting/examples/csharp/good.cs";

fn example(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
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

/// A copy of the `bad` example at `path` gives a finding at the line of each marker, each with
/// the words of the rule, the limit of 4 and a depth above it, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str) {
    let source = example(example_file);
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track(path, &source);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found: Vec<usize> = stdout(&output)
        .lines()
        .map(|line| line.split(':').nth(1).unwrap().parse().unwrap())
        .collect();
    assert_eq!(found, marked_lines(&source), "{}", stdout(&output));
    for line in stdout(&output).lines() {
        let prefix = format!(": required X2[{SLUG}] this block takes its function to ");
        assert!(line.contains(&prefix), "{line}");
        let words = line.split_once(&prefix).unwrap().1;
        assert!(
            words.ends_with(&format!(
                " levels of nesting, past the limit of 4; fix: {FIX}"
            )),
            "{line}"
        );
    }
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_RUST, "src/billing.rs");
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_JAVA, "src/Billing.java");
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/billing.ts");
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/billing.tsx");
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Billing.cs");
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_and_exits_0() {
    for (example_file, path) in [
        (GOOD_RUST, "src/billing.rs"),
        (GOOD_JAVA, "src/Billing.java"),
        (GOOD_TS, "src/billing.ts"),
        (GOOD_TSX, "src/billing.tsx"),
        (GOOD_CS, "src/Billing.cs"),
    ] {
        let repo = Repo::with_config(X2_REQUIRED);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
    }
}

// The depth and the place of a finding ("What one level is", "Where a finding is").

#[test]
fn the_depth_in_the_words_is_the_deepest_level_of_the_region_and_the_finding_is_at_its_outermost_block()
 {
    let seven = "fn f(a: bool) {
    if a {
        if a {
            if a {
                if a {
                    if a {
                        if a {
                            if a {
                                run();
                            }
                        }
                    }
                }
            }
        }
    }
}
";

    assert_eq!(
        concise_of("src/lib.rs", seven),
        line_of("src/lib.rs", 6, 21, 7)
    );
}

#[test]
fn an_else_if_chain_is_one_level_and_each_arm_that_goes_past_the_limit_is_a_region_of_its_own() {
    // The chain is at level 4. The `if` in each of its two arms is the fifth level.
    let source = "fn f(a: bool, b: bool, c: bool, d: bool, e: bool, g: bool) {
    if a {
        if b {
            if c {
                if d {
                    if e {
                        run();
                    }
                } else if g {
                    if e {
                        run();
                    }
                }
            }
        }
    }
}
";

    assert_eq!(
        concise_of("src/lib.rs", source),
        format!(
            "{}{}",
            line_of("src/lib.rs", 6, 21, 5),
            line_of("src/lib.rs", 10, 21, 5)
        )
    );
}

#[test]
fn an_else_block_with_an_if_in_it_is_a_level_and_an_else_if_is_not() {
    let source = "fn f(a: bool, b: bool, c: bool, d: bool, e: bool) {
    if a {
        if b {
            if c {
                if d {
                    run();
                } else {
                    if e {
                        run();
                    }
                }
            }
        }
    }
}
";

    assert_eq!(
        concise_of("src/lib.rs", source),
        line_of("src/lib.rs", 8, 21, 5)
    );
}

#[test]
fn a_let_else_starts_its_finding_at_let_and_the_code_after_it_is_not_inside_it() {
    let source = "fn f(a: bool, b: bool, c: bool, d: bool) {
    if a {
        if b {
            if c {
                if d {
                    let Some(x) = next() else {
                        return;
                    };
                    run(x);
                }
            }
        }
    }
}
";

    assert_eq!(
        concise_of("src/lib.rs", source),
        line_of("src/lib.rs", 6, 21, 5)
    );
}

#[test]
fn the_value_block_of_a_let_is_no_level_for_the_code_in_it() {
    // Four `if` levels inside the value block of a `let`: the block is not a level, so the depth
    // is 4, at the limit, and there is no finding.
    let source = "fn f(a: bool, b: bool, c: bool, d: bool) {
    let x = {
        if a {
            if b {
                if c {
                    if d {
                        1
                    } else {
                        2
                    }
                } else {
                    3
                }
            } else {
                4
            }
        } else {
            5
        }
    };
    run(x);
}
";

    assert_eq!(concise_of("src/lib.rs", source), "");
}

#[test]
fn a_labelled_rust_loop_starts_its_finding_at_the_keyword_and_its_head_holds_no_label() {
    let labelled = RUST_FIVE.replace("if e {", "'outer: loop {");
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", &labelled);

    let output = repo.check(&["--format", "full"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let underline = format!("{}{}", " ".repeat(28), "^".repeat("loop".len()));
    assert_eq!(
        stdout(&output),
        format!(
            "error[X2]: this block takes its function to 5 levels of nesting, past the limit of 4\n --> src/lib.rs:6:29\n  |\n6 |                     'outer: loop {{\n  | {underline}\n  |\nhelp: {FIX}\nsee: proctor explain {SLUG}\n\n"
        )
    );
    // The fingerprint holds the head from the keyword on, so the label is not in it.
    let unlabelled = RUST_FIVE.replace("if e {", "loop {");
    assert_eq!(fingerprints(&labelled), fingerprints(&unlabelled));
}

#[test]
fn a_closure_starts_the_count_again_and_its_own_region_is_a_finding_with_its_own_depth() {
    let source = "fn f(a: bool, b: bool, c: bool, d: bool, e: bool) {
    if a {
        if b {
            if c {
                if d {
                    if e {
                        let task = || {
                            if a {
                                if b {
                                    if c {
                                        if d {
                                            if e {
                                                run();
                                            }
                                        }
                                    }
                                }
                            }
                        };
                    }
                }
            }
        }
    }
}
";

    assert_eq!(
        concise_of("src/lib.rs", source),
        format!(
            "{}{}",
            line_of("src/lib.rs", 6, 21, 5),
            line_of("src/lib.rs", 12, 45, 5)
        )
    );
}

#[test]
fn a_finding_names_the_columns_of_a_tab_indented_block_in_characters() {
    let source = "fn f(a: bool) {\n\tif a {\n\t\tif a {\n\t\t\tif a {\n\t\t\t\tif a {\n\t\t\t\t\tif a {\n\t\t\t\t\t\trun();\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n}\n";

    assert_eq!(
        concise_of("src/lib.rs", source),
        line_of("src/lib.rs", 6, 6, 5)
    );
}

#[test]
fn a_source_nested_a_thousand_levels_deep_gives_one_finding_and_does_not_overflow_the_stack() {
    let mut source = String::from("fn f(a: bool) {\n");
    source.push_str(&"if a {\n".repeat(1000));
    source.push_str(&"}\n".repeat(1000));
    source.push_str("}\n");

    assert_eq!(
        concise_of("src/lib.rs", &source),
        line_of("src/lib.rs", 6, 1, 1000)
    );
}

// The level and the pack.

#[test]
fn the_complexity_pack_at_edition_2_runs_the_rule_at_flagged_so_a_finding_fails_only_under_strict()
{
    let repo = Repo::with_config("[packs]\ncomplexity = { level = \"required\", reviewed = 2 }\n");
    repo.track("src/lib.rs", RUST_FIVE);

    let plain = repo.check(&["--format", "concise"]);
    let strict = repo.check(&["--format", "concise", "--strict"]);

    // The pack's level is a ceiling: the rule's recommended level, `flagged`, applies.
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(
        stdout(&plain),
        format!(
            "src/lib.rs:6:21: flagged X2[{SLUG}] this block takes its function to 5 levels of nesting, past the limit of 4; fix: {FIX}\n"
        )
    );
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    // A repository that reviewed edition 2 has nothing on trial, so no note.
    assert!(!stderr(&plain).contains("on trial"), "{}", stderr(&plain));
}

/// The note when `complexity` is reviewed at edition 1 and a Rust file is checked: X2 joined the
/// pack at edition 2.
const TRIAL_NOTE: &str = "proctor: complexity is at edition 2 and you reviewed edition 1. On trial, running report-only: no-deep-nesting. See its findings with `proctor check --include-report-only`, then set packs.complexity.reviewed = 2\n";

#[test]
fn with_the_complexity_pack_reviewed_at_1_the_rule_is_on_trial_so_the_finding_is_not_printed_and_the_note_names_it()
 {
    let repo = Repo::with_config("[packs]\ncomplexity = { level = \"required\", reviewed = 1 }\n");
    repo.track("src/lib.rs", RUST_FIVE);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only", "--format", "concise"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert!(stderr(&quiet).starts_with(TRIAL_NOTE), "{}", stderr(&quiet));
    assert_eq!(loud.status.code(), Some(0), "{}", stderr(&loud));
    assert_eq!(
        stdout(&loud),
        format!(
            "src/lib.rs:6:21: report-only X2[{SLUG}] this block takes its function to 5 levels of nesting, past the limit of 4; fix: {FIX}\n"
        )
    );
}

#[test]
fn the_rule_is_off_until_the_repository_switches_the_pack_on_or_names_the_rule() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 1 }\n");
    repo.track("src/lib.rs", RUST_FIVE);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// `allow`.

#[test]
fn an_allow_on_the_line_before_the_block_covers_the_finding_and_one_before_the_function_does_not() {
    let before_the_block = RUST_FIVE.replace(
        "                    if e {",
        "                    // proctor: allow no-deep-nesting: the nesting is the shape of this parser\n                    if e {",
    );
    let before_the_function = format!(
        "// proctor: allow no-deep-nesting: the nesting is the shape of this parser\n{RUST_FIVE}"
    );
    let other = before_the_block.replace("allow no-deep-nesting", "allow no-catch-all");

    let covered = Repo::with_config(X2_REQUIRED);
    covered.track("src/lib.rs", &before_the_block);
    let function = Repo::with_config(X2_REQUIRED);
    function.track("src/lib.rs", &before_the_function);
    let kept = Repo::with_config(X2_REQUIRED);
    kept.track("src/lib.rs", &other);

    let covered = covered.check(&["--format", "concise"]);
    let function = function.check(&["--format", "concise"]);
    let kept = kept.check(&["--format", "concise"]);

    assert_eq!(covered.status.code(), Some(0), "{}", stderr(&covered));
    assert_eq!(stdout(&covered), "");
    // The `allow` on the function covers its next line only, so the finding at the block stays.
    assert_eq!(function.status.code(), Some(1), "{}", stderr(&function));
    assert!(
        stdout(&function).contains(&format!("src/lib.rs:7:21: required X2[{SLUG}]")),
        "{}",
        stdout(&function)
    );
    assert_eq!(kept.status.code(), Some(1), "{}", stderr(&kept));
    assert!(
        stdout(&kept).contains(&format!("src/lib.rs:7:21: required X2[{SLUG}]")),
        "{}",
        stdout(&kept)
    );
}

// The agent format (test 9).

#[test]
fn the_agent_format_gives_the_agent_words_with_the_depth_and_the_limit_and_never_names_where_the_limit_is_set()
 {
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", RUST_FIVE);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        format!(
            "X2 {SLUG} (required) at src/lib.rs:6:21\nfact: the code from this block on is nested 5 levels deep in its function, and the limit is 4\ncode: if e {{\nfix: return early so the rest needs no `else`, or move the inner part into a function whose name says what it does; if the nesting is the shape of the problem, such as a parser or a state machine, say so in your report\n"
        )
    );
    assert!(!text.contains("thresholds"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

// The full format.

#[test]
fn the_full_format_underlines_the_head_of_the_block_and_nothing_after_it() {
    let source = RUST_FIVE.replace("if e {", "if e && a {");
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", &source);

    let output = repo.check(&["--format", "full"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let underline = format!("{}{}", " ".repeat(20), "^".repeat("if e && a".len()));
    assert_eq!(
        stdout(&output),
        format!(
            "error[X2]: this block takes its function to 5 levels of nesting, past the limit of 4\n --> src/lib.rs:6:21\n  |\n6 |                     if e && a {{\n  | {underline}\n  |\nhelp: {FIX}\nsee: proctor explain {SLUG}\n\n"
        )
    );
}

// Fingerprints (test 7, without its threshold clause).

/// The fingerprints of a `check` of `source` at `src/lib.rs` with X2 on.
fn fingerprints(source: &str) -> Vec<String> {
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", source);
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

#[test]
fn a_finding_keeps_its_fingerprint_when_ten_lines_are_added_above_it_or_its_body_changes() {
    let moved = format!("{}{RUST_FIVE}", "// a line\n".repeat(10));
    let new_body = RUST_FIVE.replace("run();", "run();\n                        stop();");
    let new_spacing = RUST_FIVE.replace("if e {", "if   e   {");

    let before = fingerprints(RUST_FIVE);

    assert_eq!(before.len(), 1);
    assert_eq!(fingerprints(&moved), before);
    assert_eq!(fingerprints(&new_body), before);
    assert_eq!(fingerprints(&new_spacing), before);
}

#[test]
fn a_changed_condition_changes_the_fingerprint_and_so_does_a_changed_function() {
    let new_condition = RUST_FIVE.replace("if e {", "if !e {");
    let renamed = RUST_FIVE.replace("fn f(", "fn g(");

    let before = fingerprints(RUST_FIVE);

    assert_ne!(fingerprints(&new_condition), before);
    assert_ne!(fingerprints(&renamed), before);
}

#[test]
fn a_for_and_an_if_at_the_same_place_have_different_fingerprints_and_a_bare_keyword_is_its_head() {
    let a_loop = RUST_FIVE.replace("if e {", "loop {");
    let a_for = RUST_FIVE.replace("if e {", "for item in items {");

    let loop_print = fingerprints(&a_loop);
    let for_print = fingerprints(&a_for);

    assert_ne!(loop_print, for_print);
    assert_ne!(loop_print, fingerprints(RUST_FIVE));
}

// The explanation and the pack (test 8).

fn explain(name: &str) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap()
}

#[test]
fn explain_prints_the_pack_edition_level_languages_and_the_default_threshold_of_the_rule() {
    let output = explain(SLUG);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    let text = stdout(&output);
    assert!(
        text.starts_with(
            "pack: complexity (edition 2); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\nthreshold: 4 by default, from 1 to 8; a repository sets it with thresholds.no-deep-nesting\n\n# no-deep-nesting (X2)\n"
        ),
        "{text}"
    );
    // The default is one fact in one place: the threshold line, not the prose.
    assert_eq!(text.matches("by default").count(), 1, "{text}");
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn the_sarif_help_of_the_rule_holds_its_threshold_line() {
    let repo = Repo::with_config(X2_REQUIRED);
    repo.track("src/lib.rs", RUST_FIVE);

    let output = repo.check(&["--format", "sarif"]);

    let log: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let rule = log["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == SLUG)
        .unwrap();
    let help = rule["help"]["text"].as_str().unwrap();
    assert!(
        help.contains(
            "\nthreshold: 4 by default, from 1 to 8; a repository sets it with thresholds.no-deep-nesting\n"
        ),
        "{help}"
    );
}
