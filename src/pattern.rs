//! Pattern rules: the shape of a rule in one language, written in ast-grep's
//! YAML, and its matches in a source file (docs/design/pattern-rules.md).
//!
//! A YAML is parsed once, by [`LanguagePattern::compile`]. The [`Pattern`] it
//! gives is then used for each file.

use std::collections::HashMap;
use std::fmt;

use ast_grep_config::{DeserializeEnv, RuleCore, SerializableRule, SerializableRuleCore};
use ast_grep_core::{Doc, Node};
use ast_grep_language::LanguageExt;
use serde::Deserialize;

use crate::language::Language;

/// What a finding's fingerprint holds as the offending code of a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffendingCode {
    /// The text of the matched node.
    Matched,
    /// The text of the call that the matched node is the method word of, when
    /// it is one: the finding starts at the word, as the word `catch` of a
    /// promise `.catch(..)`, but the fingerprint holds the whole call, with its
    /// receiver and its arguments (docs/design/check-engine.md, "The
    /// fingerprint"). A match that is not the method word of a call, and a
    /// language with no such call shape, keep the matched text.
    EnclosingCall,
}

/// The shape of a rule in one language: ast-grep YAML, built into the binary.
#[derive(Debug, Clone, Copy)]
pub struct LanguagePattern {
    pub language: Language,
    pub yaml: &'static str,
    /// What the fingerprint holds as the offending code. The rule decides: no
    /// language and no word makes a match fingerprint a whole call by itself.
    pub offending_code: OffendingCode,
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
    offending_code: OffendingCode,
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
    /// code, or the whole call when the pattern asks for it
    /// ([`OffendingCode::EnclosingCall`]).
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
            offending_code: self.offending_code,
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
                    code: self.code_of(found.get_node()),
                    function,
                }
            })
            .collect()
    }
}

impl Pattern {
    /// The offending code of a match that starts at `node`.
    fn code_of<D: Doc>(&self, node: &Node<'_, D>) -> String {
        let call = match self.offending_code {
            OffendingCode::Matched => None,
            OffendingCode::EnclosingCall => self.language.call_of_method_word(node),
        };
        call.as_ref().unwrap_or(node).text().into_owned()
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

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: `Pattern::find` reads a source text and
    //! returns matches. The fingerprint code of a match has no output of its own
    //! that a test of the binary can reach with a second rule.

    use super::*;

    /// The word of a method call, as a shape that a later rule can have.
    const METHOD_WORD: &str = "rule:\n  kind: property_identifier\n  regex: '^then$'\n  inside:\n    kind: member_expression\n    inside:\n      kind: call_expression\n";

    #[test]
    fn a_typescript_method_call_word_fingerprints_the_word_unless_its_rule_asks_for_the_call() {
        let source = "job.then(() => done());\n";

        for language in [Language::TypeScript, Language::Tsx] {
            let pattern = LanguagePattern {
                language,
                yaml: METHOD_WORD,
                offending_code: OffendingCode::Matched,
            }
            .compile()
            .unwrap();

            let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

            assert_eq!(codes, ["then"], "{language:?}");
        }
    }

    #[test]
    fn a_pattern_that_asks_for_the_call_fingerprints_the_whole_call_of_a_method_word() {
        let source = "job.then(() => done());\n";

        for language in [Language::TypeScript, Language::Tsx] {
            let pattern = LanguagePattern {
                language,
                yaml: METHOD_WORD,
                offending_code: OffendingCode::EnclosingCall,
            }
            .compile()
            .unwrap();

            let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

            assert_eq!(codes, ["job.then(() => done())"], "{language:?}");
        }
    }

    #[test]
    fn a_match_that_is_not_a_method_word_keeps_its_own_text_even_when_the_call_is_asked_for() {
        let source = "try { run(); } catch (e) {}\n";
        let pattern = LanguagePattern {
            language: Language::TypeScript,
            yaml: "rule:\n  kind: catch_clause\n",
            offending_code: OffendingCode::EnclosingCall,
        }
        .compile()
        .unwrap();

        let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

        assert_eq!(codes, ["catch (e) {}"]);
    }
}
