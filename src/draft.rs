//! `proctor layers draft`: a first `[layers]` table, from the code as it is
//! (docs/design/layers.md, "Bootstrapping a repository"). The command reads and never writes a
//! file. It has one wording, for a person and for an agent.
//!
//! The work has two steps. A private function turns the list of files and the checked sources
//! into the text, and takes no input but those two. [`run`] finds both in the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::alias::{AliasError, AliasMap};
use crate::boundary;
use crate::check::{self, Report, Source};
use crate::config;
use crate::java_imports::{SourceRoots, source_roots};
use crate::java_projects::{JavaPart, JavaProject, java_projects};
use crate::language::Language;
use crate::layers::{ANY, is_name_character};
use crate::rules::no_layer_cycle::rule::{LeadsTo, spell_cycle};
use crate::tsconfig::TsconfigError;

/// The two fixed lines after the first one: who adopts a draft, and what to do to forbid an
/// import.
const FIXED_LINES: &str = "# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.\n# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.\n";

/// The folder names of the importing side of the naming mark: a layer whose folder has one of these
/// names doesn't usually import a layer whose folder is named in [`OUTER_FOLDERS`]
/// (docs/design/layers.md, "Two marks on an entry, and only two"). `proctor explain layers`
/// prints the list.
pub const INNER_FOLDERS: [&str; 3] = ["domain", "model", "entities"];

/// The folder names of the imported side of the naming mark. See [`INNER_FOLDERS`].
pub const OUTER_FOLDERS: [&str; 12] = [
    "web",
    "api",
    "http",
    "ui",
    "cli",
    "controllers",
    "handlers",
    "db",
    "storage",
    "persistence",
    "infrastructure",
    "infra",
];

/// The name of the layer of the files directly in a source root, and of the files directly in
/// the base package of a Java project.
const ROOT_LAYER: &str = "root";

/// The name of the layer of a Java test root.
const TEST_LAYER: &str = "test";

/// The folder of the source files of a Rust crate or a TypeScript package.
const SOURCE_FOLDER: &str = "src";

/// Run the command for the repository that holds `cwd`. It prints the same text for the same
/// repository, and exits 2 outside a git repository, over a `.proctor/config.toml` that is not
/// TOML or has a `[check]` table that `proctor check` refuses, and over a source file that cannot
/// be read. It reads nothing else of the configuration.
#[must_use]
pub fn run(cwd: &Path) -> Report {
    let Some(top_level) = config::top_level(cwd) else {
        return Report::failed(&config::NOT_A_REPOSITORY);
    };
    match Input::read(&top_level) {
        Ok(input) => Report {
            stdout: input.draft().text,
            stderr: String::new(),
            exit_code: 0,
        },
        Err(error) => Report::failed(&error),
    }
}

/// What a draft counts, for the `found` line of `proctor packs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// The checked Rust and TypeScript files that the draft covers.
    pub files: usize,
    /// The layers of the draft. At least 1: a draft with no layer has no summary.
    pub layers: usize,
    /// The arrows of the draft that carry the mark `on a cycle`.
    pub arrows_on_a_cycle: usize,
}

/// What `proctor layers draft` would find in the repository at `top_level`, counted and not
/// printed: `None` when there is nothing to draft. It stops over the same errors as the draft,
/// and the error is the text that the command prints after `proctor: error: `.
///
/// # Errors
///
/// The words of the error, when `.proctor/config.toml` is not TOML or holds a `[check]` table
/// that `proctor check` refuses, when git cannot list the files, or when a source file cannot be
/// read.
pub fn summary(top_level: &Path) -> Result<Option<Summary>, String> {
    Ok(Input::read(top_level)?.draft().summary)
}

/// What the draft reads from the repository: the files that git would commit, less those in a
/// hidden folder, the checked sources among them, and what the draft leaves out.
struct Input {
    files: Vec<String>,
    /// The checked Rust, TypeScript and Java files.
    sources: Vec<Source>,
    /// The number of checked C# files, which the draft leaves out.
    csharp: usize,
    /// What the `tsconfig` files say about the imports of the TypeScript files.
    aliases: AliasMap,
    /// The `tsconfig` files that stop the TypeScript files under them, in byte order of their
    /// paths.
    stopped: Vec<StoppedTsconfig>,
    /// The hidden folders that hold a file that git would commit, less those inside another
    /// hidden folder, in byte order.
    hidden_folders: Vec<String>,
}

impl Input {
    /// Read the repository at `top_level`.
    fn read(top_level: &Path) -> Result<Self, String> {
        let exclude = config::check_exclude(&config::repository_file(top_level))
            .map_err(|error| error.to_string())?;
        // A file in a hidden folder is never part of the draft: it is dropped here, once, so that
        // it counts for no layer, no root, no arrow, no `tsconfig` and no review line. The folder
        // is kept, because a folder layer above it takes it out with an `except` glob, unless a
        // nested root above it does.
        let mut files = Vec::new();
        let mut hidden_folders = BTreeSet::new();
        let committable = check::committable_files(top_level).map_err(|error| error.to_string())?;
        for file in &committable {
            match outermost_hidden_folder(file) {
                Some(folder) => {
                    let _ = hidden_folders.insert(folder);
                }
                None => files.push(file.clone()),
            }
        }
        // C# files are not drafted, so they are not read.
        let drafted: Vec<String> = files
            .iter()
            .filter(|file| {
                matches!(
                    Language::of_path(file),
                    Some(Language::Rust | Language::TypeScript | Language::Tsx | Language::Java)
                )
            })
            .cloned()
            .collect();
        let sources =
            check::sources(top_level, &drafted, &exclude).map_err(|error| error.to_string())?;
        let (aliases, stopped) = read_aliases(top_level, &committable, &sources)?;
        let csharp = files
            .iter()
            .filter(|file| {
                Language::of_path(file) == Some(Language::CSharp) && !exclude.matches(file)
            })
            .count();
        Ok(Self {
            files,
            sources,
            csharp,
            aliases,
            stopped,
            hidden_folders: hidden_folders.into_iter().collect(),
        })
    }

    /// The draft of what was read.
    fn draft(&self) -> Draft {
        draft(
            &self.files,
            &self.sources,
            self.csharp,
            &self.aliases,
            &self.stopped,
            &self.hidden_folders,
        )
    }
}

/// A `tsconfig*.json` that one of the rows of "When proctor can't read it" stops
/// (docs/design/ts-aliases.md). The draft leaves out the TypeScript files under it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct StoppedTsconfig {
    /// The file, from the top of the repository.
    path: String,
    /// What is wrong with it, as a sentence that names a file and ends with a full stop.
    reason: String,
}

/// The aliases of the TypeScript files of `sources`, and the `tsconfig` files that stop some of
/// them, one for each file, in byte order of the paths (docs/design/ts-aliases.md, "The
/// draft"). A folder that a row stops has no alias, and the draft leaves out the files under
/// the `tsconfig` that the row names: the nearest `tsconfig.json` for a chain that cannot be
/// read, and the file with the `"paths"` key for a key that no chain includes. `check.exclude`
/// does not apply to a `tsconfig`: it is not a source file.
///
/// `committable` is every file that git would commit, those in a hidden folder too: a `tsconfig`
/// chain can name a base in a hidden folder, as it can for `proctor check`.
///
/// A `tsconfig` that cannot be read at all is not a row: it is an error, and the draft stops with
/// it, as `proctor check` stops.
fn read_aliases(
    top_level: &Path,
    committable: &[String],
    sources: &[Source],
) -> Result<(AliasMap, Vec<StoppedTsconfig>), String> {
    let typescript: Vec<&str> = sources
        .iter()
        .filter(|source| is_typescript(&source.path))
        .map(|source| source.path.as_str())
        .collect();
    let file_set: BTreeSet<String> = committable.iter().cloned().collect();
    let (aliases, errors) = AliasMap::read_each_folder(&typescript, &file_set, |path| {
        fs::read(top_level.join(path))
    });
    let mut stopped: BTreeMap<String, String> = BTreeMap::new();
    for (folder, error) in errors {
        let (path, reason) = match error {
            AliasError::Chain(TsconfigError::Unreadable { .. }) => return Err(error.to_string()),
            AliasError::Chain(chain) => {
                let Some(nearest) = crate::tsconfig::governing(&folder, &file_set) else {
                    return Err(chain.to_string());
                };
                (nearest, format!("{chain}."))
            }
            AliasError::NotInChain { tsconfig, .. } => {
                let reason = format!(
                    "{tsconfig} sets \"paths\", and no tsconfig.json that governs these files reads it."
                );
                (tsconfig, reason)
            }
        };
        let _ = stopped.entry(path).or_insert(reason);
    }
    let stopped = stopped
        .into_iter()
        .map(|(path, reason)| StoppedTsconfig { path, reason })
        .collect();
    Ok((aliases, stopped))
}

/// The first hidden folder in the path of `file`, from the top of the repository: `app/.cache`
/// for `app/.cache/x/b.ts`. A folder is hidden when its name starts with `.`. The name of the
/// file itself does not count. `None` when no folder of the path is hidden, and then the file is
/// part of the draft.
fn outermost_hidden_folder(file: &str) -> Option<String> {
    let folder = folder_of(file);
    let mut end = 0;
    for name in folder.split('/') {
        end += name.len();
        if name.starts_with('.') {
            return Some(folder[..end].to_owned());
        }
        // The `/` after the name.
        end += 1;
    }
    None
}

/// True for a file of a TypeScript language, which a `tsconfig` covers.
fn is_typescript(file: &str) -> bool {
    matches!(
        Language::of_path(file),
        Some(Language::TypeScript | Language::Tsx)
    )
}

/// The folder that holds `file`, from the top of the repository: empty for the top itself.
fn folder_of(file: &str) -> &str {
    file.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// True when `file` is in `folder` or below it. The empty folder is the top of the repository.
fn is_under(file: &str, folder: &str) -> bool {
    folder.is_empty()
        || file
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// A TypeScript file that a stopped `tsconfig` covers. The draft leaves it out: its imports may
/// use aliases that proctor cannot read.
#[derive(Debug, Clone)]
struct AliasedFile {
    path: String,
    /// The folders of the stopped `tsconfig` files that cover the file, in byte order.
    tsconfig_folders: Vec<String>,
}

impl AliasedFile {
    /// The TypeScript files of `files` that one of `tsconfigs` covers.
    fn of(files: &[String], tsconfigs: &[String]) -> Vec<Self> {
        let folders: BTreeSet<&str> = tsconfigs.iter().map(|path| folder_of(path)).collect();
        files
            .iter()
            .filter(|file| is_typescript(file))
            .filter_map(|file| {
                let covering: Vec<String> = folders
                    .iter()
                    .filter(|folder| is_under(file, folder))
                    .map(|folder| (*folder).to_owned())
                    .collect();
                (!covering.is_empty()).then(|| Self {
                    path: file.clone(),
                    tsconfig_folders: covering,
                })
            })
            .collect()
    }

    /// The `except` glob that takes this file out of a layer whose folder is `layer_folder`, for
    /// each `tsconfig` that covers it: all the files with this file's ending, from the folder of
    /// the `tsconfig` when that is inside the layer's folder, and from the layer's folder when
    /// the `tsconfig` is above it.
    fn globs(&self, layer_folder: &str) -> Vec<String> {
        let ending = self.path.rsplit_once('.').map_or("", |(_, ending)| ending);
        self.tsconfig_folders
            .iter()
            .map(|folder| {
                let from = if is_under(folder, layer_folder) {
                    folder.as_str()
                } else {
                    layer_folder
                };
                if from.is_empty() {
                    format!("**/*.{ending}")
                } else {
                    format!("{}/**/*.{ending}", glob_of(from))
                }
            })
            .collect()
    }
}

/// The text of the draft. `files` is every file that git would commit, and `sources` the
/// checked Rust, TypeScript and Java files among them. The draft covers the sources, and each
/// file that one of them imports (a JavaScript file, or a file that `check.exclude` skips), so
/// that no import of the draft leads outside the map. `csharp` is the number of checked C#
/// files, which the draft leaves out, `path_aliases` what the `tsconfig` files say about the
/// imports of TypeScript files, `stopped` the `tsconfig*.json` files that a row of "When proctor
/// can't read it" stops (the TypeScript files under them are left out), and `hidden_folders` the
/// hidden folders that hold a file of the repository. A folder layer above one takes it out with
/// an `except` glob, unless a nested root above it does. A Java file that gives no source root
/// is left out too (docs/design/java-draft.md).
fn draft(
    files: &[String],
    sources: &[Source],
    csharp: usize,
    path_aliases: &AliasMap,
    stopped: &[StoppedTsconfig],
    hidden_folders: &[String],
) -> Draft {
    let file_set: BTreeSet<String> = files.iter().cloned().collect();
    let tsconfigs: Vec<String> = stopped.iter().map(|stopped| stopped.path.clone()).collect();
    let aliased = AliasedFile::of(files, &tsconfigs);
    // The source roots come from the checked Java files, as for `proctor check`. A Java file in
    // a hidden folder is not read, so it gives no root.
    let java_roots = source_roots(
        sources
            .iter()
            .filter(|source| source.language == Language::Java)
            .map(|source| (source.path.as_str(), source.text.as_str())),
    );
    // A Java file that gives no root has no package path to cut, so it is in no layer.
    let rootless_java: Vec<String> = sources
        .iter()
        .filter(|source| {
            source.language == Language::Java && java_roots.of_file(&source.path).is_none()
        })
        .map(|source| source.path.clone())
        .collect();
    let left_out: BTreeSet<&str> = aliased
        .iter()
        .map(|file| file.path.as_str())
        .chain(rootless_java.iter().map(String::as_str))
        .collect();
    let drafted: Vec<&Source> = sources
        .iter()
        .filter(|source| !left_out.contains(source.path.as_str()))
        .collect();
    let mut covered: BTreeSet<&str> = drafted.iter().map(|source| source.path.as_str()).collect();
    let mut arrows: Vec<FileArrow<'_>> = Vec::new();
    let targets: Vec<(&Source, Vec<boundary::FollowedTarget>)> = drafted
        .iter()
        .map(|source| {
            (
                *source,
                boundary::followed_targets(source, &file_set, path_aliases, &java_roots),
            )
        })
        .collect();
    for (source, targets) in &targets {
        for target in targets {
            if left_out.contains(target.file.as_str()) {
                continue;
            }
            // The target is one of `files`: find the copy that the set owns, for its lifetime.
            if let Some(file) = file_set.get(&target.file) {
                let _ = covered.insert(file);
                arrows.push(FileArrow {
                    from: &source.path,
                    to: file,
                    type_only: target.type_only,
                });
            }
        }
    }

    let java = JavaLayout::of(&covered, &java_roots);
    let base_lines = base_lines(&java.projects);
    let left_out = LeftOut {
        aliased: aliased.clone(),
        hidden_folders: hidden_folders.to_vec(),
        rootless_java: rootless_java.clone(),
    };
    let places = Places::of(&covered, &file_set, java, left_out);
    let layers = places.layers();
    let (imports, arrows_on_a_cycle) = places.imports(&arrows);
    let table = |layer: &DraftLayer| layer.render(&imports);
    let tables: Vec<String> = layers.iter().map(table).collect();

    let mut text = format!(
        "# proctor layers draft: {}, with the imports as they are today.\n{FIXED_LINES}",
        counted(layers.len(), "layer", "layers")
    );
    let left_out_lines = LeftOutLines {
        rootless_java: rootless_java.len(),
        csharp,
        aliases: alias_review_lines(&aliased, stopped),
    };
    for line in review_lines(&layers, base_lines, left_out_lines) {
        text.push_str(&line);
        text.push('\n');
    }
    for table in tables {
        text.push('\n');
        text.push_str(&table);
    }
    let summary = (!layers.is_empty()).then_some(Summary {
        files: drafted
            .iter()
            .filter(|source| source.language != Language::Java)
            .count(),
        layers: layers.len(),
        arrows_on_a_cycle,
    });
    Draft { text, summary }
}

/// The text of a draft, and what it counts.
struct Draft {
    text: String,
    /// `None` when the draft has no layer.
    summary: Option<Summary>,
}

/// An import that exists today: the file that holds it, the file that it leads to, and whether it
/// is type-only (which makes no arrow for L2).
struct FileArrow<'a> {
    from: &'a str,
    to: &'a str,
    type_only: bool,
}

/// "1 layer", "2 layers": `count` with the word of its number.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// What the `# review:` lines say the draft leaves out.
struct LeftOutLines {
    /// The number of checked Java files that give no source root.
    rootless_java: usize,
    /// The number of checked C# files.
    csharp: usize,
    /// The lines about `tsconfig` files that a row stops.
    aliases: Vec<String>,
}

/// The `# review:` lines of the top of the draft, in the order of the design's table, each one
/// without a line break. `base_lines` are the lines of the base packages of the Java projects
/// (docs/design/java-draft.md, "The lines at the top"), which come after the lines of the `root`
/// layers.
fn review_lines(
    layers: &[DraftLayer],
    base_lines: Vec<String>,
    left_out: LeftOutLines,
) -> Vec<String> {
    let mut lines = Vec::new();
    if layers.is_empty() && left_out.aliases.is_empty() {
        lines.push(
            "# review: no Rust, TypeScript or Java files, so there is nothing to draft.".to_owned(),
        );
    }
    if layers.len() == 1 {
        lines.push(
            "# review: one layer only. A map needs two, and proctor doesn't invent folders."
                .to_owned(),
        );
    }
    for layer in layers {
        if let Some(RootLine { files, folders }) = &layer.root_line {
            let (number, verb) = match files {
                1 => ("1 file sits".to_owned(), "is"),
                many => (format!("{many} files sit"), "are"),
            };
            lines.push(format!(
                "# review: {number} directly in {} and {verb} one layer, {}.",
                spoken_list(folders),
                layer.name
            ));
        }
    }
    lines.extend(base_lines);
    match left_out.rootless_java {
        0 => {}
        1 => lines.push(
            "# review: 1 Java file isn't in this draft: its folder doesn't end in its package, or it has no package."
                .to_owned(),
        ),
        count => lines.push(format!(
            "# review: {count} Java files aren't in this draft: their folder doesn't end in their package, or they have no package."
        )),
    }
    match left_out.csharp {
        0 => {}
        1 => lines.push(
            "# review: 1 C# file isn't in this draft. Its layer is written by hand.".to_owned(),
        ),
        count => lines.push(format!(
            "# review: {count} C# files aren't in this draft. Their layers are written by hand."
        )),
    }
    lines.extend(left_out.aliases);
    lines
}

/// The `# review:` line of the base package of each Java project that has main roots, in the
/// byte order of its first main root (docs/design/java-draft.md, "The lines at the top").
fn base_lines(projects: &[JavaProject]) -> Vec<String> {
    let mut with_base: Vec<(&JavaProject, &[String])> = projects
        .iter()
        .filter_map(|project| Some((project, project.base.as_deref()?)))
        .collect();
    with_base
        .sort_by(|(left, _), (right, _)| left.main_roots.first().cmp(&right.main_roots.first()));
    with_base
        .into_iter()
        .map(|(project, base)| {
            let roots: Vec<String> = project
                .main_roots
                .iter()
                .map(|root| spoken_folder(&java_folder(root, &[])))
                .collect();
            let verb = if roots.len() == 1 { "holds" } else { "hold" };
            let roots = spoken_list(&roots);
            if base.is_empty() {
                format!(
                    "# review: {roots} {verb} no common package; each package at its top is a layer."
                )
            } else {
                format!(
                    "# review: {roots} {verb} the base package {}; each package directly under it is a layer.",
                    base.join(".")
                )
            }
        })
        .collect()
}

/// `items` as a list in words: `a`, `a and b`, `a, b and c`.
fn spoken_list(items: &[String]) -> String {
    match items.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The `# review:` line of each of `stopped`, in byte order of the paths. Each `tsconfig`
/// covers at least one TypeScript file of `aliased`: [`read_aliases`] gives no other.
fn alias_review_lines(aliased: &[AliasedFile], stopped: &[StoppedTsconfig]) -> Vec<String> {
    let mut stopped: Vec<&StoppedTsconfig> = stopped.iter().collect();
    stopped.sort_by(|left, right| left.path.cmp(&right.path));
    stopped
        .into_iter()
        .map(|StoppedTsconfig { path, reason }| {
            let folder = folder_of(path);
            let count = aliased
                .iter()
                .filter(|file| is_under(&file.path, folder))
                .count();
            let (number, verb) = match count {
                1 => ("1 TypeScript file".to_owned(), "isn't"),
                many => (format!("{many} TypeScript files"), "aren't"),
            };
            format!(
                "# review: {reason} The {number} under {} {verb} in this draft.",
                spoken_folder(folder)
            )
        })
        .collect()
}

/// How a `# review:` line says where `folder` is: the folder with a `/`, or `the top of the
/// repository` for the empty folder.
fn spoken_folder(folder: &str) -> String {
    if folder.is_empty() {
        "the top of the repository".to_owned()
    } else {
        format!("{folder}/")
    }
}

/// A source root: the nearest folder named `src` above a file, or the top of the repository
/// when there is none.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Root(
    /// The folder from the top of the repository with `/` between folders, or empty for the
    /// top itself.
    String,
);

impl Root {
    /// The root of `file`.
    fn of(file: &str) -> Self {
        let Some((folder, _)) = file.rsplit_once('/') else {
            return Self(String::new());
        };
        let mut nearest = None;
        let mut end = 0;
        for name in folder.split('/') {
            end += name.len();
            if name == SOURCE_FOLDER {
                nearest = Some(end);
            }
            // The `/` after the name.
            end += 1;
        }
        Self(nearest.map_or_else(String::new, |end| file[..end].to_owned()))
    }

    /// The first folder of `file` below the root, or `None` for a file directly in the root.
    /// `file` is in this root.
    fn folder_of<'f>(&self, file: &'f str) -> Option<&'f str> {
        let below = file.get(self.0.len()..)?.trim_start_matches('/');
        below.split_once('/').map(|(folder, _)| folder)
    }

    /// The path `below` in this root, from the top of the repository.
    fn join(&self, below: &str) -> String {
        if self.0.is_empty() {
            below.to_owned()
        } else {
            format!("{}/{below}", self.0)
        }
    }

    /// The label that a layer takes in front of its name when another root has a layer of the
    /// same name: the name of the folder that holds its `src`, `src` for a `src` at the top of
    /// the repository, and `top` for the top itself.
    fn label(&self) -> String {
        if self.0.is_empty() {
            return "top".to_owned();
        }
        let holder = self.0.rsplit('/').nth(1).unwrap_or(SOURCE_FOLDER);
        layer_name_of(holder)
    }
}

/// What a layer of the draft is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum LayerKey {
    /// A layer of Rust and TypeScript files.
    Source(SourceKey),
    /// One part of a Java project (docs/design/java-draft.md, "Where the draft cuts").
    Java {
        /// The folder of the project, as [`JavaProject::folder`] writes it.
        project: String,
        part: JavaPart,
    },
}

impl LayerKey {
    /// The name that the layer has when no other layer shares it.
    fn plain_name(&self) -> String {
        match self {
            Self::Source(key) => key.plain_name(),
            Self::Java { part, .. } => match part {
                JavaPart::Base => ROOT_LAYER.to_owned(),
                JavaPart::Package(name) => layer_name_of(name),
                JavaPart::Test(_) => TEST_LAYER.to_owned(),
            },
        }
    }

    /// What the layer belongs to: two layers that share a name and belong to different owners
    /// each take the label of their owner.
    fn owner(&self) -> Owner<'_> {
        match self {
            Self::Source(key) => Owner::Root(&key.root),
            Self::Java { project, .. } => Owner::Project(project),
        }
    }

    /// The label that the layer takes in front of its name when a layer of another owner has the
    /// same name: the label of its root, or the name of the folder of its Java project, and `top`
    /// for a project at the top of the repository.
    fn label(&self) -> String {
        match self {
            Self::Source(key) => key.root.label(),
            Self::Java { project, .. } => {
                let folder = project.strip_suffix('/').unwrap_or(project);
                match folder.rsplit('/').next() {
                    Some(name) if !name.is_empty() => layer_name_of(name),
                    _ => "top".to_owned(),
                }
            }
        }
    }

    /// True for a layer of the files directly in a folder: a Rust or TypeScript root, or the
    /// base package of a Java project. Such a layer gets a `# review:` line.
    fn is_root_layer(&self) -> bool {
        matches!(
            self,
            Self::Source(SourceKey { folder: None, .. })
                | Self::Java {
                    part: JavaPart::Base,
                    ..
                }
        )
    }

    /// The name of the folder that the naming mark reads: the folder of a Rust or TypeScript
    /// layer, or the package of a Java layer. `None` for the other layers.
    fn mark_folder(&self) -> Option<&str> {
        match self {
            Self::Source(key) => key.folder.as_deref(),
            Self::Java {
                part: JavaPart::Package(name),
                ..
            } => Some(name),
            Self::Java { .. } => None,
        }
    }
}

/// `folder` as the name of a layer: a character besides ASCII letters, digits, `-` and `_`
/// becomes `-`, and the folder `any` becomes `any-folder`, because no layer is named `any`.
fn layer_name_of(folder: &str) -> String {
    let name: String = folder
        .chars()
        .map(|character| {
            if is_name_character(character) {
                character
            } else {
                '-'
            }
        })
        .collect();
    if name == ANY {
        format!("{ANY}-folder")
    } else {
        name
    }
}

/// What a layer belongs to, for its label.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Owner<'k> {
    /// A Rust or TypeScript source root.
    Root(&'k Root),
    /// A Java project, by its folder.
    Project(&'k str),
}

/// What a layer of Rust and TypeScript files is: the files directly in a source root, or the
/// files of one folder of the root, at any depth.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SourceKey {
    root: Root,
    /// The folder, or `None` for the files directly in the root.
    folder: Option<String>,
}

impl SourceKey {
    /// The layer of `file`, before the first file of a Rust module is moved to its folder.
    fn of(file: &str) -> Self {
        let root = Root::of(file);
        let folder = root.folder_of(file).map(str::to_owned);
        Self { root, folder }
    }

    /// The name that the layer has when no other layer shares it.
    fn plain_name(&self) -> String {
        self.folder
            .as_deref()
            .map_or_else(|| ROOT_LAYER.to_owned(), layer_name_of)
    }

    /// The folder that the glob of the layer covers.
    fn area(&self) -> Area {
        match &self.folder {
            Some(folder) => Area::Under(self.root.join(folder)),
            None => Area::DirectlyIn(self.root.0.clone()),
        }
    }
}

/// A folder that one glob of a layer covers, from the top of the repository with `/` between
/// folders and none at the end.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Area {
    /// The files in the folder, at any depth. The folder is never the top of the repository.
    Under(String),
    /// The files directly in the folder. The empty folder is the top of the repository.
    DirectlyIn(String),
}

impl Area {
    /// The folder.
    fn folder(&self) -> &str {
        match self {
            Self::Under(folder) | Self::DirectlyIn(folder) => folder,
        }
    }

    /// The glob of the area: `<folder>/**`, or `<folder>/*` (`*` for the top of the repository).
    fn glob(&self) -> String {
        match self {
            Self::Under(folder) => format!("{}/**", glob_of(folder)),
            Self::DirectlyIn(folder) if folder.is_empty() => "*".to_owned(),
            Self::DirectlyIn(folder) => format!("{}/*", glob_of(folder)),
        }
    }

    /// True when the glob of the area matches `path`.
    fn holds(&self, path: &str) -> bool {
        match self {
            Self::Under(folder) => is_under(path, folder),
            Self::DirectlyIn(folder) => folder_of(path) == folder,
        }
    }
}

/// `root`, a Java source root as a prefix of the paths under it, joined with the folders of
/// `parts`, as a folder with no `/` at the end: `api/src/main/java/com/acme` for
/// `api/src/main/java/` and `["com", "acme"]`.
fn java_folder(root: &str, parts: &[String]) -> String {
    let mut folder = root.strip_suffix('/').unwrap_or(root).to_owned();
    for part in parts {
        if !folder.is_empty() {
            folder.push('/');
        }
        folder.push_str(part);
    }
    folder
}

/// The Java layers of the draft: each Java project, and the layer of each covered Java file
/// (docs/design/java-draft.md, "Where the draft cuts").
struct JavaLayout {
    /// The projects, in the byte order of their folders.
    projects: Vec<JavaProject>,
    /// The layer of each covered Java file that is in a part of a project.
    layer_of: Vec<(String, LayerKey)>,
    /// The areas of each Java layer: one for each root of the project that holds a file of it.
    areas: BTreeMap<LayerKey, BTreeSet<Area>>,
    /// The source root of each covered Java file, each once, as a folder.
    roots: BTreeSet<String>,
}

impl JavaLayout {
    /// The layout of the Java files of `covered`. `roots` are the source roots of the checked
    /// Java files. A covered Java file that no read file gave a root for (a file that
    /// `check.exclude` skips, which a drafted file imports) is in the longest root that holds it:
    /// an import finds a Java file under a root only.
    fn of(covered: &BTreeSet<&str>, roots: &SourceRoots) -> Self {
        let placed: Vec<(&str, &str, Vec<String>)> = covered
            .iter()
            .filter(|file| Language::of_path(file) == Some(Language::Java))
            .filter_map(|file| {
                let root = roots.of_file(file).or_else(|| {
                    roots
                        .iter()
                        .filter(|root| file.starts_with(root))
                        .max_by_key(|root| root.len())
                })?;
                Some((*file, root, package_below(file, root)))
            })
            .collect();
        let projects = java_projects(
            placed
                .iter()
                .map(|(_, root, package)| (*root, package.as_slice())),
        );
        let mut layer_of = Vec::new();
        let mut areas: BTreeMap<LayerKey, BTreeSet<Area>> = BTreeMap::new();
        for (file, root, package) in &placed {
            // `java_projects` was given each placed file, and leaves out a root in a hidden
            // folder only, which the draft does not read: so a project has a part for each file.
            // A file in no part is in no layer, as a file that the draft does not cover.
            let Some((project, part)) = projects
                .iter()
                .find_map(|project| Some((project, project.part_of(root, package)?)))
            else {
                continue;
            };
            let base = project.base.as_deref().unwrap_or_default();
            let area = match &part {
                JavaPart::Base => Area::DirectlyIn(java_folder(root, base)),
                JavaPart::Package(name) => Area::Under(java_folder(
                    root,
                    &[base, std::slice::from_ref(name)].concat(),
                )),
                JavaPart::Test(test_root) => Area::Under(java_folder(test_root, &[])),
            };
            let key = LayerKey::Java {
                project: project.folder.clone(),
                part,
            };
            let _ = areas.entry(key.clone()).or_default().insert(area);
            layer_of.push(((*file).to_owned(), key));
        }
        Self {
            roots: placed
                .iter()
                .map(|(_, root, _)| java_folder(root, &[]))
                .collect(),
            projects,
            layer_of,
            areas,
        }
    }
}

/// The parts of the package path of `file` below its Java source root `root`: its folders
/// between the root and its name.
fn package_below(file: &str, root: &str) -> Vec<String> {
    let mut parts: Vec<String> = file
        .get(root.len()..)
        .unwrap_or_default()
        .split('/')
        .map(str::to_owned)
        .collect();
    // The last part is the name of the file.
    let _ = parts.pop();
    parts
}

/// What the draft leaves out, which the `except` of a layer takes out of its globs.
struct LeftOut {
    /// The TypeScript files under a stopped `tsconfig`.
    aliased: Vec<AliasedFile>,
    /// The hidden folders that hold a file of the repository. A folder layer above one takes it
    /// out with an `except` glob, unless a nested root above it does.
    hidden_folders: Vec<String>,
    /// The checked Java files that give no source root.
    rootless_java: Vec<String>,
}

/// The layer of each file of the draft.
struct Places {
    layer_of: BTreeMap<String, LayerKey>,
    /// The first file of each Rust folder layer that has one: `src/web.rs` for the folder
    /// `src/web/`.
    first_files: BTreeMap<SourceKey, String>,
    /// The names of the layers.
    names: BTreeMap<LayerKey, String>,
    /// The number of files of each layer of the files directly in a folder, less the first
    /// files that moved to a folder.
    in_root: BTreeMap<LayerKey, usize>,
    /// The source roots that hold a file of the draft, Rust, TypeScript and Java, each as a
    /// folder.
    roots: BTreeSet<String>,
    /// The areas of each Java layer.
    java_areas: BTreeMap<LayerKey, BTreeSet<Area>>,
    /// What the draft leaves out.
    left_out: LeftOut,
}

impl Places {
    /// Place each file of `covered`: a Java file as `java` places it, and each other file by its
    /// source root. `files` is every file that the repository would commit: the first file of a
    /// module is one of them, also when it is not in `covered`.
    fn of(
        covered: &BTreeSet<&str>,
        files: &BTreeSet<String>,
        java: JavaLayout,
        left_out: LeftOut,
    ) -> Self {
        let mut layer_of: BTreeMap<String, LayerKey> = covered
            .iter()
            .filter(|file| Language::of_path(file) != Some(Language::Java))
            .map(|file| ((*file).to_owned(), LayerKey::Source(SourceKey::of(file))))
            .collect();
        let folders: BTreeSet<SourceKey> = layer_of
            .values()
            .filter_map(|key| match key {
                LayerKey::Source(key) if key.folder.is_some() => Some(key.clone()),
                _ => None,
            })
            .collect();
        // In Rust, the first file of a module sits beside its folder: `src/web.rs` for `src/web/`.
        let mut first_files = BTreeMap::new();
        for key in folders {
            let Some(folder) = &key.folder else {
                continue;
            };
            let first_file = key.root.join(&format!("{folder}.rs"));
            if files.contains(&first_file) {
                if let Some(place) = layer_of.get_mut(&first_file) {
                    *place = LayerKey::Source(key.clone());
                }
                let _ = first_files.insert(key, first_file);
            }
        }
        let mut roots: BTreeSet<String> = layer_of
            .values()
            .filter_map(|key| match key {
                LayerKey::Source(key) => Some(key.root.0.clone()),
                LayerKey::Java { .. } => None,
            })
            .collect();
        roots.extend(java.roots);
        layer_of.extend(java.layer_of);
        let mut in_root: BTreeMap<LayerKey, usize> = BTreeMap::new();
        for key in layer_of.values().filter(|key| key.is_root_layer()) {
            *in_root.entry(key.clone()).or_default() += 1;
        }
        let mut places = Self {
            layer_of,
            first_files,
            names: BTreeMap::new(),
            in_root,
            roots,
            java_areas: java.areas,
            left_out,
        };
        let keys: BTreeSet<LayerKey> = places.layer_of.values().cloned().collect();
        places.names = names_of(&keys, |key| {
            places.paths(key).into_iter().next().unwrap_or_default()
        });
        places
    }

    /// The layers of the draft, in the byte order of their names.
    fn layers(&self) -> Vec<DraftLayer> {
        let mut layers: Vec<DraftLayer> = self
            .names
            .iter()
            .map(|(key, name)| self.layer(key, name))
            .collect();
        layers.sort_by(|a, b| a.name.cmp(&b.name));
        layers
    }

    /// The areas of the layer of `key`, in byte order.
    fn areas(&self, key: &LayerKey) -> Vec<Area> {
        match key {
            LayerKey::Source(key) => vec![key.area()],
            LayerKey::Java { .. } => self
                .java_areas
                .get(key)
                .map(|areas| areas.iter().cloned().collect())
                .unwrap_or_default(),
        }
    }

    /// The `paths` globs of the layer of `key`: the first file of a Rust module when the layer
    /// has one, and then the glob of each area.
    fn paths(&self, key: &LayerKey) -> Vec<String> {
        let first_file = match key {
            LayerKey::Source(key) => self.first_files.get(key).map(|file| glob_of(file)),
            LayerKey::Java { .. } => None,
        };
        first_file
            .into_iter()
            .chain(self.areas(key).iter().map(Area::glob))
            .collect()
    }

    /// The layer of `key`, with the name `name`.
    fn layer(&self, key: &LayerKey, name: &str) -> DraftLayer {
        let areas = self.areas(key);
        let mut except = BTreeSet::new();
        // The layer of the files directly in a Rust or TypeScript root takes out the first files
        // of the folders of the root, which are in the layers of those folders.
        if let LayerKey::Source(SourceKey { root, folder: None }) = key {
            except.extend(
                self.first_files
                    .iter()
                    .filter(|(folder, _)| folder.root == *root)
                    .map(|(_, file)| glob_of(file)),
            );
        }
        for area in &areas {
            except.extend(self.taken_out(area));
        }
        DraftLayer {
            name: name.to_owned(),
            paths: self.paths(key),
            except: except.into_iter().collect(),
            root_line: key.is_root_layer().then(|| RootLine {
                files: self.in_root.get(key).copied().unwrap_or(0),
                folders: areas
                    .iter()
                    .map(|area| spoken_folder(area.folder()))
                    .collect(),
            }),
        }
    }

    /// The `except` globs that the glob of `area` needs, so that the layer holds no file of
    /// another layer and no file that the draft leaves out.
    fn taken_out(&self, area: &Area) -> Vec<String> {
        // A folder takes out each source root inside it, so that no file is in two layers.
        let nested = match area {
            Area::Under(folder) => self.nested_roots(folder),
            Area::DirectlyIn(_) => Vec::new(),
        };
        let mut globs: Vec<String> = nested
            .iter()
            .map(|root| format!("{}/**", glob_of(root)))
            .collect();
        // The other globs take out what the glob of the area matches and that root does not
        // hold.
        let in_area =
            |path: &str| area.holds(path) && !nested.iter().any(|root| is_under(path, root));
        // Each TypeScript file that the draft leaves out.
        for file in &self.left_out.aliased {
            if in_area(&file.path) {
                globs.extend(file.globs(area.folder()));
            }
        }
        // Each Java file that gives no root.
        globs.extend(
            self.left_out
                .rootless_java
                .iter()
                .filter(|file| in_area(file))
                .map(|file| glob_of(file)),
        );
        // Each hidden folder inside a folder, which the draft leaves out. A hidden folder
        // directly in a root needs none, and one in a nested root is under that root's glob
        // above.
        if let Area::Under(_) = area {
            globs.extend(
                self.left_out
                    .hidden_folders
                    .iter()
                    .filter(|hidden| in_area(hidden))
                    .map(|hidden| format!("{}/**", glob_of(hidden))),
            );
        }
        globs
    }

    /// The source roots inside `folder`, less those inside another one of them.
    fn nested_roots(&self, folder: &str) -> Vec<&str> {
        let inside: Vec<&str> = self
            .roots
            .iter()
            .map(String::as_str)
            .filter(|root| is_under(root, folder))
            .collect();
        inside
            .iter()
            .filter(|root| {
                !inside
                    .iter()
                    .any(|other| other != *root && is_under(root, other))
            })
            .copied()
            .collect()
    }

    /// For each layer, the layers that its files import, in the byte order of the names, each
    /// with its marks, and the number of entries with the mark `on a cycle`. `arrows` are the
    /// imports that exist today.
    fn imports(&self, arrows: &[FileArrow<'_>]) -> (Imports, usize) {
        let mut imports: Imports = BTreeMap::new();
        // The arrows that L2 draws: a type-only import makes none.
        let mut leads_to: LeadsTo<'_> = BTreeMap::new();
        for arrow in arrows {
            let (Some(from), Some(to)) =
                (self.layer_of.get(arrow.from), self.layer_of.get(arrow.to))
            else {
                continue;
            };
            if from == to {
                continue;
            }
            let (from, to) = (&self.names[from], &self.names[to]);
            let _ = imports
                .entry(from.clone())
                .or_default()
                .entry(to.clone())
                .or_default();
            if !arrow.type_only {
                let _ = leads_to
                    .entry(from.as_str())
                    .or_default()
                    .insert(to.as_str());
            }
        }
        let folders: BTreeMap<&str, &str> = self
            .names
            .iter()
            .filter_map(|(key, name)| Some((name.as_str(), key.mark_folder()?)))
            .collect();
        let mut on_a_cycle = 0;
        for (from, entries) in &mut imports {
            for (to, marks) in entries {
                // An import that makes no arrow (a type-only one) is on no cycle.
                let draws_arrow = leads_to
                    .get(from.as_str())
                    .is_some_and(|leads| leads.contains(to.as_str()));
                if draws_arrow && let Some(cycle) = spell_cycle(&leads_to, from, to) {
                    marks.push(format!("on a cycle: {cycle}"));
                    on_a_cycle += 1;
                }
                if let (Some(inner), Some(outer)) =
                    (folders.get(from.as_str()), folders.get(to.as_str()))
                    && is_unusual(inner, outer)
                {
                    marks.push(format!(
                        "a layer named `{from}` doesn't usually import one named `{to}`"
                    ));
                }
            }
        }
        (imports, on_a_cycle)
    }
}

/// For each layer, by name, the layers that it imports, each with the marks of its entry.
type Imports = BTreeMap<String, BTreeMap<String, Vec<String>>>;

/// True when a layer whose folder is `inner` doesn't usually import a layer whose folder is
/// `outer`: the first is on [`INNER_FOLDERS`] and the second on [`OUTER_FOLDERS`], as whole
/// folder names in any letter case.
fn is_unusual(inner: &str, outer: &str) -> bool {
    let named =
        |list: &[&str], folder: &str| list.iter().any(|name| name.eq_ignore_ascii_case(folder));
    named(&INNER_FOLDERS, inner) && named(&OUTER_FOLDERS, outer)
}

/// The final name of each layer of `keys`. Two layers that share a name each take the label of
/// their owner (a source root or a Java project) when their owners differ. Layers that still
/// share a name get `-2`, `-3`, in the byte order of their first glob, which `first_glob` gives,
/// and the first keeps the plain name. A name that a number would make is never the name of
/// another layer.
fn names_of(
    keys: &BTreeSet<LayerKey>,
    first_glob: impl Fn(&LayerKey) -> String,
) -> BTreeMap<LayerKey, String> {
    let mut by_plain: BTreeMap<String, Vec<&LayerKey>> = BTreeMap::new();
    for key in keys {
        by_plain.entry(key.plain_name()).or_default().push(key);
    }
    let mut by_name: BTreeMap<String, Vec<&LayerKey>> = BTreeMap::new();
    for (plain, group) in by_plain {
        let owners: BTreeSet<Owner<'_>> = group.iter().map(|key| key.owner()).collect();
        for key in group {
            let name = if owners.len() > 1 {
                format!("{}-{plain}", key.label())
            } else {
                plain.clone()
            };
            by_name.entry(name).or_default().push(key);
        }
    }
    let mut taken: BTreeSet<String> = by_name.keys().cloned().collect();
    let mut names = BTreeMap::new();
    for (name, mut group) in by_name {
        group.sort_by_key(|key| first_glob(key));
        let mut number = 2;
        for (index, key) in group.into_iter().enumerate() {
            if index == 0 {
                let _ = names.insert(key.clone(), name.clone());
                continue;
            }
            let numbered = loop {
                let candidate = format!("{name}-{number}");
                number += 1;
                if taken.insert(candidate.clone()) {
                    break candidate;
                }
            };
            let _ = names.insert(key.clone(), numbered);
        }
    }
    names
}

/// `path` as a glob that matches that path and no other: each character that a glob reads
/// (`*`, `?`, `[`, `{`, `}` and `\`) is written as a class of its own, so a folder `[id]` is not a
/// class of the letters `i` and `d`.
fn glob_of(path: &str) -> String {
    path.chars()
        .map(|character| match character {
            '*' | '?' | '[' | '{' | '}' | '\\' => format!("[{character}]"),
            other => other.to_string(),
        })
        .collect()
}

/// One layer of the draft.
struct DraftLayer {
    name: String,
    /// The globs of `paths`, as the file writes them.
    paths: Vec<String>,
    /// The globs of `except`, in byte order.
    except: Vec<String>,
    /// What the `# review:` line of a layer of the files directly in a folder says. `None` for
    /// the other layers.
    root_line: Option<RootLine>,
}

/// What the `# review:` line of a layer of the files directly in a folder says.
struct RootLine {
    /// The number of files of the layer.
    files: usize,
    /// The folders that hold them, as a `# review:` line says each one.
    folders: Vec<String>,
}

impl DraftLayer {
    /// The table of the layer, with `imports` the layers that each layer imports. It ends with a
    /// line break and holds no blank line.
    fn render(&self, imports: &Imports) -> String {
        let mut lines = vec![
            format!("[layers.{}]", self.name),
            format!("paths = {}", string_list(&self.paths)),
        ];
        if !self.except.is_empty() {
            lines.push(format!("except = {}", string_list(&self.except)));
        }
        match imports.get(&self.name) {
            None => lines.push("may-import = []".to_owned()),
            Some(names) => {
                lines.push("may-import = [".to_owned());
                lines.extend(names.iter().map(|(name, marks)| entry_line(name, marks)));
                lines.push("]".to_owned());
            }
        }
        lines
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect()
    }
}

/// The line of one entry of a `may-import` list: the name, its comma, and the `# review:` comment
/// that holds its `marks` joined by `; ` when it has any.
fn entry_line(name: &str, marks: &[String]) -> String {
    let entry = format!("  {},", toml_string(name));
    if marks.is_empty() {
        entry
    } else {
        format!("{entry}  # review: {}", marks.join("; "))
    }
}

/// `values` as a TOML list of text on one line.
fn string_list(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| toml_string(value)).collect();
    format!("[{}]", items.join(", "))
}

/// `value` as TOML text, with the escapes that TOML needs.
fn toml_string(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}

#[cfg(test)]
mod tests {
    //! Unit tests of pure functions: a file name with a character that is not ASCII is not
    //! safe to make on every file system, so the binary cannot be driven with one.

    use super::*;

    #[test]
    fn each_character_that_a_name_cannot_hold_is_one_hyphen_and_not_each_byte() {
        assert_eq!(layer_name_of("Ünï"), "-n-");
        assert_eq!(layer_name_of("a.b c"), "a-b-c");
        assert_eq!(layer_name_of("Keep_this-9"), "Keep_this-9");
    }

    #[test]
    fn only_the_whole_word_any_is_changed() {
        assert_eq!(layer_name_of("any"), "any-folder");
        assert_eq!(layer_name_of("Any"), "Any");
        assert_eq!(layer_name_of("anyone"), "anyone");
    }

    #[test]
    fn the_root_of_a_file_is_its_nearest_src_folder_and_the_top_when_there_is_none() {
        assert_eq!(Root::of("src/a.rs").0, "src");
        assert_eq!(Root::of("a.rs").0, "");
        assert_eq!(Root::of("tests/a.rs").0, "");
        assert_eq!(Root::of("src/web/src/a.rs").0, "src/web/src");
        assert_eq!(
            Root::of("packages/orders/src/domain/a.ts").0,
            "packages/orders/src"
        );
        assert_eq!(Root::of("src/source/a.rs").0, "src");
        assert_eq!(Root::of("mysrc/a.rs").0, "");
    }

    #[test]
    fn a_character_that_a_glob_reads_is_written_as_a_class_of_its_own() {
        assert_eq!(glob_of("src/[id]/{a}*?\\"), "src/[[]id]/[{]a[}][*][?][\\]");
        assert_eq!(glob_of("src/plain.rs"), "src/plain.rs");
    }

    #[test]
    fn the_label_of_a_root_is_the_folder_that_holds_its_src() {
        assert_eq!(Root("src".to_owned()).label(), "src");
        assert_eq!(Root("packages/orders/src".to_owned()).label(), "orders");
        assert_eq!(Root(String::new()).label(), "top");
    }

    #[test]
    fn the_folder_of_a_file_is_its_first_folder_below_the_root() {
        let root = Root("src".to_owned());
        assert_eq!(root.folder_of("src/a.rs"), None);
        assert_eq!(root.folder_of("src/web/a.rs"), Some("web"));
        assert_eq!(root.folder_of("src/web/deep/a.rs"), Some("web"));
        assert_eq!(Root(String::new()).folder_of("tests/a.rs"), Some("tests"));
        assert_eq!(Root(String::new()).folder_of("a.rs"), None);
    }
}
