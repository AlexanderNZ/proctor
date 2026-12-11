//! `proctor explain <slug>`: the long explanation of one rule
//! (docs/design/check-engine.md, "Explaining a rule").

use crate::rules::known;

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
