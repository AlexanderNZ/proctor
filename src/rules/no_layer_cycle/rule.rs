//! The name, words and code of L2 `no-layer-cycle` (docs/design/layers.md, "L2
//! `no-layer-cycle`"). It is a boundary rule: it has no pattern, and `judge` finds its
//! findings in the imports that `crate::boundary` notes. Unlike L1, it needs every file, because
//! whether an import closes a circle depends on every other import.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::boundary::{FileImports, Import, Notes};
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint, Level};
use crate::rules::{AgentWords, Boundary, LAYERS, Membership, Reads, RuleKind, RuleSpec};
use crate::words::{FilledWords, GapError};

/// The rule. Its words fill three gaps: `{layer}` is the layer of the file, `{other}` the layer
/// that the import leads to, and `{cycle}` the way round: `storage → domain → storage`.
pub const RULE: RuleSpec = RuleSpec {
    id: "no-layer-cycle",
    code: "L2",
    summary: "layers import each other in a circle",
    message: "layer `{layer}` imports layer `{other}`, and `{other}` leads back to it: {cycle}",
    fix: "make one of these layers depend on the other, never both ways",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this import completes a cycle between layers: {cycle}",
        fix: "make one of these layers depend on the other, never both ways; if you can't, say so in your report",
    },
    membership: Some(Membership {
        pack: LAYERS,
        edition: 2,
        recommended: Level::Required,
    }),
    kind: RuleKind::Boundary(Boundary {
        reads: Reads::Imports,
        judge,
    }),
};

/// An arrow of the graph of layers: the layer of the file, and the layer that its import leads
/// to.
type Arrow<'n> = (&'n str, &'n str);

/// The file and the import that make an arrow.
type Maker<'n, 'a> = (&'n FileImports<'a>, &'n Import<'a>);

/// Flags each arrow on a cycle once, at the first import that makes it (first by file path, then
/// by line), with the shortest way back. An import makes an arrow when its target is in a layer
/// other than the layer of its file. A type-only import makes none. The `may-import` lists are
/// not read. An import that proctor cannot follow, or whose target is in no layer, makes none.
fn judge<'a>(notes: &Notes<'a>, entry: EnabledRule) -> Result<Vec<Finding<'a>>, GapError> {
    let mut first: BTreeMap<Arrow<'_>, Maker<'_, 'a>> = BTreeMap::new();
    for file in &notes.files {
        for import in file.imports.iter().filter(|import| !import.type_only) {
            let Some(layer) = import.target.as_ref().and_then(|target| target.layer) else {
                continue;
            };
            if layer.name == file.layer.name {
                continue;
            }
            let arrow = (file.layer.name.as_str(), layer.name.as_str());
            let place = |(file, import): Maker<'_, 'a>| {
                (file.source.path.as_str(), import.line, import.column)
            };
            let held = first.entry(arrow).or_insert((file, import));
            if place((file, import)) < place(*held) {
                *held = (file, import);
            }
        }
    }
    let mut leads_to: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (from, to) in first.keys() {
        let _ = leads_to.entry(from).or_default().insert(to);
    }

    let mut findings = Vec::new();
    for ((from, to), (file, import)) in &first {
        let Some(way_back) = way_back(&leads_to, to, from) else {
            continue;
        };
        let cycle = format!("{from} → {}", way_back.join(" → "));
        let words = FilledWords::fill(
            entry.rule,
            &[("layer", from), ("other", to), ("cycle", &cycle)],
        )?;
        let fingerprint = Fingerprint::of_arrow(entry.rule.id, from, to);
        findings.push(file.finding_with(entry, import, words, fingerprint));
    }
    Ok(findings)
}

/// The shortest way from the layer `from` to the layer `to`, as the layers on it with both ends,
/// or `None` when no arrows lead there. Of two ways that are as short, the one that comes first
/// by layer name wins: the search takes the layers that a layer leads to in the order of their
/// names, and the layers of one distance in the order of their own ways.
fn way_back<'n>(
    leads_to: &BTreeMap<&'n str, BTreeSet<&'n str>>,
    from: &'n str,
    to: &'n str,
) -> Option<Vec<&'n str>> {
    let mut reached_from: BTreeMap<&str, &str> = BTreeMap::new();
    let mut seen = BTreeSet::from([from]);
    let mut waiting = VecDeque::from([from]);
    while let Some(layer) = waiting.pop_front() {
        if layer == to {
            let mut way = vec![to];
            let mut at = to;
            while let Some(&before) = reached_from.get(at) {
                way.push(before);
                at = before;
            }
            way.reverse();
            return Some(way);
        }
        for &next in leads_to.get(layer).into_iter().flatten() {
            if seen.insert(next) {
                let _ = reached_from.insert(next, layer);
                waiting.push_back(next);
            }
        }
    }
    None
}
