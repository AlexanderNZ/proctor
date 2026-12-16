//! `proctor layers draft`: a first `[layers]` table, from the code as it is
//! (docs/design/layers.md, "Bootstrapping a repository"). The command reads and never writes a
//! file. It has one wording, for a person and for an agent.
//!
//! The work has two steps. [`draft`] turns the list of files and the checked sources into the
//! text, and takes no input but those two. [`run`] finds both in the repository.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::boundary;
use crate::check::{self, Report, Source};
use crate::config;
use crate::language::Language;

/// The two fixed lines after the first one: who adopts a draft, and what to do to forbid an
/// import.
const FIXED_LINES: &str = "# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.\n# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.\n";

/// The name of the layer of the files directly in a source root.
const ROOT_LAYER: &str = "root";

/// The name that no layer may have: the word of `may-import` for every layer.
const ANY: &str = "any";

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
    let exclude = match config::check_exclude(&config::repository_file(&top_level)) {
        Ok(exclude) => exclude,
        Err(error) => return Report::failed(&error),
    };
    let files = match check::committable_files(&top_level) {
        Ok(files) => files,
        Err(error) => return Report::failed(&error),
    };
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
    let sources = match check::sources(&top_level, &drafted, &exclude) {
        Ok(sources) => sources,
        Err(error) => return Report::failed(&error),
    };
    Report {
        stdout: draft(&files, &sources),
        stderr: String::new(),
        exit_code: 0,
    }
}

/// The text of the draft. `files` is every file that git would commit, and `sources` the
/// checked Rust and TypeScript files among them. The draft covers the sources, and each file
/// that one of them imports (a JavaScript file, or a file that `check.exclude` skips), so that no
/// import of the draft leads outside the map.
fn draft(files: &[String], sources: &[Source]) -> String {
    let file_set: BTreeSet<String> = files.iter().cloned().collect();
    let mut covered: BTreeSet<&str> = sources.iter().map(|source| source.path.as_str()).collect();
    let mut arrows: Vec<(&str, &str)> = Vec::new();
    let targets: Vec<(&Source, Vec<String>)> = sources
        .iter()
        .map(|source| (source, boundary::followed_targets(source, &file_set)))
        .collect();
    for (source, targets) in &targets {
        for target in targets {
            // The target is one of `files`: find the copy that the set owns, for its lifetime.
            if let Some(file) = file_set.get(target) {
                let _ = covered.insert(file);
                arrows.push((&source.path, file));
            }
        }
    }

    let places = Places::of(&covered, &file_set);
    let layers = places.layers();
    let imports = places.imports(&arrows);
    let table = |layer: &DraftLayer| layer.render(&imports);
    let tables: Vec<String> = layers.iter().map(table).collect();

    let mut text = format!(
        "# proctor layers draft: {}, with the imports as they are today.\n{FIXED_LINES}",
        counted(layers.len(), "layer", "layers")
    );
    for line in review_lines(&layers) {
        text.push_str(&line);
        text.push('\n');
    }
    for table in tables {
        text.push('\n');
        text.push_str(&table);
    }
    text
}

/// "1 layer", "2 layers": `count` with the word of its number.
fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// The `# review:` lines of the top of the draft, in the order of the design's table, each one
/// without a line break.
fn review_lines(layers: &[DraftLayer]) -> Vec<String> {
    if layers.is_empty() {
        return vec![
            "# review: no Rust or TypeScript files, so there is nothing to draft.".to_owned(),
        ];
    }
    let mut lines = Vec::new();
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
    lines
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
        if self.0.is_empty() {
            "the top of the repository".to_owned()
        } else {
            format!("{}/", self.0)
        }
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
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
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
}

impl Places {
    /// Place each file of `covered`. `files` is every file that git would commit: the first file
    /// of a module is one of them, also when it is not in `covered`.
    fn of(covered: &BTreeSet<&str>, files: &BTreeSet<String>) -> Self {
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
        let names = names_of(&keys, &first_files);
        Self {
            layer_of,
            first_files,
            names,
            in_root,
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
        // Only the layer of the files directly in a root has an `except`: the first files of the
        // folders of the root, which are in the layers of those folders.
        let except: BTreeSet<String> = self
            .first_files
            .iter()
            .filter(|(folder, _)| key.folder.is_none() && folder.root == key.root)
            .map(|(_, file)| glob_of(file))
            .collect();
        DraftLayer {
            key: key.clone(),
            name: name.to_owned(),
            paths: paths_of(key, &self.first_files),
            except: except.into_iter().collect(),
            files_in_root: self.in_root.get(&key.root).copied().unwrap_or(0),
        }
    }

    /// For each layer, the names of the other layers that its files import, in the byte order of
    /// the names. `arrows` are the pairs of a file and a file that it imports.
    fn imports(&self, arrows: &[(&str, &str)]) -> BTreeMap<String, BTreeSet<String>> {
        let mut imports: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (from, to) in arrows {
            let (Some(from), Some(to)) = (self.layer_of.get(*from), self.layer_of.get(*to)) else {
                continue;
            };
            if from != to {
                let _ = imports
                    .entry(self.names[from].clone())
                    .or_default()
                    .insert(self.names[to].clone());
            }
        }
        imports
    }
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

/// `path` as a glob that matches that path and no other: a character that a glob reads is
/// written as a class of its own, so a folder `[id]` is not a class of the letters `i` and `d`.
fn glob_of(path: &str) -> String {
    path.chars()
        .map(|character| match character {
            '*' | '?' | '[' | '{' => format!("[{character}]"),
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
    fn render(&self, imports: &BTreeMap<String, BTreeSet<String>>) -> String {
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
                lines.extend(names.iter().map(|name| format!("  {},", toml_string(name))));
                lines.push("]".to_owned());
            }
        }
        lines
            .iter()
            .flat_map(|line| [line.as_str(), "\n"])
            .collect()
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
        assert_eq!(glob_of("src/[id]/{a}*?"), "src/[[]id]/[{]a}[*][?]");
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
