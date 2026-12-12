//! How findings are written out: the five formats of docs/design/check-engine.md,
//! "One finding, four readers". `full`, `concise` and `jsonl` are in this file;
//! `agent` and `sarif` each have a file.

mod agent;
mod sarif;

use std::fmt::Write as _;
use std::time::Duration;

use annotate_snippets::renderer::DecorStyle;
use annotate_snippets::{AnnotationKind, Group, Level as Severity, Renderer, Snippet};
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
    /// Like a compiler error: the code with the problem underlined, the fix and
    /// a pointer to `proctor explain`. For a person at a terminal.
    Full,
    /// One line per finding, for logs and scripts.
    Concise,
    /// One JSON object per line, for other tools and the findings log.
    Jsonl,
    /// Short plain text for a coding agent inside a hook. It never says how to
    /// switch a rule off or allow a finding, and it leaves report-only
    /// findings out.
    Agent,
    /// SARIF 2.1.0, for GitHub code scanning and other tools that read it.
    Sarif,
}

impl Format {
    /// The format that `check` uses when the command line names none: `full`
    /// for a person at a terminal, and `concise` for a pipe or a file.
    #[must_use]
    // proctor: allow no-flag-argument: the caller passes the answer of a terminal check, never a literal, so the boolean is data
    pub fn default_for(stdout_is_terminal: bool) -> Self {
        if stdout_is_terminal {
            Self::Full
        } else {
            Self::Concise
        }
    }
}

/// The findings in the order given, in `format`. The `full` format holds ANSI
/// colour codes: the caller writes it through a stream that strips them when the
/// output is not a terminal, or when colour is off.
#[must_use]
pub fn render(format: Format, findings: &[Finding<'_>]) -> String {
    match format {
        Format::Full => full(findings),
        Format::Concise => concise(findings),
        Format::Jsonl => jsonl(findings),
        Format::Agent => agent::agent(findings),
        Format::Sarif => sarif::sarif(findings),
    }
}

/// One block per finding, in the order given, each followed by a blank line:
///
/// ```text
/// error[R1]: the error is dropped, not handled
///  --> src/lib.rs:2:5
///   |
/// 2 |     if let Err(_) = r {}
///   |     ^^^^^^^^^^^^^^^^^^^^
///   |
/// help: handle the error, pass it to the caller, or say in code why it's safe to ignore
/// see: proctor explain no-swallowed-error
/// ```
///
/// A required finding is an `error`, a flagged one a `warning`, and a
/// report-only one `report-only`. An allowed finding has no block.
fn full(findings: &[Finding<'_>]) -> String {
    let renderer = Renderer::styled().decor_style(DecorStyle::Ascii);
    let mut text = String::new();
    for finding in findings.iter().filter(|finding| !finding.is_allowed()) {
        let rule = finding.rule;
        let severity = match finding.level {
            Level::Required => Severity::ERROR,
            Level::Flagged => Severity::WARNING,
            Level::ReportOnly => Severity::NOTE.with_name(finding.level.word()),
        };
        let (start, end) = underline(finding);
        let report = [
            severity.primary_title(rule.message).id(rule.code).element(
                Snippet::source(finding.line_text)
                    .line_start(finding.line)
                    .path(finding.path)
                    .annotation(AnnotationKind::Primary.span(start..end)),
            ),
            Group::with_title(Severity::HELP.secondary_title(rule.fix)),
            Group::with_title(
                Severity::NOTE
                    .with_name("see")
                    .secondary_title(format!("proctor explain {}", rule.id)),
            ),
        ];
        text.push_str(&renderer.render(&report));
        text.push_str(
            "

",
        );
    }
    text
}

/// The bytes of `finding.line_text` to underline: from its column, for its
/// width, and no further than the end of the line.
fn underline(finding: &Finding<'_>) -> (usize, usize) {
    let line = finding.line_text;
    let byte_of = |character: usize| {
        line.char_indices()
            .nth(character)
            .map_or(line.len(), |(byte, _)| byte)
    };
    let start = byte_of(finding.column.saturating_sub(1));
    let end = byte_of(finding.column.saturating_sub(1) + finding.width);
    (start, end.max(start))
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

#[cfg(test)]
mod tests {
    //! A unit test of a pure function: the default format depends on whether stdout is a
    //! terminal, which a test of the built binary cannot make without a pseudo-terminal.

    use super::*;

    #[test]
    fn the_default_format_is_full_at_a_terminal_and_concise_when_piped() {
        assert_eq!(Format::default_for(true), Format::Full);
        assert_eq!(Format::default_for(false), Format::Concise);
    }
}
