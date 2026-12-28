//! Black-box tests of `proctor explain` (docs/design/check-engine.md, "Explaining a rule").

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::Path;

use assert_cmd::Command;

fn explain(slug: &str) -> std::process::Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", slug])
        .output()
        .unwrap()
}

/// The languages of a pattern rule with a pattern in each supported language, as the facts
/// line names them (docs/design/language-rules.md, "The policy").
const EVERY_LANGUAGE: &str = "Rust, Java, TypeScript, TSX, C#";

/// The facts line that `explain` prints above the explanation of a pattern rule in the pack
/// `core` at edition 1, with `languages` at its end (docs/design/packs.md, "What a pack is";
/// docs/design/language-rules.md, "The policy"). The words are the spec, not read from the
/// registry.
fn core_line(level: &str, languages: &str) -> String {
    format!("pack: core (edition 1); recommended level: {level}; languages: {languages}\n\n")
}

/// The facts line and the threshold line that `explain` prints above the explanation of a
/// measure rule in the pack `complexity` at `edition`, with its default threshold `threshold`
/// (docs/design/size-limits.md, "The `complexity` pack"): the range, from 1 to twice the default,
/// and where a repository sets it, in the rule `slug`. The words are the spec, not read from the
/// registry.
fn complexity_line(edition: u32, slug: &str, threshold: u32, top: u32) -> String {
    format!(
        "pack: complexity (edition {edition}); recommended level: flagged; languages: {EVERY_LANGUAGE}\nthreshold: {threshold} by default, from 1 to {top}; a repository sets it with thresholds.{slug}\n\n"
    )
}

/// The registry is the one place for the recommended level (docs/design/packs.md): the facts
/// line states it, and the prose of the explanation does not.
fn assert_level_is_stated_only_in_the_facts_line(text: &str) {
    let mentions = text.to_lowercase().matches("recommended level").count();
    assert_eq!(mentions, 1, "{text}");
}

#[test]
fn explain_prints_the_explanation_of_r1_on_stdout_and_exits_0() {
    let output = explain("no-swallowed-error");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    // The one explanation of the rule is its file; the command prints it whole.
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_swallowed_error/explain.md"),
    )
    .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("{}{saved}", core_line("required", EVERY_LANGUAGE))
    );
}

#[test]
fn explain_prints_the_explanation_of_f7_with_its_level_and_what_it_misses() {
    let output = explain("no-sleep-to-wait");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_sleep_to_wait/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        format!("{}{saved}", core_line("flagged", EVERY_LANGUAGE))
    );
    assert!(text.contains("\n# no-sleep-to-wait (F7)\n"), "{text}");
    assert_level_is_stated_only_in_the_facts_line(&text);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn explain_prints_the_explanation_of_r7a_with_its_level_its_false_alarms_and_what_it_misses() {
    let output = explain("no-endless-loop");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_endless_loop/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        format!("{}{saved}", core_line("flagged", EVERY_LANGUAGE))
    );
    assert!(text.contains("\n# no-endless-loop (R7a)\n"), "{text}");
    assert_level_is_stated_only_in_the_facts_line(&text);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn explain_prints_the_explanation_of_r7b_with_its_level_its_false_alarms_and_what_it_misses() {
    let output = explain("no-call-without-timeout");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_call_without_timeout/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    // R7b has no C# pattern (its explanation says why), so the facts line leaves C# out.
    assert_eq!(
        text,
        format!(
            "{}{saved}",
            core_line("required", "Rust, Java, TypeScript, TSX")
        )
    );
    assert!(
        text.contains("\n# no-call-without-timeout (R7b)\n"),
        "{text}"
    );
    assert_level_is_stated_only_in_the_facts_line(&text);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn explain_prints_the_explanation_of_f2_with_its_level_its_false_alarms_and_what_it_misses() {
    let output = explain("no-flag-argument");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_flag_argument/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        format!("{}{saved}", core_line("flagged", EVERY_LANGUAGE))
    );
    assert!(text.contains("\n# no-flag-argument (F2)\n"), "{text}");
    assert_level_is_stated_only_in_the_facts_line(&text);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn explain_prints_the_explanation_of_x1_under_its_facts_line_and_its_threshold_line() {
    let output = explain("no-long-parameter-list");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_long_parameter_list/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        format!(
            "{}{saved}",
            complexity_line(1, "no-long-parameter-list", 7, 14)
        )
    );
    assert!(text.contains("\n# no-long-parameter-list (X1)\n"), "{text}");
    assert_level_is_stated_only_in_the_facts_line(&text);
}

#[test]
fn explain_prints_the_explanation_of_x2_under_its_facts_line_and_its_threshold_line() {
    let output = explain("no-deep-nesting");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let saved = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules/no_deep_nesting/explain.md"),
    )
    .unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        text,
        format!("{}{saved}", complexity_line(2, "no-deep-nesting", 4, 8))
    );
    assert!(text.contains("\n# no-deep-nesting (X2)\n"), "{text}");
    assert_level_is_stated_only_in_the_facts_line(&text);
}

#[test]
fn explain_knows_the_rules_about_allow_comments_that_a_finding_points_to() {
    for slug in [
        "allow-needs-reason",
        "allow-names-unknown-rule",
        "allow-suppresses-nothing",
    ] {
        let output = explain(slug);

        assert_eq!(output.status.code(), Some(0), "{slug}");
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(
            text.starts_with("always on, in no pack\n\n"),
            "{slug}: {text}"
        );
        assert!(text.contains("proctor: allow"), "{slug}: {text}");
        assert!(!text.contains("recommended level"), "{slug}: {text}");
    }
}

#[test]
fn the_prose_of_r1_does_not_state_a_recommended_level_either() {
    assert_level_is_stated_only_in_the_facts_line(
        &String::from_utf8(explain("no-swallowed-error").stdout).unwrap(),
    );
}

#[test]
fn explain_prints_the_pack_core_with_its_purpose_its_needs_its_edition_and_each_rule() {
    let output = explain("core");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "\
core (edition 19): any code in a supported language
  needs: nothing

rules:
  R1 no-swallowed-error: recommended level required, edition 1; languages: Rust, Java, TypeScript, TSX, C#
  F7 no-sleep-to-wait: recommended level flagged, edition 1; languages: Rust, Java, TypeScript, TSX, C#
  R7a no-endless-loop: recommended level flagged, edition 1; languages: Rust, Java, TypeScript, TSX, C#
  F2 no-flag-argument: recommended level flagged, edition 1; languages: Rust, Java, TypeScript, TSX, C#
  R7b no-call-without-timeout: recommended level required, edition 1; languages: Rust, Java, TypeScript, TSX
  C1 no-catch-all: recommended level report-only, edition 2; languages: Java, TypeScript, TSX, C#
  C2 no-wait-outside-loop: recommended level required, edition 3; languages: Java
  C3 no-unsafe-double-checked-locking: recommended level required, edition 4; languages: Java
  C4 no-interrupt-swallow: recommended level required, edition 5; languages: Java
  C5 no-lock-without-finally-unlock: recommended level required, edition 6; languages: Java
  C6 no-equals-without-hashcode: recommended level required, edition 7; languages: Java
  C7 no-async-void: recommended level required, edition 8; languages: C#
  C8 no-lock-on-public-object: recommended level required, edition 9; languages: C#
  C9 no-throw-ex: recommended level required, edition 10; languages: C#
  C10 no-throw-in-dispose-or-finalizer: recommended level required, edition 11; languages: C#
  C11 no-object-wrapper-types: recommended level required, edition 12; languages: TypeScript, TSX
  C12 no-any-return-type: recommended level required, edition 13; languages: TypeScript, TSX
  C13 no-object-literal-assertion: recommended level report-only, edition 14; languages: TypeScript, TSX
  C14 no-unsafe-without-safety-comment: recommended level required, edition 15; languages: Rust
  C15 no-hardcoded-secret: recommended level required, edition 16; languages: Rust, Java, TypeScript, TSX, C#
  C16 no-return-null-collection: recommended level required, edition 17; languages: Java, TypeScript, TSX, C#
  C17 no-float-literal-equality: recommended level flagged, edition 18; languages: Rust, Java, TypeScript, TSX, C#
  C18 no-assertion-side-effects: recommended level required, edition 19; languages: Java, C#
"
    );
}

#[test]
fn an_unknown_name_lists_the_rules_and_the_packs() {
    let output = explain("no-such-pack");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("no-such-pack"), "{message}");
    assert!(message.contains("the known packs are: core"), "{message}");
    assert!(message.contains("no-swallowed-error"), "{message}");
}

#[test]
fn an_unknown_slug_exits_2_and_lists_the_known_slugs_on_stderr() {
    let output = explain("no-such-rule");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(message.contains("no-such-rule"), "{message}");
    for known in [
        "no-swallowed-error",
        "no-sleep-to-wait",
        "no-endless-loop",
        "no-flag-argument",
        "no-call-without-timeout",
        "allow-needs-reason",
        "allow-names-unknown-rule",
        "allow-suppresses-nothing",
    ] {
        assert!(message.contains(known), "{known} missing from: {message}");
    }
}

#[test]
fn explain_without_a_slug_is_a_usage_error_with_exit_2() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("explain")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
}

/// The summary and the fix of R1 are in two places that a reader sees: the findings
/// (`--format sarif` holds the summary of each rule, and the fix of each finding) and the
/// explanation. They must say the same.
#[test]
fn the_explanation_of_r1_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-swallowed-error",
        "fn f(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n",
    );
}

#[test]
fn the_explanation_of_f7_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-sleep-to-wait",
        "fn f() {\n    std::thread::sleep(d);\n}\n",
    );
}

#[test]
fn the_explanation_of_r7a_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-endless-loop",
        "fn f() {\n    loop {\n        poll();\n    }\n}\n",
    );
}

#[test]
fn the_explanation_of_f2_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-flag-argument",
        "pub fn f(flag: bool) {\n    if flag {\n        a();\n    } else {\n        b();\n    }\n}\n",
    );
}

#[test]
fn the_explanation_of_r7b_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-call-without-timeout",
        "fn g() -> reqwest::Client {\n    reqwest::Client::new()\n}\n",
    );
}

#[test]
fn the_explanation_of_x2_repeats_its_summary_and_its_fix_word_for_word() {
    let five = "fn f(a: bool) {\n    if a {\n        if a {\n            if a {\n                if a {\n                    if a {}\n                }\n            }\n        }\n    }\n}\n";
    assert_explanation_repeats_summary_and_fix("no-deep-nesting", five);
}

#[test]
fn the_explanation_of_x1_repeats_its_summary_and_its_fix_word_for_word() {
    assert_explanation_repeats_summary_and_fix(
        "no-long-parameter-list",
        "fn f(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}\n",
    );
}

/// Turn `slug` on in a throwaway repository with one Rust file, `source`, that the rule flags
/// once. Then compare the SARIF summary and fix of the rule with its explanation.
fn assert_explanation_repeats_summary_and_fix(slug: &str, source: &str) {
    let repo = assert_fs::TempDir::new().unwrap();
    let git = |args: &[&str]| {
        let output = std::process::Command::new("git")
            .args(args)
            .current_dir(repo.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    };
    git(&["init", "--quiet"]);
    fs::create_dir_all(repo.path().join(".proctor")).unwrap();
    fs::write(
        repo.path().join(".proctor/config.toml"),
        format!("[rules]\n{slug} = \"required\"\n"),
    )
    .unwrap();
    fs::write(repo.path().join("lib.rs"), source).unwrap();
    git(&["add", "."]);
    let sarif = Command::cargo_bin("proctor")
        .unwrap()
        .args(["check", "--format", "sarif"])
        .current_dir(repo.path())
        .env("XDG_STATE_HOME", repo.path().join("state"))
        .output()
        .unwrap();
    let log: serde_json::Value = serde_json::from_slice(&sarif.stdout).unwrap();
    let run = &log["runs"][0];
    let rule = run["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == slug)
        .unwrap();
    let summary = rule["shortDescription"]["text"].as_str().unwrap();
    let message = run["results"][0]["message"]["text"].as_str().unwrap();
    let fix = message.split_once("; fix: ").unwrap().1;

    let text = String::from_utf8(explain(slug).stdout).unwrap();
    // The facts line and a blank line come first (docs/design/packs.md).
    let text = text.split_once("\n\n").unwrap().1;

    // The summary is the line after the title.
    let summary_line = text.lines().nth(2).unwrap();
    assert_eq!(summary_line, format!("{}.", capitalised(summary)));
    // The fix is the last section.
    let section = text.rsplit_once("## The fix\n\n").unwrap().1;
    assert_eq!(section, format!("{}.\n", capitalised(fix)));
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    let first = chars.next().unwrap();
    first.to_uppercase().chain(chars).collect()
}
