//! A finding: one place where one rule is broken
//! (docs/design/check-engine.md, "For the implementer").

use crate::hash::sha256_hex;
use crate::rules::RuleSpec;
use crate::words::FilledWords;

/// How much a repository cares about a rule that is on. A rule that is `off`
/// never runs, so it has no level here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// A finding fails the check.
    Required,
    /// A finding is printed. It fails the check only with `--strict`.
    Flagged,
    /// A finding is written to the findings log and never fails the check. It
    /// is printed only with `--include-report-only`.
    ReportOnly,
}

impl Level {
    /// Every level, in the order that messages list them.
    pub const ALL: [Self; 3] = [Self::Required, Self::Flagged, Self::ReportOnly];

    /// The word of the level in the configuration and in the output. This is
    /// the one place that spells the words.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Flagged => "flagged",
            Self::ReportOnly => "report-only",
        }
    }

    /// True when a finding of this level fails the check: `Required` always,
    /// `Flagged` with `--strict`, and `ReportOnly` never.
    #[must_use]
    pub fn fails_the_check(self, strict: bool) -> bool {
        match self {
            Self::Required => true,
            Self::Flagged => strict,
            Self::ReportOnly => false,
        }
    }

    /// The less severe of two levels: `required`, then `flagged`, then `report-only`.
    #[must_use]
    pub fn lower(self, other: Self) -> Self {
        let severity = |level: Self| match level {
            Self::Required => 2,
            Self::Flagged => 1,
            Self::ReportOnly => 0,
        };
        std::cmp::min_by_key(self, other, |level| severity(*level))
    }

    /// The level that `word` names, or `None` when it names none.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.word() == word)
    }
}

/// One place where one rule is broken. The rule holds the words of the
/// finding, so the words are in one place. When the words name gaps, the
/// finding holds the words with its values in the gaps.
#[derive(Debug, Clone)]
pub struct Finding<'a> {
    pub rule: &'a RuleSpec,
    pub level: Level,
    /// The words of the rule with the gaps filled for this finding. Every
    /// output format prints these, never the words of the rule. The
    /// fingerprint does not use them.
    pub words: FilledWords,
    /// The file, from the top of the repository, with `/` between folders.
    pub path: &'a str,
    /// The line, counted from 1.
    pub line: usize,
    /// The column, counted from 1 in characters.
    pub column: usize,
    /// How many characters of its first line the finding covers, for the `full`
    /// format to underline. At least 1.
    pub width: usize,
    /// The text of the line where the finding starts, without its line break,
    /// for the `full` format to show.
    pub line_text: &'a str,
    /// The id of the finding across edits.
    pub fingerprint: Fingerprint,
    /// The reason of the `allow` comment that covers the finding, or `None`
    /// when no comment covers it (docs/design/pattern-rules.md, "A deliberate
    /// exception, said in code"). An allowed finding is counted and written to
    /// `jsonl`, and it never fails the check.
    pub allow_reason: Option<String>,
}

impl Finding<'_> {
    /// True when an `allow` comment covers the finding.
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        self.allow_reason.is_some()
    }
}

/// The id of a finding that survives the code moving around: a SHA-256 of the
/// rule, the file, the name of the enclosing function and the offending code
/// with its whitespace squashed (docs/design/check-engine.md). Two findings of
/// one rule that have the same code in the same function of the same file have
/// the same fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fingerprint(String);

impl Fingerprint {
    /// The fingerprint of a finding of the rule `rule_id` in `path`. `function`
    /// is the name of the function around the finding, or `None` when no
    /// function surrounds it. `code` is the text of the offending code.
    #[must_use]
    pub fn of(rule_id: &str, path: &str, function: Option<&str>, code: &str) -> Self {
        Self::of_parts(rule_id, path, function, code, None)
    }

    /// As [`Self::of`], for a finding of an import that leads to several layers, one of which
    /// is `layer` (docs/design/java-imports.md, "Where a wildcard counts"). The name of `layer`
    /// is a part of the fingerprint, so two findings of one import differ. `layer` is `None`
    /// for the files that are in no layer, and that part is empty.
    #[must_use]
    pub fn of_toward(
        rule_id: &str,
        path: &str,
        function: Option<&str>,
        code: &str,
        layer: Option<&str>,
    ) -> Self {
        Self::of_parts(
            rule_id,
            path,
            function,
            code,
            Some(layer.unwrap_or_default()),
        )
    }

    fn of_parts(
        rule_id: &str,
        path: &str,
        function: Option<&str>,
        code: &str,
        layer: Option<&str>,
    ) -> Self {
        let code = code.split_whitespace().collect::<Vec<_>>().join(" ");
        // A zero byte cannot be part of a slug, a path or a name, so the parts cannot run together.
        let mut parts: Vec<&[u8]> = vec![
            rule_id.as_bytes(),
            &[0],
            path.as_bytes(),
            &[0],
            function.unwrap_or_default().as_bytes(),
            &[0],
            code.as_bytes(),
        ];
        if let Some(layer) = layer {
            parts.extend([&[0][..], layer.as_bytes()]);
        }
        Self(sha256_hex(&parts))
    }

    /// The fingerprint of a finding of the rule `rule_id` about the arrow from the layer `from`
    /// to the layer `to` (docs/design/layers.md, "How a boundary finding reads"). It is made
    /// from the rule and the two names alone, so the finding keeps its id when its import
    /// moves to another line or file.
    #[must_use]
    pub fn of_arrow(rule_id: &str, from: &str, to: &str) -> Self {
        // A zero byte cannot be part of a slug or a layer name, so the parts cannot run together.
        Self(sha256_hex(&[
            rule_id.as_bytes(),
            &[0],
            from.as_bytes(),
            &[0],
            to.as_bytes(),
        ]))
    }

    /// The 64 hex digits of the hash.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the built binary has one rule, so it
    //! cannot show that the rule is part of the fingerprint.

    use super::*;

    fn base() -> Fingerprint {
        Fingerprint::of("no-swallowed-error", "src/a.rs", Some("run"), "r.ok();")
    }

    #[test]
    fn each_part_of_a_finding_changes_its_fingerprint() {
        let others = [
            Fingerprint::of("other-rule", "src/a.rs", Some("run"), "r.ok();"),
            Fingerprint::of("no-swallowed-error", "src/b.rs", Some("run"), "r.ok();"),
            Fingerprint::of("no-swallowed-error", "src/a.rs", Some("stop"), "r.ok();"),
            Fingerprint::of("no-swallowed-error", "src/a.rs", None, "r.ok();"),
            Fingerprint::of("no-swallowed-error", "src/a.rs", Some("run"), "s.ok();"),
        ];
        for other in &others {
            assert_ne!(*other, base());
        }
    }

    #[test]
    fn parts_that_run_together_give_another_fingerprint() {
        let split = Fingerprint::of("ab", "c", None, "d");
        let moved = Fingerprint::of("a", "bc", None, "d");
        assert_ne!(split, moved);
    }

    #[test]
    fn whitespace_in_the_code_does_not_change_the_fingerprint() {
        let spaced = Fingerprint::of(
            "no-swallowed-error",
            "src/a.rs",
            Some("run"),
            "  r\n\t.ok( );",
        );
        let tight = Fingerprint::of("no-swallowed-error", "src/a.rs", Some("run"), "r .ok( );");
        assert_eq!(spaced, tight);
    }

    #[test]
    fn a_fingerprint_is_the_sha256_of_its_parts_as_64_hex_digits() {
        // printf 'rule\0path\0func\0a b' | shasum -a 256
        assert_eq!(
            Fingerprint::of("rule", "path", Some("func"), "a  b").as_str(),
            "ad93ed3c1ee73d7e7d515e0a52cf816b05c8875c2e1aa82453e95e271d66e3b7"
        );
    }
}
