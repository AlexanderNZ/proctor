//! The name, words and code of L3 `no-banned-package-import` (docs/design/layers.md, "L3
//! `no-banned-package-import`"). It is a boundary rule: it has no pattern, and `judge` finds its
//! findings in the names that `crate::boundary` notes for the imports of each checked file in a
//! layer. It never follows a name to a file, so it works the same in all four languages.

use crate::boundary::Notes;
use crate::config::EnabledRule;
use crate::finding::{Finding, Level};
use crate::rules::{AgentWords, Boundary, LAYERS, Membership, Reads, RuleKind, RuleSpec};
use crate::words::{FilledWords, GapError};

/// The rule. Its words fill three gaps: `{layer}` is the layer of the file, `{name}` the name
/// that the import is written with, and `{entry}` the entry of the layer's `banned-packages`
/// that bans it.
pub const RULE: RuleSpec = RuleSpec {
    id: "no-banned-package-import",
    code: "L3",
    summary: "a layer imports a package that its `banned-packages` list names",
    message: "layer `{layer}` imports `{name}`, and its `banned-packages` list names `{entry}`",
    fix: "keep `{entry}` out of this layer, and use it from a layer that may",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this file is in layer `{layer}`, which must not use `{entry}`",
        fix: "take the framework out of this file: keep plain types here, and put the code that needs the framework in a layer that may use it; if the task can't be done without it, say so in your report",
    },
    membership: Some(Membership {
        pack: LAYERS,
        edition: 3,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Boundary(Boundary {
        reads: Reads::PackageNames,
        judge,
    }),
};

/// Flags each import in a checked file of a layer whose name an entry of the layer's
/// `banned-packages` bans ([`crate::layers::Layer::banning_entry`]): the entry's own name, and
/// everything under it. When two entries ban one import, the finding names the longer. A file
/// in no layer is never checked, and neither is a layer that has no list.
fn judge<'a>(notes: &Notes<'a>, entry: EnabledRule) -> Result<Vec<Finding<'a>>, GapError> {
    let mut findings = Vec::new();
    for file in &notes.packages {
        for name in &file.names {
            let Some(banned) = file.layer.banning_entry(file.source.language, &name.name) else {
                continue;
            };
            let words = FilledWords::fill(
                entry.rule,
                &[
                    ("layer", &file.layer.name),
                    ("name", &name.name),
                    ("entry", banned),
                ],
            )?;
            findings.push(file.finding(entry, name, words));
        }
    }
    Ok(findings)
}
