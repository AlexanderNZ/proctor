//! Black-box tests of the `[thresholds]` table through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/size-limits.md, "How we'll know it works", tests 4, 5 and 7).
//! Each test makes a throwaway git repository, runs the built binary in it, and reads stdout,
//! stderr and the exit code. The hook tests (test 6) are in `tests/hook_pre_tool.rs`.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fmt::Write;
use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const SLUG: &str = "no-long-parameter-list";

/// X1 at `required`, so a finding exits 1.
const X1_REQUIRED: &str = "[rules]\nno-long-parameter-list = \"required\"\n";

/// The fix of X1, as the concise format prints it.
const FIX: &str = "group the parameters that travel together into one type, or split the function";

/// A Rust function that takes `count` parameters, `p0` to the last, on one line.
fn rust_function_of(count: usize) -> String {
    let parameters: Vec<String> = (0..count).map(|index| format!("p{index}: u8")).collect();
    format!("fn ship({}) {{}}\n", parameters.join(", "))
}

struct Repo {
    dir: TempDir,
    /// The state folder that each run gets, so no test writes to the real one.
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

/// What `proctor check --format concise` prints for `source` at `src/lib.rs` with X1 at
/// `required` and `thresholds` as the text of the `[thresholds]` table.
fn concise_with(thresholds: &str, source: &str) -> Output {
    let repo = Repo::with_config(&format!("{X1_REQUIRED}\n{thresholds}"));
    repo.track("src/lib.rs", source);
    repo.check(&["--format", "concise"])
}

// Test 4: a repository sets the number.

#[test]
fn a_threshold_of_5_flags_a_function_of_6_parameters_that_the_default_leaves_alone() {
    let source = rust_function_of(6);

    let default = concise_with("", &source);
    let lowered = concise_with("[thresholds]\nno-long-parameter-list = 5\n", &source);

    assert_eq!(default.status.code(), Some(0), "{}", stderr(&default));
    assert_eq!(stdout(&default), "");
    assert_eq!(lowered.status.code(), Some(1), "{}", stderr(&lowered));
    assert_eq!(
        stdout(&lowered),
        format!(
            "src/lib.rs:1:4: required X1[{SLUG}] this function takes 6 parameters, past the limit of 5; fix: {FIX}\n"
        )
    );
}

#[test]
fn a_threshold_of_9_leaves_a_function_of_9_parameters_alone_and_10_is_a_finding() {
    let nine = rust_function_of(9);
    let ten = rust_function_of(10);

    let default = concise_with("", &nine);
    let raised_nine = concise_with("[thresholds]\nno-long-parameter-list = 9\n", &nine);
    let raised_ten = concise_with("[thresholds]\nno-long-parameter-list = 9\n", &ten);

    assert_eq!(default.status.code(), Some(1), "{}", stderr(&default));
    assert!(stdout(&default).contains("past the limit of 7"));
    assert_eq!(
        raised_nine.status.code(),
        Some(0),
        "{}",
        stderr(&raised_nine)
    );
    assert_eq!(stdout(&raised_nine), "");
    assert_eq!(raised_ten.status.code(), Some(1), "{}", stderr(&raised_ten));
    assert!(
        stdout(&raised_ten).contains("this function takes 10 parameters, past the limit of 9;"),
        "{}",
        stdout(&raised_ten)
    );
}

#[test]
fn the_agent_format_carries_the_limit_of_the_repository_and_never_names_the_table() {
    let repo = Repo::with_config(&format!(
        "{X1_REQUIRED}\n[thresholds]\nno-long-parameter-list = 5\n"
    ));
    repo.track("src/lib.rs", &rust_function_of(6));

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert!(
        text.contains("fact: this function takes 6 parameters, and the limit is 5\n"),
        "{text}"
    );
    assert!(!text.contains("thresholds"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

#[test]
fn the_threshold_ends_at_both_edges_of_its_range() {
    // 1 is the lowest threshold: two parameters are a finding. 14 is the top: 15 are.
    let lowest = concise_with(
        "[thresholds]\nno-long-parameter-list = 1\n",
        &rust_function_of(2),
    );
    let top_at = concise_with(
        "[thresholds]\nno-long-parameter-list = 14\n",
        &rust_function_of(14),
    );
    let top_past = concise_with(
        "[thresholds]\nno-long-parameter-list = 14\n",
        &rust_function_of(15),
    );

    assert_eq!(lowest.status.code(), Some(1), "{}", stderr(&lowest));
    assert!(stdout(&lowest).contains("past the limit of 1;"));
    assert_eq!(top_at.status.code(), Some(0), "{}", stderr(&top_at));
    assert_eq!(top_past.status.code(), Some(1), "{}", stderr(&top_past));
    assert!(stdout(&top_past).contains("this function takes 15 parameters, past the limit of 14;"));
}

#[test]
fn a_threshold_does_not_change_the_level_of_the_rule() {
    // The rule is `flagged` by its pack: a lower threshold adds findings, and they do not fail
    // the check.
    let repo = Repo::with_config(
        "[packs]\ncomplexity = { level = \"flagged\", reviewed = 2 }\n\n[thresholds]\nno-long-parameter-list = 2\n",
    );
    repo.track("src/lib.rs", &rust_function_of(3));

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).starts_with("src/lib.rs:1:4: flagged X1["),
        "{}",
        stdout(&output)
    );
}

// Test 5: every row of "When the table is wrong".

/// A repository with `config`, that holds a file with no finding for any rule, and the output of
/// `proctor check` in it.
fn check_of(config: &str) -> Output {
    let repo = Repo::with_config(config);
    repo.track("src/lib.rs", "fn main() {}\n");
    repo.check(&[])
}

/// Assert that `proctor check` on `config` stops with exit code 2 and prints `message` after the
/// path of the file.
fn assert_stops_with(config: &str, message: &str) {
    let output = check_of(config);
    let text = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{config}: {text}");
    assert_eq!(stdout(&output), "", "{config}");
    let config_file = Path::new(".proctor").join("config.toml");
    assert!(
        text.contains(&format!("{}: ", config_file.display())),
        "{config}: {text}"
    );
    assert!(text.contains(message), "{config}: {text}");
}

const THE_RULES: &str =
    "the rules that take a threshold are no-deep-nesting and no-long-parameter-list";
const THE_RULES_SHORT: &str =
    "the rules that take one are no-deep-nesting and no-long-parameter-list";

#[test]
fn thresholds_that_is_not_a_table_stops_check() {
    assert_stops_with(
        "thresholds = 5\n",
        "`thresholds` must be a table: write `[thresholds]`",
    );
}

#[test]
fn a_key_that_names_no_rule_stops_check_and_lists_the_rules_that_take_a_threshold() {
    assert_stops_with(
        "[thresholds]\nno-such-rule = 5\n",
        &format!("thresholds.no-such-rule: unknown rule; {THE_RULES}"),
    );
}

#[test]
fn a_key_that_names_a_rule_with_no_threshold_stops_check_and_lists_the_rules_that_take_one() {
    assert_stops_with(
        "[thresholds]\nno-catch-all = 5\n",
        &format!("thresholds.no-catch-all: this rule takes no threshold; {THE_RULES_SHORT}"),
    );
}

#[test]
fn a_key_that_names_a_rule_about_allow_comments_says_it_takes_no_threshold_not_that_it_is_unknown()
{
    assert_stops_with(
        "[thresholds]\nallow-needs-reason = 5\n",
        &format!("thresholds.allow-needs-reason: this rule takes no threshold; {THE_RULES_SHORT}"),
    );
}

#[test]
fn a_value_that_is_not_a_whole_number_in_the_range_stops_check_and_shows_what_was_found() {
    for (written, shown) in [
        ("0", "0"),
        ("15", "15"),
        ("-1", "-1"),
        ("\"7\"", "\"7\""),
        ("7.5", "7.5"),
        ("true", "true"),
    ] {
        assert_stops_with(
            &format!("[thresholds]\nno-long-parameter-list = {written}\n"),
            &format!(
                "thresholds.no-long-parameter-list: must be a whole number from 1 to 14, the most parameters a function may take; found {shown}"
            ),
        );
    }
}

#[test]
fn a_bad_table_stops_check_when_no_rule_runs_and_when_the_rule_is_off() {
    assert_stops_with(
        "[thresholds]\nno-long-parameter-list = 0\n",
        "thresholds.no-long-parameter-list: must be a whole number",
    );
    assert_stops_with(
        "[rules]\nno-long-parameter-list = \"off\"\n\n[thresholds]\nno-long-parameter-list = 99\n",
        "thresholds.no-long-parameter-list: must be a whole number from 1 to 14",
    );
}

#[test]
fn a_valid_line_for_a_rule_that_is_off_is_no_error_and_changes_nothing() {
    let repo = Repo::with_config(
        "[rules]\nno-long-parameter-list = \"off\"\n\n[thresholds]\nno-long-parameter-list = 3\n",
    );
    repo.track("src/lib.rs", &rust_function_of(8));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_empty_table_and_a_table_for_a_pack_that_is_not_on_are_no_error() {
    let output = check_of("[thresholds]\n");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    let output = check_of("[thresholds]\nno-long-parameter-list = 14\n");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn packs_does_not_stop_on_a_bad_thresholds_table() {
    for config in [
        "thresholds = 5\n",
        "[thresholds]\nno-such-rule = 5\n",
        "[thresholds]\nno-long-parameter-list = 99\n",
    ] {
        let repo = Repo::with_config(config);

        let output = repo.run("packs", &[]);

        assert_eq!(
            output.status.code(),
            Some(0),
            "{config}: {}",
            stderr(&output)
        );
        assert!(
            stdout(&output).contains("complexity (edition 2)"),
            "{config}: {}",
            stdout(&output)
        );
    }
}

#[test]
fn the_unknown_top_level_key_message_lists_the_five_tables() {
    let output = check_of("[surprise]\nkey = 1\n");

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains(
            "unknown top-level key `surprise`; the file holds `[[gate]]` tables and the `[rules]`, `[check]`, `[packs]`, `[layers]` and `[thresholds]` tables"
        ),
        "{}",
        stderr(&output)
    );
}

// The explanation (the last part of the threshold line).

#[test]
fn explain_gives_the_range_and_where_a_repository_sets_the_threshold() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", SLUG])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains(
            "\nthreshold: 7 by default, from 1 to 14; a repository sets it with thresholds.no-long-parameter-list\n"
        ),
        "{}",
        stdout(&output)
    );
}

// Test 7: fingerprints and the threshold.

/// The fingerprints of a `check` of `source` at `src/lib.rs` with X1 on and `thresholds` as the
/// text of the `[thresholds]` table.
fn fingerprints(thresholds: &str, source: &str) -> Vec<String> {
    let repo = Repo::with_config(&format!("{X1_REQUIRED}\n{thresholds}"));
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
fn an_x1_finding_keeps_its_fingerprint_when_the_threshold_changes() {
    let source = rust_function_of(8);

    let at_default = fingerprints("", &source);
    let lowered = fingerprints("[thresholds]\nno-long-parameter-list = 3\n", &source);
    let raised = fingerprints("[thresholds]\nno-long-parameter-list = 7\n", &source);

    assert_eq!(at_default.len(), 1);
    assert_eq!(lowered, at_default);
    assert_eq!(raised, at_default);
}

// X2 `no-deep-nesting`: its part of tests 4 and 7, its range (test 5) and its threshold line.

const X2_SLUG: &str = "no-deep-nesting";

/// X2 at `required`, so a finding exits 1.
const X2_REQUIRED: &str = "[rules]\nno-deep-nesting = \"required\"\n";

const X2_FIX: &str = "return early, or move the inner part into a function of its own";

/// A Rust function nested `levels` deep, each block an `if` with a condition of its own, so the
/// head of each block differs. The `if` of level `n` is at line `n + 1` and column `4 * n + 1`.
fn rust_nested(levels: usize) -> String {
    let mut text = String::from("fn f() {\n");
    for level in 1..=levels {
        writeln!(text, "{}if c{level} {{", "    ".repeat(level)).unwrap();
    }
    writeln!(text, "{}run();", "    ".repeat(levels + 1)).unwrap();
    for level in (1..=levels).rev() {
        writeln!(text, "{}}}", "    ".repeat(level)).unwrap();
    }
    text += "}\n";
    text
}

/// What `proctor check --format concise` prints for `source` at `src/lib.rs` with X2 at
/// `required` and `thresholds` as the text of the `[thresholds]` table.
fn x2_concise_with(thresholds: &str, source: &str) -> Output {
    let repo = Repo::with_config(&format!("{X2_REQUIRED}\n{thresholds}"));
    repo.track("src/lib.rs", source);
    repo.check(&["--format", "concise"])
}

/// The concise line of a finding of X2 at `line` and `column` of `src/lib.rs`.
fn x2_line(line: usize, column: usize, depth: usize, limit: usize) -> String {
    format!(
        "src/lib.rs:{line}:{column}: required X2[{X2_SLUG}] this block takes its function to {depth} levels of nesting, past the limit of {limit}; fix: {X2_FIX}\n"
    )
}

#[test]
fn a_threshold_of_3_flags_a_level_4_block_that_the_default_leaves_alone() {
    let source = rust_nested(4);

    let default = x2_concise_with("", &source);
    let lowered = x2_concise_with("[thresholds]\nno-deep-nesting = 3\n", &source);

    assert_eq!(default.status.code(), Some(0), "{}", stderr(&default));
    assert_eq!(stdout(&default), "");
    assert_eq!(lowered.status.code(), Some(1), "{}", stderr(&lowered));
    assert_eq!(stdout(&lowered), x2_line(5, 17, 4, 3));
}

#[test]
fn a_threshold_of_5_leaves_a_level_5_block_alone_and_a_level_6_block_is_a_finding() {
    let five = rust_nested(5);
    let six = rust_nested(6);

    let default = x2_concise_with("", &five);
    let raised_five = x2_concise_with("[thresholds]\nno-deep-nesting = 5\n", &five);
    let raised_six = x2_concise_with("[thresholds]\nno-deep-nesting = 5\n", &six);

    assert_eq!(default.status.code(), Some(1), "{}", stderr(&default));
    assert_eq!(stdout(&default), x2_line(6, 21, 5, 4));
    assert_eq!(
        raised_five.status.code(),
        Some(0),
        "{}",
        stderr(&raised_five)
    );
    assert_eq!(stdout(&raised_five), "");
    assert_eq!(raised_six.status.code(), Some(1), "{}", stderr(&raised_six));
    assert_eq!(stdout(&raised_six), x2_line(7, 25, 6, 5));
}

#[test]
fn the_x2_threshold_ends_at_both_edges_of_its_range() {
    // 1 is the lowest threshold: a block at level 2 is a finding. 8 is the top: level 9 is.
    let lowest = x2_concise_with("[thresholds]\nno-deep-nesting = 1\n", &rust_nested(2));
    let top_at = x2_concise_with("[thresholds]\nno-deep-nesting = 8\n", &rust_nested(8));
    let top_past = x2_concise_with("[thresholds]\nno-deep-nesting = 8\n", &rust_nested(9));

    assert_eq!(stdout(&lowest), x2_line(3, 9, 2, 1));
    assert_eq!(top_at.status.code(), Some(0), "{}", stderr(&top_at));
    assert_eq!(stdout(&top_at), "");
    assert_eq!(stdout(&top_past), x2_line(10, 37, 9, 8));
}

#[test]
fn a_threshold_counts_the_depth_of_the_region_and_not_the_block_that_it_flags() {
    // At 3, the finding is at level 4, and the region goes down to level 6.
    let output = x2_concise_with("[thresholds]\nno-deep-nesting = 3\n", &rust_nested(6));

    assert_eq!(stdout(&output), x2_line(5, 17, 6, 3));
}

#[test]
fn a_rule_on_trial_counts_by_the_threshold_of_the_repository_too() {
    // X2 joined `complexity` at edition 2, so a repository that reviewed edition 1 has it on trial.
    let repo = Repo::with_config(
        "[packs]\ncomplexity = { level = \"required\", reviewed = 1 }\n\n[thresholds]\nno-deep-nesting = 3\n",
    );
    repo.track("src/lib.rs", &rust_nested(4));

    let output = repo.check(&["--format", "concise", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "src/lib.rs:5:17: report-only X2[no-deep-nesting] this block takes its function to 4 levels of nesting, past the limit of 3; fix: return early, or move the inner part into a function of its own\n"
    );
}

#[test]
fn an_x2_value_that_is_not_a_whole_number_in_the_range_stops_check_and_shows_what_was_found() {
    for (written, shown) in [
        ("0", "0"),
        ("9", "9"),
        ("-1", "-1"),
        ("\"4\"", "\"4\""),
        ("4.5", "4.5"),
    ] {
        assert_stops_with(
            &format!("[thresholds]\nno-deep-nesting = {written}\n"),
            &format!(
                "thresholds.no-deep-nesting: must be a whole number from 1 to 8, the most levels of nesting a function may have; found {shown}"
            ),
        );
    }
}

#[test]
fn explain_gives_the_range_and_where_a_repository_sets_the_x2_threshold() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", X2_SLUG])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains(
            "\nthreshold: 4 by default, from 1 to 8; a repository sets it with thresholds.no-deep-nesting\n"
        ),
        "{}",
        stdout(&output)
    );
}

/// The fingerprints of a `check` of `source` at `src/lib.rs` with X2 on and `thresholds` as the
/// text of the `[thresholds]` table.
fn x2_fingerprints(thresholds: &str, source: &str) -> Vec<String> {
    let repo = Repo::with_config(&format!("{X2_REQUIRED}\n{thresholds}"));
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
fn an_x2_finding_moves_to_the_block_around_it_with_another_fingerprint_when_the_threshold_falls() {
    let source = rust_nested(5);

    let at_default = x2_fingerprints("", &source);
    let lowered = x2_fingerprints("[thresholds]\nno-deep-nesting = 3\n", &source);
    let lowered_again = x2_fingerprints("[thresholds]\nno-deep-nesting = 3\n", &source);

    assert_eq!(at_default.len(), 1);
    assert_eq!(lowered.len(), 1);
    assert_ne!(lowered, at_default);
    // The same threshold gives the same fingerprint, so the difference is the move.
    assert_eq!(lowered_again, lowered);
}

#[test]
fn an_x2_finding_keeps_its_fingerprint_when_a_line_inside_its_body_changes_at_any_threshold() {
    let source = rust_nested(5);
    let changed = source.replace("run();", "run();\n        stop();");

    for thresholds in ["", "[thresholds]\nno-deep-nesting = 3\n"] {
        assert_eq!(
            x2_fingerprints(thresholds, &changed),
            x2_fingerprints(thresholds, &source),
            "{thresholds}"
        );
    }
}
