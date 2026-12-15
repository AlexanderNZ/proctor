//! The boundary rules: rules about where code is (docs/design/layers.md). They work in two
//! passes, as "Speed" says. [`find`] reads the imports of each checked file in a layer once,
//! and notes the file and the layer that each import leads to. Then each boundary rule that
//! runs judges those notes. A file is read for this once, however many boundary rules run.

use std::collections::{BTreeSet, HashMap};

use crate::check::Source;
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint};
use crate::language::Language;
use crate::layers::{Layer, LayerMap};
use crate::rules::RuleKind;
use crate::rust_imports::rust_imports;
use crate::typescript_imports::typescript_imports;
use crate::words::{FilledWords, GapError};

/// The code of a boundary rule: it judges the notes of the first pass, at the level of
/// `entry`, and gives its findings, with no `allow` comment applied yet.
pub type Judge = for<'a> fn(&Notes<'a>, EnabledRule) -> Result<Vec<Finding<'a>>, GapError>;

/// What the first pass notes for the boundary rules to judge.
#[derive(Debug)]
pub struct Notes<'a> {
    /// Each checked file in a layer, in the order of the sources, with its imports.
    pub files: Vec<FileImports<'a>>,
}

/// One checked file in a layer, and its imports in source order.
#[derive(Debug)]
pub struct FileImports<'a> {
    pub source: &'a Source,
    /// The layer that holds the file.
    pub layer: &'a Layer,
    pub imports: Vec<Import<'a>>,
}

/// One import, as the reader of its language read it (docs/design/layers.md, "What 'depends
/// on' means").
#[derive(Debug)]
pub struct Import<'a> {
    /// The offending code of a finding's fingerprint: the import's path in Rust, with each
    /// part of a `use` group written out, and the import's string in TypeScript.
    pub code: String,
    /// The line where the path or the string starts, counted from 1.
    pub line: usize,
    /// The column where the path or the string starts, counted from 1 in characters.
    pub column: usize,
    /// How many characters of its first line the path or the string covers, at least 1.
    pub width: usize,
    /// The name of the innermost function that holds the import, or `None`.
    pub function: Option<String>,
    /// The file that the import names, or `None` when proctor cannot follow it.
    pub target: Option<Target<'a>>,
}

/// The file that an import names, and the layer that holds that file.
#[derive(Debug)]
pub struct Target<'a> {
    /// A file that git would commit, from the top of the repository.
    pub file: String,
    /// The layer that holds the file, or `None` for a file in no layer.
    pub layer: Option<&'a Layer>,
}

impl<'a> FileImports<'a> {
    /// The finding of the rule of `entry` at `import`, one of this file's imports, with the
    /// filled `words`. The fingerprint is the check engine's: the rule, the file, the function
    /// around the import and the import's path or string (docs/design/layers.md, "How a
    /// boundary finding reads").
    #[must_use]
    pub fn finding(
        &self,
        entry: EnabledRule,
        import: &Import<'a>,
        words: FilledWords,
    ) -> Finding<'a> {
        let path = self.source.path.as_str();
        Finding {
            rule: entry.rule,
            level: entry.level,
            words,
            path,
            line: import.line,
            column: import.column,
            width: import.width,
            line_text: self.source.line(import.line),
            fingerprint: Fingerprint::of(
                entry.rule.id,
                path,
                import.function.as_deref(),
                &import.code,
            ),
            allow_reason: None,
        }
    }
}

/// The findings of the boundary rules of `enabled` in `sources`, the checked files, against
/// `map`. `files` is every file that git would commit: an import's target is one of them,
/// found by its path, so a file that `check.exclude` skips, or a JavaScript file, can still
/// be a target. No `allow` comment is applied.
///
/// Nothing is read when no boundary rule runs, or when the repository has no layer map.
///
/// # Errors
///
/// A [`GapError`] when the words of a rule and the values of its findings do not fit together.
pub fn find<'a>(
    enabled: &[EnabledRule],
    sources: &'a [Source],
    map: Option<&'a LayerMap>,
    files: &[String],
) -> Result<Vec<Finding<'a>>, GapError> {
    let judges: Vec<(EnabledRule, Judge)> = enabled
        .iter()
        .filter_map(|entry| match entry.rule.kind {
            RuleKind::Boundary(judge) => Some((*entry, judge)),
            RuleKind::Pattern(_) | RuleKind::Allow => None,
        })
        .collect();
    // A map that a boundary rule needs and lacks is the error of a later ticket
    // (docs/design/layers.md, "A rule that would see nothing").
    let Some(map) = map else {
        return Ok(Vec::new());
    };
    if judges.is_empty() {
        return Ok(Vec::new());
    }
    let notes = collect(sources, map, files);
    let mut findings = Vec::new();
    for (entry, judge) in judges {
        findings.extend(judge(&notes, entry)?);
    }
    Ok(findings)
}

/// The first pass: the imports of each source in a layer, each with its target and the layer
/// of its target. A file in no layer is not read: no boundary rule checks it.
fn collect<'a>(sources: &'a [Source], map: &'a LayerMap, files: &[String]) -> Notes<'a> {
    let file_set: BTreeSet<String> = files.iter().cloned().collect();
    // Many imports name the same file, so the layer of each target is found once.
    let mut layer_of_target: HashMap<String, Option<&'a Layer>> = HashMap::new();
    let mut noted = Vec::new();
    for source in sources {
        let Some(layer) = map.layer_of(&source.path) else {
            continue;
        };
        let imports = read_imports(source, &file_set)
            .into_iter()
            .map(|read| Import {
                target: read.target.map(|file| {
                    let layer = *layer_of_target
                        .entry(file.clone())
                        .or_insert_with(|| map.layer_of(&file));
                    Target { file, layer }
                }),
                code: read.code,
                line: read.line,
                column: read.column,
                width: read.width,
                function: read.function,
            })
            .collect();
        noted.push(FileImports {
            source,
            layer,
            imports,
        });
    }
    Notes { files: noted }
}

/// One import as a reader gives it, before its target has a layer.
struct ReadImport {
    code: String,
    line: usize,
    column: usize,
    width: usize,
    function: Option<String>,
    target: Option<String>,
}

/// The imports of `source` that the reader of its language reads. Java and C# imports name a
/// package, not a file, so L1 and L2 do not follow them (docs/design/layers.md, "What's in,
/// and what's out").
fn read_imports(source: &Source, files: &BTreeSet<String>) -> Vec<ReadImport> {
    match source.language {
        Language::Rust => rust_imports(&source.path, &source.text, files)
            .into_iter()
            .map(|import| ReadImport {
                code: import.path,
                line: import.line,
                column: import.column,
                width: import.width,
                function: import.function,
                target: import.target,
            })
            .collect(),
        Language::TypeScript | Language::Tsx => {
            typescript_imports(&source.path, &source.text, files)
                .into_iter()
                .map(|import| ReadImport {
                    code: import.specifier,
                    line: import.line,
                    column: import.column,
                    width: import.width,
                    function: import.function,
                    target: import.target,
                })
                .collect()
        }
        Language::Java | Language::CSharp => Vec::new(),
    }
}
