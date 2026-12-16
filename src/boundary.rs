//! The boundary rules: rules about where code is (docs/design/layers.md). They work in two
//! passes, as "Speed" says. [`find`] reads the imports of each checked file in a layer once,
//! and notes the file and the layer that each import leads to. Then each boundary rule that
//! runs judges those notes. A file is read for this once, however many boundary rules run.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::check::Source;
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint};
use crate::language::Language;
use crate::layers::{LAYERS_KEY, Layer, LayerMap};
use crate::rules::RuleKind;
use crate::rust_imports::{crate_src_folder, rust_imports};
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

impl Notes<'_> {
    /// Where the imports of all the files lead.
    fn counts(&self) -> ImportCounts {
        let mut counts = ImportCounts::default();
        for file in &self.files {
            for import in &file.imports {
                match &import.target {
                    None => counts.not_followed += 1,
                    Some(Target { layer: None, .. }) => counts.to_no_layer += 1,
                    Some(Target {
                        layer: Some(layer), ..
                    }) if layer.name == file.layer.name => counts.inside_one_layer += 1,
                    Some(_) => counts.to_another_layer += 1,
                }
            }
        }
        counts
    }

    /// The line about the Java and C# files in layers, whose imports no rule follows, or `None`
    /// when no such file is in a layer.
    fn java_and_csharp_line(&self) -> Option<String> {
        let files = self
            .files
            .iter()
            .filter(|file| matches!(file.source.language, Language::Java | Language::CSharp))
            .count();
        (files > 0).then(|| {
            format!(
                "proctor: {files} Java and C# files are in layers; L1 and L2 don't follow their imports yet"
            )
        })
    }

    /// The line about the Rust crates, or `None` when the Rust files in layers sit under one
    /// `src/` folder or none. An import from one crate to another is by the crate's name, which
    /// no reader follows.
    fn rust_crates_line(&self) -> Option<String> {
        let folders: BTreeSet<String> = self
            .files
            .iter()
            .filter(|file| file.source.language == Language::Rust)
            .filter_map(|file| crate_src_folder(&file.source.path))
            .collect();
        (folders.len() > 1).then(|| {
            format!(
                "proctor: the Rust files in layers sit under {} src/ folders; an import from one crate to another isn't followed yet",
                folders.len()
            )
        })
    }
}

/// Where the imports of the checked files in layers lead: the four counts of the line that
/// `proctor check` prints (docs/design/layers.md, "What proctor can't see").
#[derive(Debug, Default, PartialEq, Eq)]
struct ImportCounts {
    to_another_layer: usize,
    inside_one_layer: usize,
    to_no_layer: usize,
    /// Libraries, and everything that proctor cannot follow.
    not_followed: usize,
}

impl ImportCounts {
    /// The imports that lead to a file, in a layer or in none.
    fn followed(&self) -> usize {
        self.to_another_layer + self.inside_one_layer + self.to_no_layer
    }

    fn total(&self) -> usize {
        self.followed() + self.not_followed
    }

    fn line(&self) -> String {
        format!(
            "proctor: {} imports: {} to another layer, {} inside one layer, {} to no layer, {} not followed",
            self.total(),
            self.to_another_layer,
            self.inside_one_layer,
            self.to_no_layer,
            self.not_followed
        )
    }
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
    /// True for a TypeScript `import type …` and `export type … from`, which make no arrow for
    /// L2. A line that mixes types and values is not type-only. It is false for Rust.
    pub type_only: bool,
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
        let fingerprint = Fingerprint::of(
            entry.rule.id,
            &self.source.path,
            import.function.as_deref(),
            &import.code,
        );
        self.finding_with(entry, import, words, fingerprint)
    }

    /// As [`Self::finding`], with a fingerprint that the rule made. L2 makes its own, because
    /// its finding sits on an import that moves (docs/design/layers.md, "How a boundary
    /// finding reads").
    #[must_use]
    pub fn finding_with(
        &self,
        entry: EnabledRule,
        import: &Import<'a>,
        words: FilledWords,
        fingerprint: Fingerprint,
    ) -> Finding<'a> {
        Finding {
            rule: entry.rule,
            level: entry.level,
            words,
            path: self.source.path.as_str(),
            line: import.line,
            column: import.column,
            width: import.width,
            line_text: self.source.line(import.line),
            fingerprint,
            allow_reason: None,
        }
    }
}

/// What the boundary rules give: their findings, and the lines for stderr that say what proctor
/// could not see (docs/design/layers.md, "What proctor can't see").
#[derive(Debug, Default)]
pub struct Found<'a> {
    /// The findings, with no `allow` comment applied yet.
    pub findings: Vec<Finding<'a>>,
    /// The lines for stderr, each one without a line break, in the order to print them. A
    /// `proctor check` with the `agent` format prints none.
    pub lines: Vec<String>,
}

/// Why the boundary rules cannot run.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    /// The words of a rule and the values of its findings do not fit together: a defect in
    /// proctor.
    Gap(GapError),
    /// A rule that the repository asked for would see nothing (docs/design/layers.md, "A rule
    /// that would see nothing"). The message names the key at fault, for the configuration
    /// file.
    Blind(String),
}

impl From<GapError> for Stop {
    fn from(error: GapError) -> Self {
        Self::Gap(error)
    }
}

/// A `tsconfig*.json` file with a `"paths"` key, in the folder of a TypeScript file that is in
/// a layer, or in a folder above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tsconfig {
    /// The file, from the top of the repository.
    pub path: String,
    /// The first TypeScript file in a layer that the `tsconfig` covers, in the order of the
    /// paths.
    pub typescript_file: String,
}

/// The key of a `tsconfig` that sets path aliases. proctor looks for this text in the file and
/// reads nothing else from it.
pub const ALIAS_KEY_TEXT: &str = "\"paths\"";

/// The `tsconfig*.json` files among `files` that cover a checked TypeScript file in a layer of
/// `map`: the file sits in the folder of the `tsconfig` or below it. `check.exclude` does not
/// apply to a `tsconfig`, but it does to the TypeScript file, because proctor reads the imports
/// of a checked file only. The caller reads each one for [`ALIAS_KEY_TEXT`] and gives the ones
/// that hold it to [`find`]. The result is in the order of `files`.
#[must_use]
pub fn tsconfigs_over_layers(
    map: &LayerMap,
    sources: &[Source],
    files: &[String],
) -> Vec<Tsconfig> {
    // Each folder above a TypeScript file in a layer, from the top down, and the first such
    // file below it.
    let mut first_file_below: BTreeMap<&str, &str> = BTreeMap::new();
    for source in sources {
        if !matches!(source.language, Language::TypeScript | Language::Tsx)
            || map.layer_of(&source.path).is_none()
        {
            continue;
        }
        let mut folder = source.path.as_str();
        while let Some((parent, _)) = folder.rsplit_once('/') {
            let _ = first_file_below.entry(parent).or_insert(&source.path);
            folder = parent;
        }
        let _ = first_file_below.entry("").or_insert(&source.path);
    }
    files
        .iter()
        .filter_map(|file| {
            let (folder, name) = file.rsplit_once('/').unwrap_or(("", file));
            let is_tsconfig = name
                .strip_prefix("tsconfig")
                .is_some_and(|rest| rest.strip_suffix(".json").is_some());
            if !is_tsconfig {
                return None;
            }
            first_file_below
                .get(folder)
                .map(|typescript_file| Tsconfig {
                    path: file.clone(),
                    typescript_file: (*typescript_file).to_owned(),
                })
        })
        .collect()
}

/// True when a boundary rule of `enabled` runs because the repository asked for it: it is not
/// on trial. A rule on trial never stops the run (docs/design/layers.md, "A rule that would
/// see nothing").
#[must_use]
pub fn asked(enabled: &[EnabledRule]) -> bool {
    enabled
        .iter()
        .any(|entry| matches!(entry.rule.kind, RuleKind::Boundary(_)) && !entry.on_trial)
}

/// True when a boundary rule of `enabled` runs. Every boundary rule so far follows imports,
/// so the rows of "A rule that would see nothing" for L1 and L2 are the rows of each of them.
#[must_use]
pub fn runs(enabled: &[EnabledRule]) -> bool {
    enabled
        .iter()
        .any(|entry| matches!(entry.rule.kind, RuleKind::Boundary(_)))
}

/// The findings of the boundary rules of `enabled` in `sources`, the checked files, against
/// `map`. `files` is every file that git would commit: an import's target is one of them,
/// found by its path, so a file that `check.exclude` skips, or a JavaScript file, can still
/// be a target. `aliased` holds the `tsconfig` files with a `"paths"` key
/// ([`tsconfigs_over_layers`]). No `allow` comment is applied.
///
/// Nothing is read when no boundary rule runs.
///
/// # Errors
///
/// [`Stop::Blind`] when a boundary rule runs and would see nothing: the map is missing or has
/// fewer than two layers, a `tsconfig` of `aliased` covers a layer file, or no import of any
/// layer file leads to a file. [`Stop::Gap`] when the words of a rule and the values of its
/// findings do not fit together.
pub fn find<'a>(
    enabled: &[EnabledRule],
    sources: &'a [Source],
    map: Option<&'a LayerMap>,
    files: &[String],
    aliased: &[Tsconfig],
) -> Result<Found<'a>, Stop> {
    if !runs(enabled) {
        return Ok(Found::default());
    }
    let judges: Vec<(EnabledRule, Judge)> = enabled
        .iter()
        .filter_map(|entry| match entry.rule.kind {
            RuleKind::Boundary(judge) => Some((*entry, judge)),
            RuleKind::Pattern(_) | RuleKind::Allow => None,
        })
        .collect();
    // A rule on trial never stops the run: where a row of "A rule that would see nothing" would
    // stop the rules that the repository asked for, the rules on trial just do not run, and
    // they say nothing. When no such rule runs, nothing is left to stop.
    let asked: Vec<&str> = judges
        .iter()
        .filter(|(entry, _)| !entry.on_trial)
        .map(|(entry, _)| entry.rule.id)
        .collect();
    let rules = asked.join(", ");
    let halt = |stop: Stop| {
        if asked.is_empty() {
            Ok(Found::default())
        } else {
            Err(stop)
        }
    };
    let map = match map_of_two_layers(map, &rules) {
        Ok(map) => map,
        Err(stop) => return halt(stop),
    };
    if let Some(config) = aliased.first() {
        return halt(Stop::Blind(alias_message(config, map)));
    }
    let notes = collect(sources, map, files);
    let counts = notes.counts();
    if counts.followed() == 0 {
        return halt(Stop::Blind(format!(
            "{LAYERS_KEY}: across all the layers, no import of a Rust or TypeScript file leads to a file ({} read, none followed), so {rules} would see nothing; proctor follows `crate::`, `super::` and `self::` paths in Rust and relative imports in TypeScript, and it does not follow Java and C# imports. Put files whose imports name files in the layers",
            counts.total(),
        )));
    }
    let mut findings = Vec::new();
    for (entry, judge) in judges {
        findings.extend(judge(&notes, entry)?);
    }
    let mut lines = vec![counts.line()];
    lines.extend(notes.java_and_csharp_line());
    lines.extend(notes.rust_crates_line());
    Ok(Found { findings, lines })
}

/// The map when it holds two layers or more. A rule that compares layers has nothing to
/// compare with fewer.
fn map_of_two_layers<'a>(map: Option<&'a LayerMap>, rules: &str) -> Result<&'a LayerMap, Stop> {
    let at_fault = match map {
        None => "missing".to_owned(),
        Some(map) if map.layers.len() >= 2 => return Ok(map),
        Some(map) if map.layers.len() == 1 => "holds 1 layer".to_owned(),
        Some(map) => format!("holds {} layers", map.layers.len()),
    };
    Err(Stop::Blind(format!(
        "{LAYERS_KEY}: {at_fault}; {rules} checks the imports between layers, so it needs at least two layers: write a `[{LAYERS_KEY}.<name>]` table for each layer"
    )))
}

/// The message for a `tsconfig` with a `"paths"` key over a TypeScript file in a layer.
fn alias_message(config: &Tsconfig, map: &LayerMap) -> String {
    let layer = map
        .layer_of(&config.typescript_file)
        .map_or("", |layer| layer.name.as_str());
    format!(
        "{}: the file has a `{ALIAS_KEY_TEXT}` key, and it covers the TypeScript file {}, which is in layer `{layer}`; imports of that file may use aliases that proctor can't follow, so a clean result would prove nothing. Keep every TypeScript file under that file out of the layers",
        config.path, config.typescript_file
    )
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
                type_only: read.type_only,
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
    type_only: bool,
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
                type_only: false,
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
                    type_only: import.type_only,
                    target: import.target,
                })
                .collect()
        }
        Language::Java | Language::CSharp => Vec::new(),
    }
}
