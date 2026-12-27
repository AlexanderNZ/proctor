//! The `[thresholds]` table of the repository file: the number of each measure rule that counts
//! (docs/design/size-limits.md, "`[thresholds]`" and "When the table is wrong"). This module
//! reads the table and checks every row of "When the table is wrong". The rules that take a
//! threshold, and the top of each range, come from the registry, so the messages cannot drift
//! from the rules.

use std::collections::BTreeMap;

use crate::config::word_list;
use crate::rules::{self, Measure, REGISTRY, RuleKind, RuleSpec};

/// The top-level key of the table that holds the thresholds.
pub const THRESHOLDS_KEY: &str = "thresholds";

/// The thresholds that a repository set. A rule with no line counts by the default of its
/// registry entry.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Thresholds {
    /// The threshold of each rule that has a line, by the slug of the rule.
    set: BTreeMap<&'static str, u32>,
}

impl Thresholds {
    /// Read the `[thresholds]` table.
    ///
    /// # Errors
    ///
    /// The message that says what is wrong, when the value is not a table, when a key names no
    /// rule or a rule that takes no threshold, or when a value is not a whole number from 1 to
    /// the top of the range of its rule.
    pub fn from_value(value: &toml::Value) -> Result<Self, String> {
        let Some(table) = value.as_table() else {
            return Err(format!(
                "`{THRESHOLDS_KEY}` must be a table: write `[{THRESHOLDS_KEY}]`"
            ));
        };
        let mut set = BTreeMap::new();
        for (key, value) in table {
            // Every rule that a finding can name, also a rule about `allow` comments, is known:
            // such a rule takes no threshold.
            let rule = rules::known()
                .find(|rule| rule.id == key.as_str())
                .ok_or_else(|| {
                    format!(
                        "{THRESHOLDS_KEY}.{key}: unknown rule; the rules that take a threshold are {}",
                        rules_that_take_one()
                    )
                })?;
            let RuleKind::Measure(measure) = rule.kind else {
                return Err(format!(
                    "{THRESHOLDS_KEY}.{key}: this rule takes no threshold; the rules that take one are {}",
                    rules_that_take_one()
                ));
            };
            // A key of a table is unique, so nothing is replaced.
            let _replaced = set.insert(rule.id, in_range(key, value, measure)?);
        }
        Ok(Self { set })
    }

    /// The threshold that `rule` counts by: the repository's, or the default of the rule.
    #[must_use]
    pub fn of(&self, rule: &RuleSpec, measure: Measure) -> u32 {
        self.set
            .get(rule.id)
            .copied()
            .unwrap_or(measure.default_threshold)
    }
}

/// The value of the line of `key` as a threshold of `measure`.
fn in_range(key: &str, value: &toml::Value, measure: Measure) -> Result<u32, String> {
    let top = measure.top_threshold();
    value
        .as_integer()
        .and_then(|number| u32::try_from(number).ok())
        .filter(|number| (Measure::LOWEST_THRESHOLD..=top).contains(number))
        .ok_or_else(|| {
            format!(
                "{THRESHOLDS_KEY}.{key}: must be a whole number from {} to {top}, {}; found {value}",
                Measure::LOWEST_THRESHOLD,
                measure.limit_is
            )
        })
}

/// The slugs of the rules that take a threshold, as a list for a message, in alphabetical order.
fn rules_that_take_one() -> String {
    let mut slugs: Vec<&str> = REGISTRY
        .iter()
        .filter(|rule| matches!(rule.kind, RuleKind::Measure(_)))
        .map(|rule| rule.id)
        .collect();
    slugs.sort_unstable();
    let slugs: Vec<String> = slugs.into_iter().map(str::to_owned).collect();
    word_list(&slugs)
}
