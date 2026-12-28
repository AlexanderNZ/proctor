//! The name, words and code of L2 `no-layer-cycle` (docs/design/layers.md, "L2
//! `no-layer-cycle`"). It is a boundary rule: it has no pattern, and `judge` finds its
//! findings in the imports that `crate::boundary` notes. Unlike L1, it needs every file, because
//! whether an import closes a circle depends on every other import.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::boundary::{FileImports, Import, Notes};
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint, Level};
use crate::language::Language;
use crate::rules::{
    AgentWords, Boundary, LAYERS, LanguageEdition, Membership, Reads, RuleKind, RuleSpec,
};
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

/// An arrow of the graph of layers: the layer of the file, and the layer that its import leads
/// to.
type Arrow<'n> = (&'n str, &'n str);

/// The file and the import that make an arrow.
type Maker<'n, 'a> = (&'n FileImports<'a>, &'n Import<'a>);

/// Flags each arrow on a cycle once, at the first import that makes it (first by file path, then
/// by line), with the shortest way back. An import makes an arrow when its target is in a layer
/// other than the layer of its file. A type-only import makes none. The `may-import` lists are
/// not read. An import that proctor cannot follow, or whose target is in no layer, makes none.
///
/// While a language is on trial (docs/design/java-imports.md, "The trial"), the rule is judged
/// twice. The first pass reads the arrows of the languages that are not on trial, and its
/// findings have the level of the rule. The second pass reads all the arrows, and the findings
/// that only it finds are `report-only`. So an import of a language on trial can never make a
/// finding of another language fail a build.
fn judge<'a>(notes: &Notes<'a>, entry: EnabledRule) -> Result<Vec<Finding<'a>>, GapError> {
    let on_trial = |file: &FileImports<'a>| entry.level_in(file.source.language) != entry.level;
    if !notes.files.iter().any(on_trial) {
        return judge_arrows(notes, entry, |_| true);
    }
    let mut findings = judge_arrows(notes, entry, |file| !on_trial(file))?;
    let judged: Vec<Fingerprint> = findings
        .iter()
        .map(|finding| finding.fingerprint.clone())
        .collect();
    for mut finding in judge_arrows(notes, entry, |_| true)? {
        if !judged.contains(&finding.fingerprint) {
            finding.level = Level::ReportOnly;
            findings.push(finding);
        }
    }
    Ok(findings)
}

/// The findings of L2 over the arrows that the files for which `reads` is true make.
fn judge_arrows<'a>(
    notes: &Notes<'a>,
    entry: EnabledRule,
    reads: impl Fn(&FileImports<'a>) -> bool,
) -> Result<Vec<Finding<'a>>, GapError> {
    let mut first: BTreeMap<Arrow<'_>, Maker<'_, 'a>> = BTreeMap::new();
    for file in notes.files.iter().filter(|file| reads(file)) {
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
    let mut leads_to: LeadsTo<'_> = BTreeMap::new();
    for (from, to) in first.keys() {
        let _ = leads_to.entry(from).or_default().insert(to);
    }

    let mut findings = Vec::new();
    for ((from, to), (file, import)) in &first {
        let Some(cycle) = spell_cycle(&leads_to, from, to) else {
            continue;
        };
        let words = FilledWords::fill(
            entry.rule,
            &[("layer", from), ("other", to), ("cycle", &cycle)],
        )?;
        let fingerprint = Fingerprint::of_arrow(entry.rule.id, from, to);
        findings.push(file.finding_with(entry, import, words, fingerprint));
    }
    Ok(findings)
}

/// The layers that each layer leads to: one arrow from a layer to each of the layers in its set.
pub(crate) type LeadsTo<'n> = BTreeMap<&'n str, BTreeSet<&'n str>>;

/// The cycle that the arrow from `from` to `to` is on, spelled as the message of L2 spells it
/// (`storage → domain → storage`): `from`, then the shortest way back from `to`. It is `None`
/// when no arrows lead from `to` back to `from`, so the arrow is on no cycle. `proctor layers
/// draft` marks an arrow as on a cycle with this function, so that the mark and the finding
/// of L2 are one definition.
pub(crate) fn spell_cycle<'n>(
    leads_to: &LeadsTo<'n>,
    from: &'n str,
    to: &'n str,
) -> Option<String> {
    let way_back = way_back(leads_to, to, from)?;
    Some(format!("{from} → {}", way_back.join(" → ")))
}

/// The shortest way from the layer `from` to the layer `to`, as the layers on it with both ends,
/// or `None` when no arrows lead there. Of two ways that are as short, the one that comes first
/// by layer name wins: the search takes the layers that a layer leads to in the order of their
/// names, and the layers of one distance in the order of their own ways.
fn way_back<'n>(leads_to: &LeadsTo<'n>, from: &'n str, to: &'n str) -> Option<Vec<&'n str>> {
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

#[cfg(test)]
mod tests {
    //! Unit tests of `judge`, a pure function of the notes. The binary reads the files in the
    //! order of their paths and each file in source order, so no run of it hands `judge` the
    //! imports in another order. These tests do, to show that the arrow is held by the first
    //! import by file path, line and column, and not by the first import that `judge` meets.

    use super::*;
    use crate::boundary::{Spread, Target};
    use crate::check::Source;
    use crate::language::Language;
    use crate::layers::{Layer, LayerMap};
    use crate::rules::REGISTRY;

    /// Layers `a` and `b`, with no import allowed: only the arrows of the imports matter.
    fn two_layers() -> LayerMap {
        let table: toml::Value = toml::from_str(
            "[a]\npaths = [\"src/a/**\"]\nmay-import = []\n\n[b]\npaths = [\"src/b/**\"]\nmay-import = []\n",
        )
        .expect("the table is valid TOML");
        LayerMap::from_value(&table).expect("the map is valid")
    }

    fn source(path: &str) -> Source {
        Source {
            path: path.to_owned(),
            language: Language::Rust,
            text: "use crate::x;\n".repeat(10),
        }
    }

    /// An import at `line` and `column` that leads to a file of `layer`. `width` tells two
    /// imports at one place apart.
    fn import(layer: &Layer, line: usize, column: usize, width: usize) -> Import<'_> {
        Import {
            code: "crate::x".to_owned(),
            line,
            column,
            width,
            function: None,
            type_only: false,
            target: Some(Target {
                file: "src/x.rs".to_owned(),
                layer: Some(layer),
            }),
            spread: Spread::Alone,
        }
    }

    /// The place and the width of each finding of `judge` over `files`, in the order of the
    /// findings.
    fn found(files: Vec<FileImports<'_>>) -> Vec<(String, usize, usize, usize)> {
        let notes = Notes {
            files,
            packages: Vec::new(),
        };
        let entry = EnabledRule {
            rule: REGISTRY
                .iter()
                .find(|rule| rule.id == RULE.id)
                .expect("the registry holds L2"),
            level: Level::Required,
            on_trial: false,
            reviewed: None,
        };
        judge(&notes, entry)
            .expect("the words of L2 fit")
            .iter()
            .map(|finding| {
                (
                    finding.path.to_owned(),
                    finding.line,
                    finding.column,
                    finding.width,
                )
            })
            .collect()
    }

    #[test]
    fn the_arrow_is_flagged_at_the_first_file_by_path_whatever_the_order_of_the_notes() {
        let map = two_layers();
        let (a, b) = (&map.layers[0], &map.layers[1]);
        let (late, early, back) = (
            source("src/a/z.rs"),
            source("src/a/m.rs"),
            source("src/b/y.rs"),
        );

        let findings = found(vec![
            FileImports {
                source: &late,
                layer: a,
                imports: vec![import(b, 1, 1, 1)],
            },
            FileImports {
                source: &early,
                layer: a,
                imports: vec![import(b, 9, 9, 1)],
            },
            FileImports {
                source: &back,
                layer: b,
                imports: vec![import(a, 4, 5, 1)],
            },
        ]);

        // `a` leads to `b` first, as the names go: at `src/a/m.rs`, not at `src/a/z.rs`.
        assert_eq!(
            findings,
            [
                ("src/a/m.rs".to_owned(), 9, 9, 1),
                ("src/b/y.rs".to_owned(), 4, 5, 1)
            ]
        );
    }

    #[test]
    fn in_one_file_the_arrow_is_flagged_at_the_first_line_and_then_the_first_column() {
        let map = two_layers();
        let (a, b) = (&map.layers[0], &map.layers[1]);
        let (file, back) = (source("src/a/m.rs"), source("src/b/y.rs"));

        let findings = found(vec![
            FileImports {
                source: &file,
                layer: a,
                imports: vec![import(b, 7, 3, 1), import(b, 2, 9, 1), import(b, 2, 4, 1)],
            },
            FileImports {
                source: &back,
                layer: b,
                imports: vec![import(a, 1, 1, 1)],
            },
        ]);

        assert_eq!(
            findings,
            [
                ("src/a/m.rs".to_owned(), 2, 4, 1),
                ("src/b/y.rs".to_owned(), 1, 1, 1)
            ]
        );
    }

    #[test]
    fn of_two_imports_at_one_place_the_first_noted_holds_the_arrow() {
        let map = two_layers();
        let (a, b) = (&map.layers[0], &map.layers[1]);
        let (file, back) = (source("src/a/m.rs"), source("src/b/y.rs"));

        let findings = found(vec![
            FileImports {
                source: &file,
                layer: a,
                imports: vec![import(b, 3, 5, 11), import(b, 3, 5, 22)],
            },
            FileImports {
                source: &back,
                layer: b,
                imports: vec![import(a, 1, 1, 1)],
            },
        ]);

        assert_eq!(
            findings,
            [
                ("src/a/m.rs".to_owned(), 3, 5, 11),
                ("src/b/y.rs".to_owned(), 1, 1, 1)
            ]
        );
    }
}
