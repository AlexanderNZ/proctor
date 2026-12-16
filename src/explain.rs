//! `proctor explain <rule or pack>`: the long explanation of one rule, or the facts of one
//! pack (docs/design/check-engine.md, "Explaining a rule"; docs/design/packs.md).

use std::fmt::Write;

use crate::draft::{INNER_FOLDERS, OUTER_FOLDERS};
use crate::rules::{LAYERS, Membership, PACKS, PackSpec, REGISTRY, RuleSpec, known};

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

/// What `proctor explain` prints for a pack: what it is for, what it needs and its
/// edition, then each of its rules with its code, slug, recommended level and
/// edition, in the order of the registry (docs/design/packs.md, "What a pack is"). The pack
/// `layers` ends with the folder names behind the naming mark of `proctor layers draft`
/// (docs/design/layers.md, "Two marks on an entry, and only two").
#[must_use]
pub fn pack_text(pack: &PackSpec) -> String {
    let mut text = format!(
        "{} (edition {}): {}\n  needs: {}\n\nrules:\n",
        pack.name,
        pack.edition(REGISTRY),
        pack.purpose,
        pack.needs
    );
    let members = REGISTRY.iter().filter_map(|rule| {
        let membership = rule.membership?;
        (membership.pack == pack.name).then_some((rule, membership))
    });
    for (rule, membership) in members {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            text,
            "  {} {}: recommended level {}, edition {}",
            rule.code,
            rule.id,
            membership.recommended.word(),
            membership.edition
        );
    }
    if pack.name == LAYERS {
        text.push_str(&naming_mark_text());
    }
    text
}

/// The paragraph of `proctor explain layers` about the naming mark of `proctor layers draft`: the
/// fixed list of folder names, and how a name matches.
fn naming_mark_text() -> String {
    format!(
        "\nnaming mark of `proctor layers draft`:\n  \
         An entry of a may-import list gets the mark \"a layer named `X` doesn't usually import one named `Y`\" \
         when the folder of the importing layer is named one of:\n    {}\n  \
         and the folder of the imported layer is named one of:\n    {}\n  \
         A folder name must match a whole name, in any letter case. The mark asks a question: \
         the arrow stays in the list.\n",
        INNER_FOLDERS.join(", "),
        OUTER_FOLDERS.join(", ")
    )
}

/// The text of the rule or the pack that `name` names. Pack names and rule slugs
/// never clash (a test of the registry checks it).
///
/// # Errors
///
/// The message to print when `name` is neither a rule slug nor a pack name: it
/// names it and lists the known rules and the known packs.
pub fn explanation(name: &str) -> Result<String, String> {
    if let Some(rule) = known().find(|rule| rule.id == name) {
        return Ok(text(rule));
    }
    if let Some(pack) = PACKS.iter().find(|pack| pack.name == name) {
        return Ok(pack_text(pack));
    }
    let slugs: Vec<&str> = known().map(|rule| rule.id).collect();
    let packs: Vec<&str> = PACKS.iter().map(|pack| pack.name).collect();
    Err(format!(
        "no rule or pack is named `{name}`; the known rules are: {}; the known packs are: {}",
        slugs.join(", "),
        packs.join(", ")
    ))
}
