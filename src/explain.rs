//! `proctor explain <slug>`: the long explanation of one rule
//! (docs/design/check-engine.md, "Explaining a rule").

use crate::rules::{Membership, RuleSpec, known};

/// The words of a rule that is in no pack, as the line above its explanation.
const NO_PACK_LINE: &str = "always on, in no pack";

/// What `proctor explain` prints for `rule`: one line of the facts that the
/// registry holds (its pack, edition and recommended level), a blank line, and
/// the explanation. The explanation does not state those facts itself. The
/// `sarif` format uses this text as the help of the rule.
#[must_use]
pub fn text(rule: &RuleSpec) -> String {
    let line = rule
        .membership
        .map_or_else(|| NO_PACK_LINE.to_owned(), Membership::line);
    format!("{line}\n\n{}", rule.explain)
}

/// The text of the rule with the slug `slug`.
///
/// # Errors
///
/// The message to print when no rule has that slug: it names the slug and
/// lists the known slugs.
pub fn explanation(slug: &str) -> Result<String, String> {
    known()
        .find(|rule| rule.id == slug)
        .map(text)
        .ok_or_else(|| {
            let slugs: Vec<&str> = known().map(|rule| rule.id).collect();
            format!(
                "no rule has the slug `{slug}`; the known rules are: {}",
                slugs.join(", ")
            )
        })
}
