//! The name, words and code of L1 `no-undeclared-layer-import` (docs/design/layers.md, "L1
//! `no-undeclared-layer-import`"). It is a boundary rule: it has no pattern, and `judge`
//! finds its findings in the imports that `crate::boundary` notes.

use crate::boundary::Notes;
use crate::config::EnabledRule;
use crate::finding::{Finding, Level};
use crate::language::Language;
use crate::rules::{
    AgentWords, Boundary, CaseWords, LAYERS, LanguageEdition, Membership, Reads, RuleKind, RuleSpec,
};
use crate::words::{FilledWords, GapError};

/// The rule. Its own words are for a target in another layer: `{layer}` is the layer of the
/// file, and `{other}` the layer of the target.
pub const RULE: RuleSpec = RuleSpec {
    id: "no-undeclared-layer-import",
    code: "L1",
    summary: "a layer imports a layer that its `may-import` list doesn't name, or a file that is in no layer",
    message: "layer `{layer}` imports layer `{other}`, which isn't in its `may-import` list",
    fix: "remove the dependency, or have `{other}` call `{layer}`",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this file is in layer `{layer}`, which must not depend on layer `{other}`",
        fix: "remove the dependency: move the code to a layer that `{layer}` may use, or have `{other}` call `{layer}`; if the task can't be done without it, say so in your report",
    },
    membership: Some(Membership {
        pack: LAYERS,
        edition: 1,
        recommended: Level::Required,
        // Java joined at edition 4 (docs/design/java-imports.md, "The trial").
        later_languages: &[LanguageEdition {
            language: Language::Java,
            edition: 4,
        }],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Boundary(Boundary {
        reads: Reads::Imports,
        judge,
    }),
};

/// The words of a finding whose target is in no layer: `{layer}` is the layer of the file,
/// and `{file}` the target.
pub const IN_NO_LAYER: CaseWords = CaseWords {
    message: "layer `{layer}` imports `{file}`, which is in no layer",
    fix: "import from a layer that `{layer}` may use, or put that file in a layer",
    agent: AgentWords {
        message: "this file is in layer `{layer}`, and it imports `{file}`, which belongs to no layer",
        fix: "depend on code in a layer that `{layer}` may use; if the code needs a new place, say so in your report",
    },
};

/// Flags each import of a checked file of a layer A whose target is in a layer B that A may
/// not import ([`crate::layers::Layer::may_import_from`]), and each import whose target is in
/// no layer, whatever A's `may-import` says. An import that proctor cannot follow has no
/// target, and is never a finding.
fn judge<'a>(notes: &Notes<'a>, entry: EnabledRule) -> Result<Vec<Finding<'a>>, GapError> {
    let mut findings = Vec::new();
    for file in &notes.files {
        let layer = file.layer.name.as_str();
        for import in &file.imports {
            let Some(target) = &import.target else {
                continue;
            };
            let words = match target.layer {
                Some(other) if file.layer.may_import_from(other) => continue,
                Some(other) => {
                    FilledWords::fill(entry.rule, &[("layer", layer), ("other", &other.name)])?
                }
                None => FilledWords::fill_case(
                    entry.rule,
                    &IN_NO_LAYER,
                    &[("layer", layer), ("file", &target.file)],
                )?,
            };
            findings.push(file.finding(entry, import, words));
        }
    }
    Ok(findings)
}
