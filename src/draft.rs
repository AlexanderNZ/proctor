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

/// The name of the layer of the files directly in a source root.
const ROOT_LAYER: &str = "root";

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
    sources: Vec<Source>,
    java_and_csharp: usize,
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
        // Java and C# files are not drafted, so they are not read.
        let drafted: Vec<String> = files
            .iter()
            .filter(|file| {
                matches!(
                    Language::of_path(file),
                    Some(Language::Rust | Language::TypeScript | Language::Tsx)
                )
            })
            .cloned()
            .collect();
        let sources =
            check::sources(top_level, &drafted, &exclude).map_err(|error| error.to_string())?;
        let (aliases, stopped) = read_aliases(top_level, &committable, &sources)?;
        let java_and_csharp = files
            .iter()
            .filter(|file| {
                matches!(
                    Language::of_path(file),
                    Some(Language::Java | Language::CSharp)
                ) && !exclude.matches(file)
            })
            .count();
        Ok(Self {
            files,
            sources,
            java_and_csharp,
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
            self.java_and_csharp,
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
/// checked Rust and TypeScript files among them. The draft covers the sources, and each file
/// that one of them imports (a JavaScript file, or a file that `check.exclude` skips), so that no
/// import of the draft leads outside the map. `java_and_csharp` is the number of checked Java and
/// C# files, which the draft leaves out, `path_aliases` what the `tsconfig` files say about the
/// imports of TypeScript files, `stopped` the `tsconfig*.json` files that a row of "When proctor
/// can't read it" stops (the TypeScript files under them are left out), and `hidden_folders` the
/// hidden folders that hold a file of the repository. A folder layer above one takes it out with an `except`
/// glob, unless a nested root above it does.
fn draft(
    files: &[String],
    sources: &[Source],
    java_and_csharp: usize,
    path_aliases: &AliasMap,
    stopped: &[StoppedTsconfig],
    hidden_folders: &[String],
) -> Draft {
    let file_set: BTreeSet<String> = files.iter().cloned().collect();
    let tsconfigs: Vec<String> = stopped.iter().map(|stopped| stopped.path.clone()).collect();
    let aliased = AliasedFile::of(files, &tsconfigs);
    let left_out: BTreeSet<&str> = aliased.iter().map(|file| file.path.as_str()).collect();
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
                boundary::followed_targets(source, &file_set, path_aliases),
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

    let places = Places::of(&covered, &file_set, aliased.clone(), hidden_folders);
    let layers = places.layers();
    let (imports, arrows_on_a_cycle) = places.imports(&arrows);
    let table = |layer: &DraftLayer| layer.render(&imports);
    let tables: Vec<String> = layers.iter().map(table).collect();

    let mut text = format!(
        "# proctor layers draft: {}, with the imports as they are today.\n{FIXED_LINES}",
        counted(layers.len(), "layer", "layers")
    );
    let alias_lines = alias_review_lines(&aliased, stopped);
    for line in review_lines(&layers, java_and_csharp, alias_lines) {
        text.push_str(&line);
        text.push('\n');
    }
    for table in tables {
        text.push('\n');
        text.push_str(&table);
    }
    let summary = (!layers.is_empty()).then_some(Summary {
        files: drafted.len(),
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

/// The `# review:` lines of the top of the draft, in the order of the design's table, each one
/// without a line break. `java_and_csharp` is the number of Java and C# files that the draft
/// leaves out, and `alias_lines` the lines about `tsconfig` files that a row stops.
fn review_lines(
    layers: &[DraftLayer],
    java_and_csharp: usize,
    alias_lines: Vec<String>,
) -> Vec<String> {
    let mut lines = Vec::new();
    if layers.is_empty() && alias_lines.is_empty() {
        lines.push(
            "# review: no Rust or TypeScript files, so there is nothing to draft.".to_owned(),
        );
    }
    if layers.len() == 1 {
        lines.push(
            "# review: one layer only. A map needs two, and proctor doesn't invent folders."
                .to_owned(),
        );
    }
    for layer in layers {
        if layer.key.folder.is_none() {
            lines.push(format!(
                "# review: {} directly in {} and {} one layer, {}.",
                if layer.files_in_root == 1 {
                    "1 file sits".to_owned()
                } else {
                    format!("{} files sit", layer.files_in_root)
                },
                layer.key.root.spoken(),
                if layer.files_in_root == 1 {
                    "is"
                } else {
                    "are"
                },
                layer.name
            ));
        }
    }
    match java_and_csharp {
        0 => {}
        1 => lines.push(
            "# review: 1 Java or C# file isn't in this draft. Its layer is written by hand."
                .to_owned(),
        ),
        count => lines.push(format!(
            "# review: {count} Java and C# files aren't in this draft. Their layers are written by hand."
        )),
    }
    lines.extend(alias_lines);
    lines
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

    /// How a `# review:` line says where the root is.
    fn spoken(&self) -> String {
        spoken_folder(&self.0)
    }
}

/// What a layer of the draft is: the files directly in a source root, or the files of one folder
/// of the root, at any depth.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct LayerKey {
    root: Root,
    /// The folder, or `None` for the files directly in the root.
    folder: Option<String>,
}

impl LayerKey {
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

/// The layer of each file of the draft.
struct Places {
    layer_of: BTreeMap<String, LayerKey>,
    /// The first file of each folder layer that has one: `src/web.rs` for the folder `src/web/`.
    first_files: BTreeMap<LayerKey, String>,
    /// The names of the layers.
    names: BTreeMap<LayerKey, String>,
    /// The number of files directly in each root, less the first files that moved to a folder.
    in_root: BTreeMap<Root, usize>,
    /// The source roots that hold a file of the draft.
    roots: BTreeSet<Root>,
    /// The TypeScript files that the draft leaves out, which a layer's `except` must take out.
    aliased: Vec<AliasedFile>,
    /// The hidden folders that hold a file of the repository. A folder layer above one takes it
    /// out with an `except` glob, unless a nested root above it does.
    hidden_folders: Vec<String>,
}

impl Places {
    /// Place each file of `covered`. `files` is every file that git would commit: the first file
    /// of a module is one of them, also when it is not in `covered`.
    fn of(
        covered: &BTreeSet<&str>,
        files: &BTreeSet<String>,
        aliased: Vec<AliasedFile>,
        hidden_folders: &[String],
    ) -> Self {
        let mut layer_of: BTreeMap<String, LayerKey> = covered
            .iter()
            .map(|file| ((*file).to_owned(), LayerKey::of(file)))
            .collect();
        let folders: BTreeSet<LayerKey> = layer_of
            .values()
            .filter(|key| key.folder.is_some())
            .cloned()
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
                    *place = key.clone();
                }
                let _ = first_files.insert(key, first_file);
            }
        }
        let mut in_root: BTreeMap<Root, usize> = BTreeMap::new();
        for key in layer_of.values().filter(|key| key.folder.is_none()) {
            *in_root.entry(key.root.clone()).or_default() += 1;
        }
        let keys: BTreeSet<LayerKey> = layer_of.values().cloned().collect();
        let roots: BTreeSet<Root> = keys.iter().map(|key| key.root.clone()).collect();
        let names = names_of(&keys, &first_files);
        Self {
            layer_of,
            first_files,
            names,
            in_root,
            roots,
            aliased,
            hidden_folders: hidden_folders.to_vec(),
        }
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

    /// The layer of `key`, with the name `name`.
    fn layer(&self, key: &LayerKey, name: &str) -> DraftLayer {
        // The layer of the files directly in a root takes out the first files of the folders of
        // the root, which are in the layers of those folders.
        let mut except: BTreeSet<String> = self
            .first_files
            .iter()
            .filter(|(folder, _)| key.folder.is_none() && folder.root == key.root)
            .map(|(_, file)| glob_of(file))
            .collect();
        let folder = match &key.folder {
            Some(folder) => key.root.join(folder),
            None => key.root.0.clone(),
        };
        // A folder takes out each source root inside it, so that no file is in two layers.
        let nested = self.nested_roots(key, &folder);
        except.extend(nested.iter().map(|root| format!("{}/**", glob_of(root))));
        // And each TypeScript file that the draft leaves out, which that root does not hold.
        for file in &self.aliased {
            let in_layer = match key.folder {
                Some(_) => is_under(&file.path, &folder),
                None => folder_of(&file.path) == folder,
            };
            if in_layer && !nested.iter().any(|root| is_under(&file.path, root)) {
                except.extend(file.globs(&folder));
            }
        }
        // And each hidden folder inside it, which the draft leaves out: the `paths` glob of the
        // layer would take its files in. A hidden folder directly in a root needs none, and one
        // in a nested root is under that root's glob above.
        if key.folder.is_some() {
            for hidden in &self.hidden_folders {
                if is_under(hidden, &folder) && !nested.iter().any(|root| is_under(hidden, root)) {
                    let _ = except.insert(format!("{}/**", glob_of(hidden)));
                }
            }
        }
        DraftLayer {
            key: key.clone(),
            name: name.to_owned(),
            paths: paths_of(key, &self.first_files),
            except: except.into_iter().collect(),
            files_in_root: self.in_root.get(&key.root).copied().unwrap_or(0),
        }
    }

    /// The source roots inside the folder `folder` of the layer `key`, less those inside another
    /// one of them. Only a layer of a folder has any.
    fn nested_roots(&self, key: &LayerKey, folder: &str) -> Vec<&str> {
        if key.folder.is_none() {
            return Vec::new();
        }
        let inside: Vec<&str> = self
            .roots
            .iter()
            .map(|root| root.0.as_str())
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
            .filter_map(|(key, name)| Some((name.as_str(), key.folder.as_deref()?)))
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
/// their root when their roots differ. Layers that still share a name get `-2`, `-3`, in the
/// byte order of their first glob, and the first keeps the plain name. A name that a number
/// would make is never the name of another layer.
fn names_of(
    keys: &BTreeSet<LayerKey>,
    first_files: &BTreeMap<LayerKey, String>,
) -> BTreeMap<LayerKey, String> {
    let mut by_plain: BTreeMap<String, Vec<&LayerKey>> = BTreeMap::new();
    for key in keys {
        by_plain.entry(key.plain_name()).or_default().push(key);
    }
    let mut by_name: BTreeMap<String, Vec<&LayerKey>> = BTreeMap::new();
    for (plain, group) in by_plain {
        let roots: BTreeSet<&Root> = group.iter().map(|key| &key.root).collect();
        for key in group {
            let name = if roots.len() > 1 {
                format!("{}-{plain}", key.root.label())
            } else {
                plain.clone()
            };
            by_name.entry(name).or_default().push(key);
        }
    }
    let mut taken: BTreeSet<String> = by_name.keys().cloned().collect();
    let mut names = BTreeMap::new();
    for (name, mut group) in by_name {
        group.sort_by_key(|key| first_glob(key, first_files));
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

/// The `paths` globs of the layer of `key`: for a folder, its first file when it has one and then
/// the glob of everything in the folder, and for the files directly in a root, the glob of those
/// files. `first_files` holds the first file of each folder that has one.
fn paths_of(key: &LayerKey, first_files: &BTreeMap<LayerKey, String>) -> Vec<String> {
    match &key.folder {
        Some(folder) => first_files
            .get(key)
            .map(|file| glob_of(file))
            .into_iter()
            .chain([format!("{}/**", glob_of(&key.root.join(folder)))])
            .collect(),
        None => vec![format!("{}*", glob_of(&key.root.join("")))],
    }
}

/// The first glob of the layer of `key`: the one that orders layers that share a name.
fn first_glob(key: &LayerKey, first_files: &BTreeMap<LayerKey, String>) -> String {
    paths_of(key, first_files)
        .into_iter()
        .next()
        .unwrap_or_default()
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
    key: LayerKey,
    name: String,
    /// The globs of `paths`, as the file writes them.
    paths: Vec<String>,
    /// The globs of `except`, in byte order.
    except: Vec<String>,
    /// For a layer of the files directly in a root: how many files that is. Not used for a
    /// layer of a folder.
    files_in_root: usize,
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
