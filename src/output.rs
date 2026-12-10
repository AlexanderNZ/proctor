//! How findings are written out. Only the `concise` format exists so far
//! (docs/design/check-engine.md, "One finding, four readers").

use std::fmt::Write as _;
use std::time::Duration;

use crate::finding::{Finding, Level};

/// One line per finding, in the order given:
/// `path:line:column: level code[rule] message; fix: fix`.
#[must_use]
pub fn concise(findings: &[Finding<'_>]) -> String {
    let mut text = String::new();
    for finding in findings {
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

/// The one-line summary that ends a check, for stderr:
/// `2 findings (1 required, 1 flagged) in 143 files, 0.21s`.
#[must_use]
pub fn summary(findings: &[Finding<'_>], files: usize, elapsed: Duration) -> String {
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
        "{} ({by_level}) in {}, {:.2}s\n",
        plural(findings.len(), "finding"),
        plural(files, "file"),
        elapsed.as_secs_f64()
    )
}
