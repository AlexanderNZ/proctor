//! The words of a finding, with their gaps filled.
//!
//! A rule keeps its words in one place, its `rule.rs`. The words may name gaps:
//! `{layer}` in ``this file is in layer `{layer}` ``. A finding carries the
//! values that fill the gaps, and every output format prints the filled words
//! (docs/design/layers.md, "How a boundary finding reads").
//!
//! The one way to get [`FilledWords`] is [`FilledWords::fill`]. It fails when a
//! gap has no value, so a gap that is not filled can never print, whether as an
//! empty text or as the raw `{name}`.

use std::fmt;

use crate::rules::{CaseWords, RuleSpec};

/// The four texts of a finding, with every gap filled: what is wrong and what
/// to do about it, in the words for a person and in the words for an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilledWords {
    message: String,
    fix: String,
    agent_message: String,
    agent_fix: String,
}

/// Why the words of a rule and the values of a finding do not fit together.
/// Each one is a defect in proctor, never in the repository that is checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GapError {
    /// The words name a gap and no value fills it.
    Unfilled { rule: &'static str, gap: String },
    /// A value fills a gap that no word of the rule names.
    Unknown { rule: &'static str, gap: String },
    /// Two values have the name of one gap.
    Repeated { rule: &'static str, gap: String },
    /// The words hold a `{` or a `}` that is not a gap and not an escape.
    Malformed {
        rule: &'static str,
        words: &'static str,
    },
}

impl fmt::Display for GapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unfilled { rule, gap } => write!(
                f,
                "the words of rule `{rule}` name the gap `{{{gap}}}`, and the finding has no value for it"
            ),
            Self::Unknown { rule, gap } => write!(
                f,
                "a finding of rule `{rule}` has a value for the gap `{{{gap}}}`, and no word of the rule names it"
            ),
            Self::Repeated { rule, gap } => write!(
                f,
                "a finding of rule `{rule}` has two values for the gap `{{{gap}}}`"
            ),
            Self::Malformed { rule, words } => write!(
                f,
                "the words of rule `{rule}` hold a brace that is not a gap (write `{{{{` or `}}}}` for a brace): {words}"
            ),
        }
    }
}

impl std::error::Error for GapError {}

impl FilledWords {
    /// The words of `rule` with each gap filled by the value of `values` that
    /// has its name. A rule whose words name no gap takes no values.
    ///
    /// # Errors
    ///
    /// A [`GapError`] when a gap has no value, when a value has no gap, when
    /// two values have one name, or when the words are not well formed.
    pub fn fill(rule: &RuleSpec, values: &[(&str, &str)]) -> Result<Self, GapError> {
        Self::fill_words(
            rule.id,
            &CaseWords {
                message: rule.message,
                fix: rule.fix,
                agent: rule.agent,
            },
            values,
        )
    }

    /// The words of one case of `rule`, in place of the rule's own words, with each gap filled
    /// as [`Self::fill`] fills it. A rule that has such a case keeps its words in its `rule.rs`
    /// too.
    ///
    /// # Errors
    ///
    /// A [`GapError`] that names `rule`, as for [`Self::fill`].
    pub fn fill_case(
        rule: &RuleSpec,
        case: &CaseWords,
        values: &[(&str, &str)],
    ) -> Result<Self, GapError> {
        Self::fill_words(rule.id, case, values)
    }

    fn fill_words(
        id: &'static str,
        words: &CaseWords,
        values: &[(&str, &str)],
    ) -> Result<Self, GapError> {
        if let Some(gap) = repeated(values) {
            return Err(GapError::Repeated {
                rule: id,
                gap: gap.to_owned(),
            });
        }
        let mut used: Vec<&str> = Vec::new();
        let mut fill = |words: &'static str| fill_one(id, words, values, &mut used);
        let filled = Self {
            message: fill(words.message)?,
            fix: fill(words.fix)?,
            agent_message: fill(words.agent.message)?,
            agent_fix: fill(words.agent.fix)?,
        };
        if let Some((gap, _)) = values.iter().find(|(name, _)| !used.contains(name)) {
            return Err(GapError::Unknown {
                rule: id,
                gap: (*gap).to_owned(),
            });
        }
        Ok(filled)
    }

    /// What a finding says is wrong at its place.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }

    /// What a finding says to do about it.
    #[must_use]
    pub fn fix(&self) -> &str {
        &self.fix
    }

    /// What the `agent` format says is wrong, instead of [`Self::message`].
    #[must_use]
    pub fn agent_message(&self) -> &str {
        &self.agent_message
    }

    /// What the `agent` format says to do, instead of [`Self::fix`].
    #[must_use]
    pub fn agent_fix(&self) -> &str {
        &self.agent_fix
    }
}

/// The first name that two of `values` share.
fn repeated<'a>(values: &[(&'a str, &str)]) -> Option<&'a str> {
    values
        .iter()
        .enumerate()
        .find(|(index, (name, _))| values[..*index].iter().any(|(other, _)| other == name))
        .map(|(_, (name, _))| *name)
}

/// `words` with each `{name}` replaced by its value. `{{` and `}}` are a
/// brace. The names of the gaps that it fills are added to `used`.
fn fill_one<'v>(
    rule: &'static str,
    words: &'static str,
    values: &[(&'v str, &str)],
    used: &mut Vec<&'v str>,
) -> Result<String, GapError> {
    let malformed = || GapError::Malformed { rule, words };
    let mut text = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find(['{', '}']) {
        text.push_str(&rest[..at]);
        let after = &rest[at..];
        if let Some(tail) = after.strip_prefix("{{") {
            text.push('{');
            rest = tail;
        } else if let Some(tail) = after.strip_prefix("}}") {
            text.push('}');
            rest = tail;
        } else if let Some(tail) = after.strip_prefix('{') {
            let end = tail.find('}').ok_or_else(malformed)?;
            let name = &tail[..end];
            if !is_gap_name(name) {
                return Err(malformed());
            }
            let (known, value) = values
                .iter()
                .find(|(candidate, _)| *candidate == name)
                .ok_or_else(|| GapError::Unfilled {
                    rule,
                    gap: name.to_owned(),
                })?;
            used.push(known);
            text.push_str(value);
            rest = &tail[end + 1..];
        } else {
            return Err(malformed());
        }
    }
    text.push_str(rest);
    Ok(text)
}

/// A gap name: a lowercase letter, then lowercase letters, digits and `-`.
fn is_gap_name(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next().is_some_and(|c| c.is_ascii_lowercase())
        && characters.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: a gap that does not fit is a defect in proctor,
    //! so the built binary cannot show one. These tests give words that no rule of
    //! the registry has.

    use super::*;
    use crate::rules::{AgentWords, no_swallowed_error};

    /// A rule with the given words and nothing else of interest.
    fn rule(
        message: &'static str,
        fix: &'static str,
        agent_message: &'static str,
        agent_fix: &'static str,
    ) -> RuleSpec {
        RuleSpec {
            id: "a-rule-with-gaps",
            message,
            fix,
            agent: AgentWords {
                message: agent_message,
                fix: agent_fix,
            },
            ..no_swallowed_error::rule::RULE
        }
    }

    #[test]
    fn every_text_has_its_gaps_filled() {
        let rule = rule(
            "in layer `{layer}` (message)",
            "use `{other}` (fix)",
            "{layer} (agent message)",
            "{layer} and {other} (agent fix)",
        );
        let words = FilledWords::fill(&rule, &[("layer", "domain"), ("other", "web")]).unwrap();
        assert_eq!(words.message(), "in layer `domain` (message)");
        assert_eq!(words.fix(), "use `web` (fix)");
        assert_eq!(words.agent_message(), "domain (agent message)");
        assert_eq!(words.agent_fix(), "domain and web (agent fix)");
    }

    #[test]
    fn a_gap_can_repeat_and_a_value_can_hold_braces() {
        let rule = rule("{x}{x}", "f", "m", "f");
        let words = FilledWords::fill(&rule, &[("x", "{y}")]).unwrap();
        assert_eq!(words.message(), "{y}{y}");
    }

    #[test]
    fn doubled_braces_print_as_one_brace() {
        let rule = rule("a {{b}} {c}", "f", "m", "f");
        let words = FilledWords::fill(&rule, &[("c", "d")]).unwrap();
        assert_eq!(words.message(), "a {b} d");
    }

    #[test]
    fn a_gap_with_no_value_is_an_error_in_every_text() {
        let texts = [
            rule("{gap}", "f", "m", "f"),
            rule("m", "{gap}", "m", "f"),
            rule("m", "f", "{gap}", "f"),
            rule("m", "f", "m", "{gap}"),
        ];
        for rule in &texts {
            assert_eq!(
                FilledWords::fill(rule, &[]),
                Err(GapError::Unfilled {
                    rule: "a-rule-with-gaps",
                    gap: "gap".to_owned()
                })
            );
        }
    }

    #[test]
    fn a_value_for_another_name_does_not_fill_a_gap() {
        let rule = rule("{gap}", "f", "m", "f");
        let error = FilledWords::fill(&rule, &[("other", "v")]).unwrap_err();
        assert_eq!(
            error,
            GapError::Unfilled {
                rule: "a-rule-with-gaps",
                gap: "gap".to_owned()
            }
        );
    }

    #[test]
    fn a_value_that_no_word_names_is_an_error() {
        let rule = rule("{gap}", "f", "m", "f");
        assert_eq!(
            FilledWords::fill(&rule, &[("gap", "v"), ("extra", "w")]),
            Err(GapError::Unknown {
                rule: "a-rule-with-gaps",
                gap: "extra".to_owned()
            })
        );
    }

    #[test]
    fn two_values_for_one_gap_are_an_error() {
        let rule = rule("{gap}", "f", "m", "f");
        assert_eq!(
            FilledWords::fill(&rule, &[("gap", "v"), ("gap", "w")]),
            Err(GapError::Repeated {
                rule: "a-rule-with-gaps",
                gap: "gap".to_owned()
            })
        );
    }

    #[test]
    fn a_brace_that_is_no_gap_is_an_error() {
        for words in ["{", "}", "a { b", "{}", "{Gap}", "{1gap}", "{a b}", "a } b"] {
            let rule = rule(words, "f", "m", "f");
            assert_eq!(
                FilledWords::fill(&rule, &[]),
                Err(GapError::Malformed {
                    rule: "a-rule-with-gaps",
                    words
                }),
                "{words}"
            );
        }
    }

    #[test]
    fn words_with_no_gap_print_as_they_are() {
        let rule = rule("plain", "words", "for", "agents");
        let words = FilledWords::fill(&rule, &[]).unwrap();
        assert_eq!(
            (
                words.message(),
                words.fix(),
                words.agent_message(),
                words.agent_fix()
            ),
            ("plain", "words", "for", "agents")
        );
    }

    #[test]
    fn the_words_of_a_case_replace_the_words_of_the_rule() {
        let rule = rule("rule {layer}", "rule fix", "rule agent", "rule agent fix");
        let case = CaseWords {
            message: "case {file}",
            fix: "case fix {layer}",
            agent: AgentWords {
                message: "case agent {file}",
                fix: "case agent fix",
            },
        };
        let words =
            FilledWords::fill_case(&rule, &case, &[("layer", "domain"), ("file", "a.rs")]).unwrap();
        assert_eq!(
            (
                words.message(),
                words.fix(),
                words.agent_message(),
                words.agent_fix()
            ),
            (
                "case a.rs",
                "case fix domain",
                "case agent a.rs",
                "case agent fix"
            )
        );
    }

    #[test]
    fn a_gap_of_a_case_with_no_value_is_an_error_that_names_the_rule() {
        let rule = rule("m", "f", "m", "f");
        let case = CaseWords {
            message: "{file}",
            fix: "f",
            agent: AgentWords {
                message: "m",
                fix: "f",
            },
        };
        assert_eq!(
            FilledWords::fill_case(&rule, &case, &[]),
            Err(GapError::Unfilled {
                rule: "a-rule-with-gaps",
                gap: "file".to_owned()
            })
        );
    }

    #[test]
    fn a_gap_name_may_hold_digits_and_hyphens() {
        let rule = rule("{layer-2}", "f", "m", "f");
        let words = FilledWords::fill(&rule, &[("layer-2", "v")]).unwrap();
        assert_eq!(words.message(), "v");
    }

    #[test]
    fn the_error_names_the_rule_and_the_gap() {
        let error = GapError::Unfilled {
            rule: "r",
            gap: "g".to_owned(),
        };
        assert_eq!(
            error.to_string(),
            "the words of rule `r` name the gap `{g}`, and the finding has no value for it"
        );
    }
}
