//! A finding: one place where one rule is broken
//! (docs/design/check-engine.md, "For the implementer").

use crate::rules::RuleSpec;

/// How much a repository cares about a rule that is on. A rule that is `off`
/// never runs, so it has no level here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// A finding fails the check.
    Required,
    /// A finding is printed. It fails the check only with `--strict`.
    Flagged,
}

impl Level {
    /// Every level, in the order that messages list them.
    pub const ALL: [Self; 2] = [Self::Required, Self::Flagged];

    /// The word of the level in the configuration and in the output. This is
    /// the one place that spells the words.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Flagged => "flagged",
        }
    }

    /// The level that `word` names, or `None` when it names none.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.word() == word)
    }
}

/// One place where one rule is broken. The rule holds the words of the
/// finding, so the words are in one place.
#[derive(Debug, Clone, Copy)]
pub struct Finding<'a> {
    pub rule: &'a RuleSpec,
    pub level: Level,
    /// The file, from the top of the repository, with `/` between folders.
    pub path: &'a str,
    /// The line, counted from 1.
    pub line: usize,
    /// The column, counted from 1 in characters.
    pub column: usize,
}
