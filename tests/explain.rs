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
    assert_eq!(String::from_utf8(output.stdout).unwrap(), saved);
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
        assert!(text.contains("proctor: allow"), "{slug}: {text}");
    }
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
