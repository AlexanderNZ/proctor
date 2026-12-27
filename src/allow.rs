//! Deliberate exceptions: the reasoned `allow` comment
//! (docs/design/pattern-rules.md, "A deliberate exception, said in code").
//!
//! `// proctor: allow <rule slug>: <reason>`, on the line before a finding or at
//! the end of the line where it starts, suppresses that finding. A comment that
//! cannot suppress anything is a finding of its own.

use crate::check::Source;
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint, Level};
use crate::language::LineComment;
use crate::pattern::first_line_width;
use crate::rules::{AgentWords, REGISTRY, RuleKind, RuleSpec};
use crate::words::{FilledWords, GapError};

/// What the three rules about `allow` comments explain.
const EXPLAIN: &str = "\
An `allow` comment is a deliberate exception, said in code: `// proctor: allow <rule slug>: <reason>`. \
Put it on the line before a finding, or at the end of the line where the finding starts. \
It suppresses the findings of that one rule that start on that line. \
The reason is required, because an exception that nobody argued is a silent one. \
No comment allows every rule at once. \
An allowed finding is still counted in the summary and written to `jsonl` with its reason.
";

// The three rules about `allow` comments are not in `REGISTRY`: a repository
// cannot turn them off, and no comment can allow them.

/// An `allow` comment with no reason allows nothing.
pub const NEEDS_REASON: RuleSpec = RuleSpec {
    id: "allow-needs-reason",
    code: "A1",
    summary: "an `allow` comment gives no reason",
    message: "this `proctor: allow` comment gives no reason, so it allows nothing",
    fix: "write the reason after the rule name: `// proctor: allow <rule>: <reason>`",
    explain: EXPLAIN,
    agent: AgentWords {
        message: "this comment starts with `proctor:` and gives no reason",
        fix: "delete the comment, and fix the code beside it instead",
    },
    membership: None,
    skips_test_code: false,
    role: None,
    kind: RuleKind::Allow,
};

/// An `allow` comment that names no rule that proctor knows allows nothing.
pub const NAMES_UNKNOWN_RULE: RuleSpec = RuleSpec {
    id: "allow-names-unknown-rule",
    code: "A2",
    summary: "an `allow` comment names no rule that proctor knows",
    message: "this `proctor: allow` comment names no rule that proctor knows, so it allows nothing",
    fix: "name one rule by its slug, as in `// proctor: allow no-swallowed-error: <reason>`; no comment can allow every rule",
    explain: EXPLAIN,
    agent: AgentWords {
        message: "this comment starts with `proctor:` and names no rule that proctor knows",
        fix: "delete the comment, and fix the code beside it instead",
    },
    membership: None,
    skips_test_code: false,
    role: None,
    kind: RuleKind::Allow,
};

/// An `allow` comment that covers no finding of its rule is stale.
pub const SUPPRESSES_NOTHING: RuleSpec = RuleSpec {
    id: "allow-suppresses-nothing",
    code: "A3",
    summary: "an `allow` comment covers no finding of the rule it names",
    message: "this `proctor: allow` comment covers no finding of the rule it names",
    fix: "remove the comment, or put it on the line before the finding or at the end of the line where the finding starts",
    explain: EXPLAIN,
    agent: AgentWords {
        message: "this comment starts with `proctor:` and covers no finding",
        fix: "delete the comment",
    },
    membership: None,
    skips_test_code: false,
    role: None,
    kind: RuleKind::Allow,
};

/// The three rules about `allow` comments. `proctor explain` knows them, so the
/// `see:` line of their findings leads somewhere.
pub const RULES: [&RuleSpec; 3] = [&NEEDS_REASON, &NAMES_UNKNOWN_RULE, &SUPPRESSES_NOTHING];

/// What a comment says, when it is an `allow` comment.
#[derive(Debug, PartialEq, Eq)]
struct Allow<'a> {
    /// The rule slug after `allow`. It is empty when the comment names none.
    rule: &'a str,
    /// The text after the `:` that follows the slug. It is empty when there is none.
    reason: &'a str,
}

/// Read `// proctor: allow <rule>: <reason>` from the text of a line comment.
/// `None` when the comment is not an `allow` comment. Doc comments (`///`) are not.
fn parse(comment: &str) -> Option<Allow<'_>> {
    let body = comment.strip_prefix("//")?.trim_start();
    let body = body.strip_prefix("proctor:")?.trim_start();
    let body = body.strip_prefix("allow")?;
    // `allow` is a whole word: `allowed` and `allow-all` are other words.
    if !(body.is_empty() || body.starts_with(char::is_whitespace) || body.starts_with(':')) {
        return None;
    }
    let body = body.trim_start();
    let slug_end = body
        .find(|c: char| c == ':' || c.is_whitespace())
        .unwrap_or(body.len());
    let (rule, rest) = body.split_at(slug_end);
    let reason = rest
        .trim_start()
        .strip_prefix(':')
        .map_or("", |reason| reason.trim());
    Some(Allow { rule, reason })
}

/// The line that an `allow` comment covers: the line after a comment that stands
/// on its own line, and the line of a comment that follows code.
fn covered_line(comment: &LineComment) -> usize {
    if comment.on_its_own_line {
        comment.line + 1
    } else {
        comment.line
    }
}

/// Apply the `allow` comments of `sources` to `findings`: mark each finding
/// that a comment covers as allowed, and add a finding for each comment that
/// cannot suppress anything.
///
/// No comment is read when no rule runs: a repository that runs no rule is not
/// affected by proctor. A rule runs when its level is not `off`, whether a `[rules]`
/// line or a pack gives the level (docs/design/packs.md, "What a pack is"). A comment
/// that names a rule that does not run suppresses nothing, so it is a finding like any
/// other stale comment.
///
/// # Errors
///
/// A [`GapError`] when the words of one of the three rules about `allow` comments name a
/// gap, which those findings do not fill.
pub fn apply<'a>(
    sources: &'a [Source],
    enabled: &[EnabledRule],
    mut findings: Vec<Finding<'a>>,
) -> Result<Vec<Finding<'a>>, GapError> {
    if enabled.is_empty() {
        return Ok(findings);
    }
    for source in sources {
        // Most files hold no such text: skip the parse that reads their comments.
        if !source.text.contains("proctor:") {
            continue;
        }
        for comment in source.language.line_comments(&source.text) {
            let Some(allow) = parse(&comment.text) else {
                continue;
            };
            let own = |rule: &'static RuleSpec| -> Result<Finding<'a>, GapError> {
                Ok(Finding {
                    rule,
                    words: FilledWords::fill(rule, &[])?,
                    level: Level::Required,
                    path: &source.path,
                    line: comment.line,
                    column: comment.column,
                    width: first_line_width(&comment.text),
                    line_text: source.line(comment.line),
                    fingerprint: Fingerprint::of(
                        rule.id,
                        &source.path,
                        comment.function.as_deref(),
                        &comment.text,
                    ),
                    allow_reason: None,
                })
            };
            let Some(rule) = REGISTRY.iter().find(|rule| rule.id == allow.rule) else {
                findings.push(own(&NAMES_UNKNOWN_RULE)?);
                continue;
            };
            if allow.reason.is_empty() {
                findings.push(own(&NEEDS_REASON)?);
                continue;
            }
            let covered = covered_line(&comment);
            let mut suppressed_any = false;
            for finding in findings.iter_mut().filter(|finding| {
                finding.path == source.path && finding.rule.id == rule.id && finding.line == covered
            }) {
                suppressed_any = true;
                // Two comments can cover one finding: the first one gives the reason.
                if finding.allow_reason.is_none() {
                    finding.allow_reason = Some(allow.reason.to_owned());
                }
            }
            if !suppressed_any {
                findings.push(own(&SUPPRESSES_NOTHING)?);
            }
        }
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the parts of an `allow` comment, which the
    //! built binary shows only through whether a finding is suppressed.

    use super::*;

    fn allow<'a>(rule: &'a str, reason: &'a str) -> Allow<'a> {
        Allow { rule, reason }
    }

    #[test]
    fn a_comment_gives_its_rule_and_its_reason() {
        assert_eq!(
            parse("// proctor: allow no-swallowed-error: a missing entry is normal"),
            Some(allow("no-swallowed-error", "a missing entry is normal"))
        );
    }

    #[test]
    fn white_space_around_the_parts_is_not_part_of_them() {
        assert_eq!(
            parse("//proctor:   allow   some-rule   :   a reason: with a colon   "),
            Some(allow("some-rule", "a reason: with a colon"))
        );
    }

    #[test]
    fn a_comment_with_no_colon_or_an_empty_reason_has_an_empty_reason() {
        assert_eq!(
            parse("// proctor: allow some-rule"),
            Some(allow("some-rule", ""))
        );
        assert_eq!(
            parse("// proctor: allow some-rule:"),
            Some(allow("some-rule", ""))
        );
        assert_eq!(
            parse("// proctor: allow some-rule because"),
            Some(allow("some-rule", ""))
        );
    }

    #[test]
    fn a_comment_that_names_no_rule_has_an_empty_rule() {
        assert_eq!(parse("// proctor: allow"), Some(allow("", "")));
        assert_eq!(
            parse("// proctor: allow: because"),
            Some(allow("", "because"))
        );
    }

    #[test]
    fn a_comment_that_is_not_an_allow_comment_is_not_read() {
        for text in [
            "// proctor: expect",
            "// proctor: allowed some-rule: x",
            "// proctor: allow-all: x",
            "/// proctor: allow some-rule: x",
            "//! proctor: allow some-rule: x",
            "// see proctor: allow some-rule: x",
            "// allow some-rule: x",
            "# proctor: allow some-rule: x",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}
