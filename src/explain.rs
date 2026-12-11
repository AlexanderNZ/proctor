//! `proctor explain <slug>`: the long explanation of one rule
//! (docs/design/check-engine.md, "Explaining a rule").

use crate::allow;
use crate::rules::{REGISTRY, RuleSpec};

/// Every rule that a finding can name, so that each `see: proctor explain <slug>`
/// line leads to an explanation: the rules a repository can turn on, then the
/// rules about `allow` comments.
fn known() -> impl Iterator<Item = &'static RuleSpec> {
    REGISTRY.iter().chain(allow::RULES.iter().copied())
}

/// The explanation of the rule with the slug `slug`.
///
/// # Errors
///
/// The message to print when no rule has that slug: it names the slug and
/// lists the known slugs.
pub fn explanation(slug: &str) -> Result<&'static str, String> {
    known()
        .find(|rule| rule.id == slug)
        .map(|rule| rule.explain)
        .ok_or_else(|| {
            let slugs: Vec<&str> = known().map(|rule| rule.id).collect();
            format!(
                "no rule has the slug `{slug}`; the known rules are: {}",
                slugs.join(", ")
            )
        })
}
