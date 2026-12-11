//! How findings are written out. The `concise` and `jsonl` formats exist so far
//! (docs/design/check-engine.md, "One finding, four readers").

use std::fmt::Write as _;
use std::time::Duration;

use clap::ValueEnum;
use serde::Serialize;

use crate::finding::{Finding, Level};

/// The version of the `jsonl` schema. The schema only ever grows: a new field
/// keeps the version, and a change that removes or renames a field changes it.
const SCHEMA: &str = "proctor.finding/1";

/// How `check` writes its findings. The list is closed: `render` matches it in
/// full, so a new format is a compile error until it is handled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// One line per finding, for logs and scripts.
    Concise,
    /// One JSON object per line, for other tools and the findings log.
    Jsonl,
}

/// The findings in the order given, in `format`.
#[must_use]
pub fn render(format: Format, findings: &[Finding<'_>]) -> String {
    match format {
        Format::Concise => concise(findings),
        Format::Jsonl => jsonl(findings),
    }
}

/// One line per finding, in the order given:
/// `path:line:column: level code[rule] message; fix: fix`. An allowed finding
/// has no line: the summary counts it, and `jsonl` writes it.
fn concise(findings: &[Finding<'_>]) -> String {
    let mut text = String::new();
    for finding in findings.iter().filter(|finding| !finding.is_allowed()) {
        let rule = finding.rule;
        // Writing to a String cannot fail.
        let _ = writeln!(
            text,
            "{}:{}:{}: {} {}[{}] {}; fix: {}",
            finding.path,
            finding.line,
            finding.column,
            finding.level.word(),
            rule.code,
            rule.id,
            rule.message,
            rule.fix
        );
    }
    text
}

/// One JSON object per line (`proctor.finding/1`), in the order given. The
/// findings log holds these same lines.
#[must_use]
pub fn jsonl(findings: &[Finding<'_>]) -> String {
    let mut text = String::new();
    for finding in findings {
        let line = JsonFinding {
            schema: SCHEMA,
            rule: finding.rule.id,
            code: finding.rule.code,
            level: finding.level.word(),
            path: finding.path,
            line: finding.line,
            column: finding.column,
            message: finding.rule.message,
            fix: finding.rule.fix,
            fingerprint: finding.fingerprint.as_str(),
            allowed: finding.is_allowed(),
            reason: finding.allow_reason.as_deref(),
        };
        text.push_str(&json_line(&line));
        text.push('\n');
    }
    text
}

fn json_line(finding: &JsonFinding<'_>) -> String {
    #[expect(
        clippy::expect_used,
        reason = "a struct of text and numbers always serializes"
    )]
    serde_json::to_string(finding).expect("a finding serializes to JSON")
}

/// The fields of a `proctor.finding/1` line, in the order they are written.
/// `allowed` and `reason` are written only for an allowed finding.
#[derive(Serialize)]
struct JsonFinding<'a> {
    schema: &'static str,
    rule: &'a str,
    code: &'a str,
    level: &'a str,
    path: &'a str,
    line: usize,
    column: usize,
    message: &'a str,
    fix: &'a str,
    fingerprint: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    allowed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    reason: Option<&'a str>,
}

/// The one-line summary that ends a check, for stderr:
/// `2 findings (1 required, 1 flagged, 0 report-only) in 143 files, 3 allowed, 0.21s`.
/// The findings that an `allow` comment covers are counted apart, as `allowed`.
#[must_use]
pub fn summary(findings: &[Finding<'_>], files: usize, elapsed: Duration) -> String {
    let (allowed, findings): (Vec<&Finding<'_>>, Vec<&Finding<'_>>) =
        findings.iter().partition(|finding| finding.is_allowed());
    let count = |level: Level| findings.iter().filter(|f| f.level == level).count();
    let plural = |number: usize, word: &str| {
        if number == 1 {
            format!("{number} {word}")
        } else {
            format!("{number} {word}s")
        }
    };
    let by_level = Level::ALL
        .map(|level| format!("{} {}", count(level), level.word()))
        .join(", ");
    format!(
        "{} ({by_level}) in {}, {} allowed, {:.2}s\n",
        plural(findings.len(), "finding"),
        plural(files, "file"),
        allowed.len(),
        elapsed.as_secs_f64()
    )
}
