//! The neutrality check: proctor is a public tool, so no committable text file
//! may hold a personal term (a person's name, a home path, a machine or a
//! private project name).
//!
//! The denylist is private, so it is never in this repository. A maintainer
//! points `PROCTOR_NEUTRALITY_DENYLIST` at a file with one term per line; a
//! line that starts with `#` is a comment. Each term matches case-insensitively
//! as a substring. Without the variable the test scans nothing and says so.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn denylist() -> Option<Vec<String>> {
    let path = std::env::var_os("PROCTOR_NEUTRALITY_DENYLIST")?;
    let text = fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read the denylist {}: {error}",
            Path::new(&path).display()
        )
    });
    let terms: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_lowercase)
        .collect();
    assert!(!terms.is_empty(), "the denylist holds no term");
    Some(terms)
}

/// Every file git would commit: tracked files, and untracked files that
/// `.gitignore` does not exclude, so a new file is scanned before `git add`.
fn committable_files(root: &Path) -> Vec<PathBuf> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(output.status.success(), "git ls-files failed");
    String::from_utf8(output.stdout)
        .unwrap()
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(|name| root.join(name))
        .filter(|path| path.is_file())
        .collect()
}

#[test]
fn no_file_holds_a_denylisted_term() {
    let Some(terms) = denylist() else {
        eprintln!("neutrality check skipped: PROCTOR_NEUTRALITY_DENYLIST is not set");
        return;
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));

    let mut findings = Vec::new();
    for file in committable_files(root) {
        let Ok(text) = fs::read_to_string(&file) else {
            continue; // not UTF-8 text
        };
        let text = text.to_lowercase();
        for (number, line) in text.lines().enumerate() {
            for term in terms.iter().filter(|term| line.contains(term.as_str())) {
                // The term itself stays out of the message: the denylist is private.
                findings.push(format!(
                    "{}:{}: holds a denylisted term ({} characters)",
                    file.strip_prefix(root).unwrap().display(),
                    number + 1,
                    term.len()
                ));
            }
        }
    }
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}
