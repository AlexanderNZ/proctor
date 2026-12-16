//! The boundary rules: rules about where code is (docs/design/layers.md). They work in two
//! passes, as "Speed" says. [`find`] reads the imports of each checked file in a layer once,
//! and notes the file and the layer that each import leads to, and, for a rule that reads
//! package names, the names that each import is written with. Then each boundary rule that
//! runs judges those notes. A file is read for each kind of note once, however many boundary
//! rules run.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::check::Source;
use crate::config::EnabledRule;
use crate::finding::{Finding, Fingerprint};
use crate::language::Language;
use crate::layers::{LAYERS_KEY, Layer, LayerMap, entry_bans};
use crate::package_imports::package_imports;
use crate::pattern::first_line_width;
use crate::rules::{Boundary, Reads, RuleKind};
use crate::rust_imports::{crate_src_folder, rust_imports, rust_package_paths};
use crate::typescript_imports::{is_relative, typescript_imports};
use crate::words::{FilledWords, GapError};

/// The code of a boundary rule: it judges the notes of the first pass, at the level of
/// `entry`, and gives its findings, with no `allow` comment applied yet.
pub type Judge = for<'a> fn(&Notes<'a>, EnabledRule) -> Result<Vec<Finding<'a>>, GapError>;

/// What the first pass notes for the boundary rules to judge.
#[derive(Debug, Default)]
pub struct Notes<'a> {
    /// Each checked file in a layer, in the order of the sources, with its imports. It is empty
    /// when no rule that follows imports runs.
    pub files: Vec<FileImports<'a>>,
    /// Each checked file in a layer, in the order of the sources, with the names that its
    /// imports are written with. It is empty when no rule that reads package names runs.
    pub packages: Vec<FilePackages<'a>>,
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
        finding_at(
            self.source,
            entry,
            (import.line, import.column, import.width),
            words,
            fingerprint,
        )
    }
}

/// One checked file in a layer, and the names that its imports are written with, in source
/// order (docs/design/layers.md, "L3 `no-banned-package-import`").
#[derive(Debug)]
pub struct FilePackages<'a> {
    pub source: &'a Source,
    /// The layer that holds the file.
    pub layer: &'a Layer,
    pub names: Vec<PackageName>,
}

/// The name that one import is written with, as its language writes it: `sqlx::Pool` in Rust,
/// `jakarta.persistence.Entity` in Java, `lodash/fp` in TypeScript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageName {
    pub name: String,
    /// The line where the name starts, counted from 1.
    pub line: usize,
    /// The column where the name starts, counted from 1 in characters.
    pub column: usize,
    /// How many characters of its first line the name covers, at least 1.
    pub width: usize,
    /// The name of the innermost function that holds the import, or `None`.
    pub function: Option<String>,
}

impl<'a> FilePackages<'a> {
    /// The finding of the rule of `entry` at `name`, one of this file's names, with the filled
    /// `words`. The fingerprint is the check engine's: the rule, the file, the function around
    /// the import and the name (docs/design/layers.md, "How a boundary finding reads").
    #[must_use]
    pub fn finding(
        &self,
        entry: EnabledRule,
        name: &PackageName,
        words: FilledWords,
    ) -> Finding<'a> {
        let fingerprint = Fingerprint::of(
            entry.rule.id,
            &self.source.path,
            name.function.as_deref(),
            &name.name,
        );
        finding_at(
            self.source,
            entry,
            (name.line, name.column, name.width),
            words,
            fingerprint,
        )
    }
}

/// A finding of the rule of `entry` in `source`, at the (line, column, width) of `place`.
fn finding_at(
    source: &Source,
    entry: EnabledRule,
    place: (usize, usize, usize),
    words: FilledWords,
    fingerprint: Fingerprint,
) -> Finding<'_> {
    let (line, column, width) = place;
    Finding {
        rule: entry.rule,
        level: entry.level,
        words,
        path: source.path.as_str(),
        line,
        column,
        width,
        line_text: source.line(line),
        fingerprint,
        allow_reason: None,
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

/// True when the file at `path` is a `tsconfig*.json`: its name starts with `tsconfig` and ends
/// with `.json`.
#[must_use]
pub fn is_tsconfig(path: &str) -> bool {
    let name = path.rsplit_once('/').map_or(path, |(_, name)| name);
    name.strip_prefix("tsconfig")
        .is_some_and(|rest| rest.strip_suffix(".json").is_some())
}

/// True when the bytes of a `tsconfig` hold [`ALIAS_KEY_TEXT`].
#[must_use]
pub fn sets_paths(bytes: &[u8]) -> bool {
    let key = ALIAS_KEY_TEXT.as_bytes();
    bytes.windows(key.len()).any(|window| window == key)
}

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
            if !is_tsconfig(file) {
                return None;
            }
            let folder = file.rsplit_once('/').map_or("", |(folder, _)| folder);
            first_file_below
                .get(folder)
                .map(|typescript_file| Tsconfig {
                    path: file.clone(),
                    typescript_file: (*typescript_file).to_owned(),
                })
        })
        .collect()
}

/// True when `entry` is a boundary rule that reads what `reads` says.
fn reads(entry: &EnabledRule, reads: Reads) -> bool {
    matches!(entry.rule.kind, RuleKind::Boundary(boundary) if boundary.reads == reads)
}

/// True when a boundary rule that follows imports (L1, L2) of `enabled` runs, on trial or not.
/// Only such a rule needs the `tsconfig` files.
#[must_use]
pub fn follows_imports(enabled: &[EnabledRule]) -> bool {
    enabled.iter().any(|entry| reads(entry, Reads::Imports))
}

/// True when a boundary rule that follows imports of `enabled` runs because the repository asked
/// for it: it is not on trial. A rule on trial never stops the run (docs/design/layers.md, "A
/// rule that would see nothing").
#[must_use]
pub fn asked_to_follow_imports(enabled: &[EnabledRule]) -> bool {
    enabled
        .iter()
        .any(|entry| reads(entry, Reads::Imports) && !entry.on_trial)
}

/// What a rule that reads package names waits for, in the "waiting" line of a rule on trial
/// (docs/design/packs.md, "A rule that arrives later"): the words after `it needs`.
const WAITING_FOR: &str = "banned-packages in at least one layer";

/// The findings of the boundary rules of `enabled` in `sources`, the checked files, against
/// `map`. `files` is every file that git would commit: an import's target is one of them,
/// found by its path, so a file that `check.exclude` skips, or a JavaScript file, can still
/// be a target. `aliased` holds the `tsconfig` files with a `"paths"` key
/// ([`tsconfigs_over_layers`]). No `allow` comment is applied.
///
/// Nothing is read when no boundary rule runs. A rule that follows imports (L1, L2) and a rule
/// that reads package names (L3) have rows of their own in "A rule that would see nothing", and
/// each kind is read only when a rule of that kind runs.
///
/// # Errors
///
/// [`Stop::Blind`] when a boundary rule that the repository asked for would see nothing: for a
/// rule that follows imports, the map is missing or has fewer than two layers, a `tsconfig` of
/// `aliased` covers a layer file, or no import of any layer file leads to a file; for a rule
/// that reads package names, no layer has a `banned-packages` entry, or an entry matches no
/// import of any checked file. [`Stop::Gap`] when the words of a rule and the values of its
/// findings do not fit together.
pub fn find<'a>(
    enabled: &[EnabledRule],
    sources: &'a [Source],
    map: Option<&'a LayerMap>,
    files: &[String],
    aliased: &[Tsconfig],
) -> Result<Found<'a>, Stop> {
    let judges: Vec<(EnabledRule, Boundary)> = enabled
        .iter()
        .filter_map(|entry| match entry.rule.kind {
            RuleKind::Boundary(boundary) => Some((*entry, boundary)),
            RuleKind::Pattern(_) | RuleKind::Allow => None,
        })
        .collect();
    let of_kind = |kind: Reads| -> Vec<EnabledRule> {
        judges
            .iter()
            .filter(|(_, boundary)| boundary.reads == kind)
            .map(|(entry, _)| *entry)
            .collect()
    };
    let following = of_kind(Reads::Imports);
    let naming = of_kind(Reads::PackageNames);

    let mut notes = Notes::default();
    let mut lines = Vec::new();
    let mut running: Vec<EnabledRule> = Vec::new();
    if !following.is_empty()
        && let Some(followed) = follow(&following, sources, map, files, aliased)?
    {
        notes = followed;
        running.extend(following);
    }
    if !naming.is_empty() {
        match read_names(&naming, sources, map)? {
            Names::Read(packages) => {
                notes.packages = packages;
                running.extend(naming);
            }
            Names::Waiting(waiting) => lines.extend(waiting),
            Names::Silent => {}
        }
    }

    let mut findings = Vec::new();
    for entry in running {
        let RuleKind::Boundary(boundary) = entry.rule.kind else {
            continue;
        };
        findings.extend((boundary.judge)(&notes, entry)?);
    }
    if !notes.files.is_empty() {
        lines.push(notes.counts().line());
        lines.extend(notes.java_and_csharp_line());
        lines.extend(notes.rust_crates_line());
    }
    Ok(Found { findings, lines })
}

/// The slugs of the rules of `group` that the repository asked for: the ones not on trial.
/// A rule on trial never stops the run (docs/design/layers.md, "A rule that would see
/// nothing"), so where a row would stop the rules that were asked for, the rules on trial just
/// do not run, and they say nothing. When no rule was asked for, nothing is left to stop.
fn asked_rules(group: &[EnabledRule]) -> Vec<&'static str> {
    group
        .iter()
        .filter(|entry| !entry.on_trial)
        .map(|entry| entry.rule.id)
        .collect()
}

/// The first pass of the rules of `group` that follow imports, or `None` when the rules do not
/// run because a row of "A rule that would see nothing" holds and every rule of `group` is on
/// trial.
fn follow<'a>(
    group: &[EnabledRule],
    sources: &'a [Source],
    map: Option<&'a LayerMap>,
    files: &[String],
    aliased: &[Tsconfig],
) -> Result<Option<Notes<'a>>, Stop> {
    let asked = asked_rules(group);
    let rules = asked.join(", ");
    let halt = |stop: Stop| {
        if asked.is_empty() {
            Ok(None)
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
    Ok(Some(notes))
}

/// What the rules that read package names get from the first pass.
enum Names<'a> {
    /// The names of each checked file in a layer.
    Read(Vec<FilePackages<'a>>),
    /// The rules are on trial and need a `banned-packages` entry that no layer has. The lines
    /// say so, one for each rule.
    Waiting(Vec<String>),
    /// The rules do not run, and say nothing: a row would stop them and they are on trial.
    Silent,
}

/// The first pass of the rules of `group` that read package names.
fn read_names<'a>(
    group: &[EnabledRule],
    sources: &'a [Source],
    map: Option<&'a LayerMap>,
) -> Result<Names<'a>, Stop> {
    let asked = asked_rules(group);
    let rules = asked.join(", ");
    let halt = |stop: Stop| {
        if asked.is_empty() {
            Ok(Names::Silent)
        } else {
            Err(stop)
        }
    };
    let Some(map) = map.filter(|map| map.banned_entries().next().is_some()) else {
        if asked.is_empty() {
            return Ok(Names::Waiting(group.iter().map(waiting_line).collect()));
        }
        return Err(Stop::Blind(format!(
            "{LAYERS_KEY}: no layer has a `banned-packages` list, so {rules} would see nothing; write `banned-packages = [\"<package>\"]` in the `[{LAYERS_KEY}.<name>]` table of each layer that must keep a package out"
        )));
    };
    let (packages, seen) = collect_packages(sources, map);
    if let Some((layer, entry)) = map.banned_entries().find(|(_, entry)| {
        !seen
            .iter()
            .any(|(language, name)| entry_bans(entry, *language, name))
    }) {
        return halt(Stop::Blind(format!(
            "{LAYERS_KEY}.{}.banned-packages: the entry {entry:?} matches no import in any checked file of the repository, in a layer or not, so {rules} would see nothing for it; a ban on a package that nobody imports is a typo, or a ban with nothing to guard. Write the name as the code writes it: with `.` in Java and C#, `/` in TypeScript and `::` in Rust",
            layer.name
        )));
    }
    Ok(Names::Read(packages))
}

/// The "waiting" line of the rule of `entry`, which is on trial and needs something that the
/// repository has not written yet (docs/design/packs.md, "A rule that arrives later").
fn waiting_line(entry: &EnabledRule) -> String {
    let pack = entry
        .rule
        .membership
        .map_or("", |membership| membership.pack);
    format!(
        "proctor: {pack}: {} is on trial and isn't running yet; it needs {WAITING_FOR}",
        entry.rule.id
    )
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
    Notes {
        files: noted,
        packages: Vec::new(),
    }
}

/// The file that an import leads to, and whether the import is type-only (which makes no arrow
/// for L2).
pub(crate) struct FollowedTarget {
    /// The file, from the top of the repository.
    pub(crate) file: String,
    /// True for a TypeScript `import type …` and `export type … from`.
    pub(crate) type_only: bool,
}

/// The file that each import of `source` names, in source order, for every import that proctor
/// follows to a file of `files`: the first pass of `proctor layers draft`, which needs only
/// where each import leads (docs/design/layers.md, "What 'depends on' means").
pub(crate) fn followed_targets(source: &Source, files: &BTreeSet<String>) -> Vec<FollowedTarget> {
    read_imports(source, files)
        .into_iter()
        .filter_map(|import| {
            import.target.map(|file| FollowedTarget {
                file,
                type_only: import.type_only,
            })
        })
        .collect()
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

/// The first pass of the rules that read package names: the names of each source in a layer, and
/// every name of every source, in a layer or not, with the language that wrote it. The second
/// is for the row of an entry that matches no import, which counts every checked file.
fn collect_packages<'a>(
    sources: &'a [Source],
    map: &'a LayerMap,
) -> (Vec<FilePackages<'a>>, HashSet<(Language, String)>) {
    let no_files = BTreeSet::new();
    let mut seen = HashSet::new();
    let mut noted = Vec::new();
    for source in sources {
        let names = read_package_names(source, &no_files);
        for name in &names {
            let _ = seen.insert((source.language, name.name.clone()));
        }
        if let Some(layer) = map.layer_of(&source.path) {
            noted.push(FilePackages {
                source,
                layer,
                names,
            });
        }
    }
    (noted, seen)
}

/// The names that the imports of `source` are written with, in source order
/// (docs/design/layers.md, "L3 `no-banned-package-import`"). `no_files` is the empty set of
/// files: no name is followed to a file.
fn read_package_names(source: &Source, no_files: &BTreeSet<String>) -> Vec<PackageName> {
    match source.language {
        Language::Rust => rust_package_paths(&source.text)
            .into_iter()
            .map(|found| PackageName {
                name: found.path,
                line: found.line,
                column: found.column,
                width: found.width,
                function: found.function,
            })
            .collect(),
        Language::TypeScript | Language::Tsx => {
            typescript_imports(&source.path, &source.text, no_files)
                .into_iter()
                .filter(|import| !is_relative(&import.specifier))
                .map(|import| PackageName {
                    name: import.specifier,
                    line: import.line,
                    column: import.column,
                    width: import.width,
                    function: import.function,
                })
                .collect()
        }
        Language::Java | Language::CSharp => package_imports(&source.path, &source.text)
            .into_iter()
            .map(|import| PackageName {
                width: first_line_width(&import.name),
                name: import.name,
                line: import.line,
                column: import.column,
                function: None,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of two pure functions: which of the rules that run follow imports. No run of
    //! the binary shows the answer alone, because a rule that reads package names ignores the
    //! `tsconfig` files that a wrong "yes" makes proctor read.

    use super::*;
    use crate::finding::Level;
    use crate::rules::REGISTRY;

    /// The rule `id` of the registry, running at `required`, on trial or not.
    fn enabled(id: &str, on_trial: bool) -> EnabledRule {
        let rule = REGISTRY
            .iter()
            .find(|rule| rule.id == id)
            .expect("the registry holds the rule");
        EnabledRule {
            rule,
            level: Level::Required,
            on_trial,
        }
    }

    const L1: &str = "no-undeclared-layer-import";
    const L2: &str = "no-layer-cycle";
    const L3: &str = "no-banned-package-import";
    const R1: &str = "no-swallowed-error";

    #[test]
    fn l1_and_l2_follow_imports_on_trial_or_not() {
        assert!(follows_imports(&[enabled(L1, false)]));
        assert!(follows_imports(&[enabled(L2, false)]));
        assert!(follows_imports(&[enabled(L2, true)]));
        assert!(follows_imports(&[enabled(R1, false), enabled(L1, true)]));
    }

    #[test]
    fn no_rule_that_runs_means_no_import_is_followed() {
        assert!(!follows_imports(&[]));
    }

    #[test]
    fn a_rule_that_reads_package_names_or_matches_a_pattern_follows_no_import() {
        assert!(!follows_imports(&[enabled(L3, false)]));
        assert!(!follows_imports(&[enabled(R1, false)]));
        assert!(!follows_imports(&[enabled(L3, false), enabled(R1, false)]));
    }

    #[test]
    fn only_a_rule_that_follows_imports_and_is_not_on_trial_was_asked_for() {
        assert!(asked_to_follow_imports(&[enabled(L1, false)]));
        assert!(asked_to_follow_imports(&[
            enabled(L2, true),
            enabled(L1, false)
        ]));
        assert!(!asked_to_follow_imports(&[enabled(L1, true)]));
        assert!(!asked_to_follow_imports(&[
            enabled(L2, true),
            enabled(L3, false)
        ]));
        assert!(!asked_to_follow_imports(&[enabled(R1, false)]));
        assert!(!asked_to_follow_imports(&[]));
    }
}
