//! The `sarif` format: a SARIF 2.1.0 log, which GitHub code scanning and other
//! tools read (docs/design/check-engine.md, "One finding, four readers").
//!
//! The help of each rule is its explanation, the same text that
//! `proctor explain` prints, so there is one explanation per rule.

use std::fmt::Write as _;

use serde_json::{Value, json};

use crate::finding::{Finding, Level};
use crate::rules::{self, RuleSpec};

/// Where the SARIF 2.1.0 schema is published.
const SCHEMA_URI: &str = "https://json.schemastore.org/sarif-2.1.0.json";
/// The name that a result's `partialFingerprints` gives the fingerprint of a
/// finding. The `/v1` says which way the fingerprint is worked out.
const FINGERPRINT_KEY: &str = "proctorFingerprint/v1";

/// A SARIF log with one run, in the order of findings given: the rules that
/// proctor knows, then one result for each finding, an allowed one with its
/// suppression. The text is indented and ends with a line break.
pub(super) fn sarif(findings: &[Finding<'_>]) -> String {
    let log = json!({
        "$schema": SCHEMA_URI,
        "version": "2.1.0",
        "runs": [{
            "tool": {
                "driver": {
                    "name": "proctor",
                    "version": env!("CARGO_PKG_VERSION"),
                    "informationUri": env!("CARGO_PKG_REPOSITORY"),
                    "rules": rules::known().map(descriptor).collect::<Vec<_>>(),
                }
            },
            // Columns count characters, as `Finding::column` does.
            "columnKind": "unicodeCodePoints",
            "results": findings.iter().map(result).collect::<Vec<_>>(),
        }],
    });
    #[expect(
        clippy::expect_used,
        reason = "a JSON value with text keys always serializes"
    )]
    let mut text = serde_json::to_string_pretty(&log).expect("a SARIF log serializes to JSON");
    text.push('\n');
    text
}

/// The entry of one rule in the list of rules of the tool. Its `help` is the
/// explanation of the rule, as `proctor explain` prints it, in both forms that
/// SARIF has: plain text and Markdown. The explanation is Markdown, so both hold
/// the same text.
fn descriptor(rule: &RuleSpec) -> Value {
    let help = crate::explain::text(rule);
    json!({
        "id": rule.id,
        "shortDescription": { "text": rule.summary },
        "help": { "text": help, "markdown": help },
    })
}

/// One finding as a SARIF result.
fn result(finding: &Finding<'_>) -> Value {
    let rule = finding.rule;
    let level = match finding.level {
        Level::Required => "error",
        Level::Flagged => "warning",
        Level::ReportOnly => "note",
    };
    let mut result = json!({
        "ruleId": rule.id,
        "level": level,
        "message": { "text": format!("{}; fix: {}", finding.words.message(), finding.words.fix()) },
        "locations": [{
            "physicalLocation": {
                "artifactLocation": { "uri": uri(finding.path), "uriBaseId": "%SRCROOT%" },
                "region": {
                    "startLine": finding.line,
                    "startColumn": finding.column,
                    "endLine": finding.line,
                    // SARIF's end column is the one after the last character covered.
                    "endColumn": finding.column + finding.width,
                },
            }
        }],
        "partialFingerprints": { FINGERPRINT_KEY: finding.fingerprint.as_str() },
    });
    if let Some(reason) = &finding.allow_reason {
        result["suppressions"] = json!([{ "kind": "inSource", "justification": reason }]);
    }
    result
}

/// A repository path as a relative URI reference: every byte except letters,
/// digits, `-`, `.`, `_`, `~` and the `/` between folders is written as `%XX`.
fn uri(path: &str) -> String {
    let mut uri = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}
