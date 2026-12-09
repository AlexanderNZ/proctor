//! Black-box tests of the command line: run the built binary, read its output.

use assert_cmd::Command;

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; allow-unwrap-in-tests covers #[test] functions only"
)]
fn proctor() -> Command {
    Command::cargo_bin("proctor").unwrap()
}

#[test]
fn version_prints_the_package_version_on_stdout() {
    let output = proctor().arg("--version").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("proctor {}\n", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn help_prints_usage_on_stdout_and_exits_0() {
    let output = proctor().arg("--help").output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .contains("Usage: proctor")
    );
}

#[test]
fn no_arguments_prints_help_on_stderr_and_exits_2() {
    let output = proctor().output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Usage: proctor")
    );
}

#[test]
fn an_unknown_argument_is_a_usage_error_with_exit_2() {
    let output = proctor().arg("--no-such-flag").output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("--no-such-flag")
    );
}
