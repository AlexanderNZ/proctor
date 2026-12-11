//! Pattern rules: the shape of a rule in one language, written in ast-grep's
//! YAML, and its matches in a source file (docs/design/pattern-rules.md).
//!
//! A YAML is parsed once, by [`LanguagePattern::compile`]. The [`Pattern`] it
//! gives is then used for each file.

use std::collections::HashMap;
use std::fmt;

use ast_grep_config::{DeserializeEnv, RuleCore, SerializableRule, SerializableRuleCore};
use ast_grep_language::LanguageExt;
use serde::Deserialize;

use crate::language::Language;

/// The shape of a rule in one language: ast-grep YAML, built into the binary.
#[derive(Debug, Clone, Copy)]
pub struct LanguagePattern {
    pub language: Language,
    pub yaml: &'static str,
}

/// The keys that a pattern YAML can hold. The language comes from the
/// [`LanguagePattern`], and the words of a finding come from the rule, so the
/// YAML holds the shape only. Any other key is an error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shape {
    /// The shape to find.
    rule: SerializableRule,
    /// Named parts of the shape, which `rule` uses with `matches`.
    utils: Option<HashMap<String, SerializableRule>>,
}

/// A YAML that ast-grep cannot parse. This is a defect in proctor, not in the
/// code under check.
#[derive(Debug)]
pub struct PatternError {
    language: Language,
    reason: String,
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the {} pattern does not parse: {}",
            self.language.name(),
            self.reason
        )
    }
}

impl std::error::Error for PatternError {}

/// A parsed pattern, ready to find its matches in source files.
#[expect(
    missing_debug_implementations,
    reason = "ast-grep's RuleCore has no Debug, and no reader needs the text of a pattern"
)]
pub struct Pattern {
    language: Language,
    matcher: RuleCore,
}

/// Where a match starts in a source file, and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The line, counted from 1.
    pub line: usize,
    /// The column, counted from 1 in characters.
    pub column: usize,
    /// How many characters of the first line the match covers. At least 1.
    pub width: usize,
    /// The text of the offending code, for the fingerprint. It is the matched
    /// code, or the whole call when the match is the word `catch` of a promise
    /// `.catch(..)` (see `Language::offending_code`).
    pub code: String,
    /// The name of the innermost function that holds the match, or `None` when
    /// no function holds it.
    pub function: Option<String>,
}

impl LanguagePattern {
    /// Parse the YAML into a pattern.
    ///
    /// # Errors
    ///
    /// A [`PatternError`] when the YAML is not valid YAML, holds a key that is
    /// not part of a shape, or holds a rule that ast-grep refuses.
    pub fn compile(&self) -> Result<Pattern, PatternError> {
        let error = |reason: String| PatternError {
            language: self.language,
            reason,
        };
        let shape: Shape =
            ast_grep_config::from_str(self.yaml).map_err(|e| error(e.to_string()))?;
        let core = SerializableRuleCore {
            rule: shape.rule,
            constraints: None,
            utils: shape.utils,
            transform: None,
        };
        let matcher = core
            .get_matcher(DeserializeEnv::new(self.language.grammar()))
            .map_err(|e| error(error_chain(&e)))?;
        Ok(Pattern {
            language: self.language,
            matcher,
        })
    }
}

impl Pattern {
    /// Every place in `source` where the shape starts, in source order.
    #[must_use]
    pub fn find(&self, source: &str) -> Vec<Match> {
        let root = self.language.grammar().ast_grep(source);
        root.root()
            .find_all(&self.matcher)
            .map(|found| {
                let start = found.start_pos();
                let function = self.language.enclosing_function(found.get_node());
                Match {
                    line: start.line() + 1,
                    column: start.column(found.get_node()) + 1,
                    width: first_line_width(&found.text()),
                    code: self.language.offending_code(found.get_node()),
                    function,
                }
            })
            .collect()
    }
}

/// The characters of the first line of `code`, and at least 1, so that a span is never empty.
pub(crate) fn first_line_width(code: &str) -> usize {
    code.lines()
        .next()
        .map_or(0, |line| line.chars().count())
        .max(1)
}

/// The error and each of its causes, joined, because ast-grep puts the detail
/// of a rule error in its source.
fn error_chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(inner) = cause {
        text.push_str(": ");
        text.push_str(&inner.to_string());
        cause = inner.source();
    }
    text
}
