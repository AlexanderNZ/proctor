//! The layer map: the `[layers]` table of the repository file (docs/design/layers.md,
//! "The layer map"). This module reads the map, checks the rows of "The map itself" that
//! need no list of files when it reads, and checks the rows that need the list of files
//! git would commit in [`LayerMap::check_files`]. The boundary rules (`crate::boundary`) ask
//! it which layer holds a file, and whether one layer may import another.

use std::collections::BTreeMap;

use globset::GlobSet;

use crate::config::word_list;
use crate::language::Language;
use crate::paths::compile_globs;

/// The top-level key of the table that holds the layers.
pub const LAYERS_KEY: &str = "layers";

/// The key of a layer that lists the files in it.
const PATHS_KEY: &str = "paths";

/// The key of a layer that lists the files that are not in it.
const EXCEPT_KEY: &str = "except";

/// The key of a layer that says which layers it may import.
const MAY_IMPORT_KEY: &str = "may-import";

/// The key of a layer that lists the packages that its files may not import (L3).
const BANNED_PACKAGES_KEY: &str = "banned-packages";

/// The key of a layer that says what kind of layer it is (docs/design/layer-keyed-rules.md).
const ROLE_KEY: &str = "role";

/// The keys that a layer holds. This is the one list: the check and the message of an
/// unknown key both read it.
const LAYER_KEYS: &[&str] = &[
    PATHS_KEY,
    EXCEPT_KEY,
    MAY_IMPORT_KEY,
    BANNED_PACKAGES_KEY,
    ROLE_KEY,
];

/// What kind of layer a layer is. A rule whose registry entry names a role runs only on the
/// files of the layers that have it (docs/design/layer-keyed-rules.md, "The `role` key").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// The domain: the layer of the value objects and the entities.
    Domain,
}

impl Role {
    /// Every role, in the order that the message of a role that proctor does not know lists
    /// them.
    pub const ALL: &[Self] = &[Self::Domain];

    /// The word of the role, as the `role` key writes it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Domain => "domain",
        }
    }

    /// The role whose word is `word`, or `None` when no role has it.
    fn of_word(word: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|role| role.word() == word)
    }

    /// The role whose word is the layer name `name`, in any letter case, or `None`: the role
    /// of a layer that has no `role` key.
    fn of_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|role| name.eq_ignore_ascii_case(role.word()))
    }
}

/// The word of `may-import` that means every layer. No layer may have this name.
pub(crate) const ANY: &str = "any";

/// Whether a layer name may hold `character`: ASCII letters, digits, `-` and `_`. This is the one
/// rule of the characters of a name: the map reader and `proctor layers draft` both use it.
pub(crate) fn is_name_character(character: char) -> bool {
    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
}

/// What a layer's files may import, besides the layer itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MayImport {
    /// Every layer: `may-import = "any"`.
    Any,
    /// The layers on the list, each one the name of a layer of the map.
    Layers(Vec<String>),
}

/// One layer: its files and what they may import.
#[derive(Debug, Clone)]
pub struct Layer {
    pub name: String,
    /// The globs of the files in the layer.
    pub paths: GlobSet,
    /// The `paths` globs as written, in the order of `paths`, for a message.
    pub path_globs: Vec<String>,
    /// The globs of the files that `paths` matches and that are not in the layer.
    pub except: GlobSet,
    /// The `except` globs as written, in the order of `except`, for a message.
    pub except_globs: Vec<String>,
    pub may_import: MayImport,
    /// The packages that the layer's files may not import, each one as the code writes it:
    /// an entry bans its own name and everything under it. Empty when the layer has no list.
    pub banned_packages: Vec<String>,
    /// What kind of layer it is: the role of its `role` key, or, when it has no `role` key, the
    /// role whose word is its name in any letter case. `None` when neither gives a role.
    pub role: Option<Role>,
}

/// True when `entry`, a name of `banned-packages`, bans `name`, a name as `language` writes it:
/// the name is the entry, or it starts with the entry and the separator of the language
/// (docs/design/layers.md, "L3 `no-banned-package-import`"). There are no wildcards.
#[must_use]
pub fn entry_bans(entry: &str, language: Language, name: &str) -> bool {
    name.strip_prefix(entry)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(language.package_separator()))
}

impl Layer {
    /// The entry of `banned-packages` that bans `name`, a name as `language` writes it, or
    /// `None` when none does. When two entries ban it, the longer one wins.
    #[must_use]
    pub fn banning_entry(&self, language: Language, name: &str) -> Option<&str> {
        self.banned_packages
            .iter()
            .filter(|entry| entry_bans(entry, language, name))
            .max_by_key(|entry| entry.len())
            .map(String::as_str)
    }

    /// True when `file` is in the layer: its path matches a `paths` glob and no `except` glob.
    fn holds(&self, file: &str) -> bool {
        self.paths.is_match(file) && !self.except.is_match(file)
    }

    /// True when the files of this layer may import a file of `other`: `other` is this layer,
    /// `may-import` is `any`, or the `may-import` list names `other`.
    #[must_use]
    pub fn may_import_from(&self, other: &Self) -> bool {
        other.name == self.name
            || match &self.may_import {
                MayImport::Any => true,
                MayImport::Layers(listed) => listed.contains(&other.name),
            }
    }

    /// Each `paths` glob of the layer matches a source file, and each `except` glob takes a
    /// file out of the layer.
    fn check_globs_match(&self, files: &[String]) -> Result<(), String> {
        let at = format!("{LAYERS_KEY}.{}", self.name);
        let mut path_glob_matches = vec![false; self.path_globs.len()];
        let mut except_glob_takes = vec![false; self.except_globs.len()];
        for file in files {
            if Language::is_source_path(file) {
                for index in self.paths.matches(file) {
                    path_glob_matches[index] = true;
                }
            }
            if self.paths.is_match(file) {
                for index in self.except.matches(file) {
                    except_glob_takes[index] = true;
                }
            }
        }
        if let Some(index) = path_glob_matches.iter().position(|matched| !matched) {
            return Err(format!(
                "{at}.{PATHS_KEY}: the glob {:?} matches no source file (a file that git would commit, in a language proctor supports or in JavaScript); write the globs of the files that the layer holds",
                self.path_globs[index]
            ));
        }
        if let Some(index) = except_glob_takes.iter().position(|takes| !takes) {
            return Err(format!(
                "{at}.{EXCEPT_KEY}: the glob {:?} takes no file out of the layer; it matches no file that a `{PATHS_KEY}` glob of the layer matches",
                self.except_globs[index]
            ));
        }
        Ok(())
    }
}

/// The `[layers]` table, with every row of "The map itself" that needs no list of files
/// checked: a value of this type has valid globs and layer names, and each `may-import`
/// entry names a layer of the map. [`LayerMap::check_files`] checks the other rows.
#[derive(Debug, Clone)]
pub struct LayerMap {
    /// The layers, in the order of their names.
    pub layers: Vec<Layer>,
}

impl LayerMap {
    /// Read the value of the top-level key `layers`.
    ///
    /// # Errors
    ///
    /// A message that names the key at fault, when the value is not a table; when a layer
    /// is not a table, has a name that is `any` or holds a character besides ASCII letters,
    /// digits, `-` and `_`, holds a key besides `paths`, `except`, `may-import`,
    /// `banned-packages` and `role`, has no
    /// `paths` or an empty list of them, has a glob that is not valid, is absolute, holds
    /// `..` or is empty (in `paths` or in `except`), has no `may-import`, or has one that
    /// is not a list of layer names or the word `any`, or has a `banned-packages` that is not a
    /// list of text, or has a `role` that is not text or not the word of a [`Role`]; or when a
    /// `may-import` entry names no layer.
    pub fn from_value(value: &toml::Value) -> Result<Self, String> {
        let Some(table) = value.as_table() else {
            return Err(format!(
                "`{LAYERS_KEY}` must be a table: write `[{LAYERS_KEY}.<name>]` for each layer"
            ));
        };
        let layers = table
            .iter()
            .map(|(name, layer)| read_layer(name, layer))
            .collect::<Result<Vec<_>, _>>()?;
        let names: Vec<&str> = layers.iter().map(|layer| layer.name.as_str()).collect();
        for layer in &layers {
            let MayImport::Layers(listed) = &layer.may_import else {
                continue;
            };
            if let Some(unknown) = listed.iter().find(|entry| !names.contains(&entry.as_str())) {
                return Err(unknown_layer_message(&layer.name, unknown, &names));
            }
        }
        Ok(Self { layers })
    }

    /// Check the map against `files`, every file that git would commit, each one from the
    /// top of the repository with `/` between folders, in the order of their paths.
    ///
    /// # Errors
    ///
    /// A message that names the key at fault, when a `paths` glob matches no source file
    /// (a file in a language proctor supports, or in JavaScript); when an `except` glob
    /// takes no file out of its layer; when a file is in two layers (the first such file
    /// names the first two layers); or when a Rust file `x.rs` is in no layer and sits beside
    /// a folder `x/` that holds a file in a layer.
    pub fn check_files(&self, files: &[String]) -> Result<(), String> {
        for layer in &self.layers {
            layer.check_globs_match(files)?;
        }
        let layer_of = self.layer_of_each(files)?;
        first_files_beside_layer_folders(files, &layer_of)
    }

    /// Every entry of every `banned-packages` list, with the layer that holds it, in the order
    /// of the layers and then of each list.
    pub fn banned_entries(&self) -> impl Iterator<Item = (&Layer, &str)> {
        self.layers.iter().flat_map(|layer| {
            layer
                .banned_packages
                .iter()
                .map(move |entry| (layer, entry.as_str()))
        })
    }

    /// The layer that holds `file`, a path from the top of the repository with `/` between
    /// folders, or `None` for a file in no layer. [`Self::check_files`] makes sure that no file
    /// git would commit is in two layers; for any other file, the first layer by name answers.
    #[must_use]
    pub fn layer_of(&self, file: &str) -> Option<&Layer> {
        self.layers.iter().find(|layer| layer.holds(file))
    }

    /// The name of the layer that holds each file of `files`, or `None` for a file in no layer.
    /// A file in two layers is an error.
    fn layer_of_each<'a>(&'a self, files: &[String]) -> Result<Vec<Option<&'a str>>, String> {
        files
            .iter()
            .map(|file| {
                let mut holding = self.layers.iter().filter(|layer| layer.holds(file));
                match (holding.next(), holding.next()) {
                    (Some(first), Some(second)) => Err(format!(
                        "{file}: the file is in two layers, `{0}` and `{1}`; narrow {LAYERS_KEY}.{0}.{PATHS_KEY} or {LAYERS_KEY}.{1}.{PATHS_KEY}, or add an `{EXCEPT_KEY}` glob to one of them",
                        first.name, second.name,
                    )),
                    (first, _) => Ok(first.map(|layer| layer.name.as_str())),
                }
            })
            .collect()
    }
}

/// A Rust file `x.rs` in no layer, beside a folder `x/` that holds a file in a layer, is an
/// error: it is the first file of the module of that folder. `layer_of` gives the layer of
/// each file of `files`, in the same order.
fn first_files_beside_layer_folders(
    files: &[String],
    layer_of: &[Option<&str>],
) -> Result<(), String> {
    // Each folder that holds a file of a layer, at any depth, and the first layer it holds.
    let mut folders: BTreeMap<&str, &str> = BTreeMap::new();
    for (file, layer) in files.iter().zip(layer_of) {
        let Some(layer) = layer else {
            continue;
        };
        let mut folder = file.as_str();
        while let Some((parent, _)) = folder.rsplit_once('/') {
            let _ = folders.entry(parent).or_insert(layer);
            folder = parent;
        }
    }
    for (file, layer) in files.iter().zip(layer_of) {
        let Some(folder) = file.strip_suffix(".rs") else {
            continue;
        };
        if layer.is_none()
            && let Some(folder_layer) = folders.get(folder)
        {
            return Err(format!(
                "{file}: the file is in no layer, and it sits beside the folder {folder}/, which holds files of the layer `{folder_layer}`; add the file to {LAYERS_KEY}.{folder_layer}.{PATHS_KEY}, as in {PATHS_KEY} = [\"{file}\", \"{folder}/**\"]"
            ));
        }
    }
    Ok(())
}

/// The message for a `may-import` entry that names no layer. The word `any` inside a list
/// gets the way to write it.
fn unknown_layer_message(layer: &str, entry: &str, names: &[&str]) -> String {
    let key = format!("{LAYERS_KEY}.{layer}.{MAY_IMPORT_KEY}");
    if entry == ANY {
        return format!(
            "{key}: `{ANY}` is not a layer; to allow every layer, write {MAY_IMPORT_KEY} = \"{ANY}\" with no list"
        );
    }
    format!(
        "{key}: `{entry}` is not a layer; the layers are {}",
        names.join(", ")
    )
}

/// One layer of the table, from its name and value.
fn read_layer(name: &str, value: &toml::Value) -> Result<Layer, String> {
    let at = format!("{LAYERS_KEY}.{name}");
    if name == ANY {
        return Err(format!(
            "{at}: `{ANY}` is not a layer name; it is the word that `{MAY_IMPORT_KEY}` takes for every layer"
        ));
    }
    if name.is_empty() || !name.chars().all(is_name_character) {
        return Err(format!(
            "{at}: a layer name holds only ASCII letters, digits, `-` and `_`"
        ));
    }
    let Some(table) = value.as_table() else {
        return Err(format!(
            "{at}: must be a table: write `[{LAYERS_KEY}.{name}]`"
        ));
    };
    if let Some(key) = table.keys().find(|key| !LAYER_KEYS.contains(&key.as_str())) {
        let keys: Vec<String> = LAYER_KEYS.iter().map(|key| format!("`{key}`")).collect();
        return Err(format!(
            "{at}.{key}: unknown key; the layer holds {}",
            word_list(&keys)
        ));
    }
    let (paths, path_globs) = globs(&at, PATHS_KEY, table.get(PATHS_KEY))?.ok_or_else(|| {
        format!("{at}.{PATHS_KEY}: missing; write the globs of the layer's files")
    })?;
    let (except, except_globs) = globs(&at, EXCEPT_KEY, table.get(EXCEPT_KEY))?.unwrap_or_default();
    let may_import = may_import(&at, table.get(MAY_IMPORT_KEY))?;
    let banned_packages = banned_packages(&at, table.get(BANNED_PACKAGES_KEY))?;
    let role = layer_role(name, table)?;
    Ok(Layer {
        name: name.to_owned(),
        paths,
        path_globs,
        except,
        except_globs,
        may_import,
        banned_packages,
        role,
    })
}

/// The layers of the value of the top-level key `layers` that have a role, each with its name
/// and its role, in the order of their names, which is the order that a `toml::Table` keeps. It
/// reads the names and the `role` keys and nothing else of the map, for `proctor packs`: a layer that is not a table has no role, and a table
/// that holds no `role` key has the role of its name, as [`LayerMap::from_value`] gives it
/// (docs/design/layer-keyed-rules.md, "M1's pack").
///
/// # Errors
///
/// The message that [`LayerMap::from_value`] gives, when a `role` is not text or not the word
/// of a [`Role`].
pub fn roles(value: &toml::Value) -> Result<Vec<(String, Role)>, String> {
    let Some(table) = value.as_table() else {
        return Ok(Vec::new());
    };
    let mut named = Vec::new();
    for (name, layer) in table {
        let Some(layer) = layer.as_table() else {
            continue;
        };
        if let Some(role) = layer_role(name, layer)? {
            named.push((name.clone(), role));
        }
    }
    Ok(named)
}

/// The role of the layer `name` with the keys `table`: the role that its `role` key names, or
/// else the role whose word is its name, or else no role (docs/design/layer-keyed-rules.md,
/// "The map itself"). [`LayerMap::from_value`] and [`roles`] both read the role here.
///
/// # Errors
///
/// When the `role` key is not text or not the word of a [`Role`].
fn layer_role(name: &str, table: &toml::Table) -> Result<Option<Role>, String> {
    match table.get(ROLE_KEY) {
        Some(value) => role(&format!("{LAYERS_KEY}.{name}"), value).map(Some),
        None => Ok(Role::of_name(name)),
    }
}

/// The role that the `role` key of a layer names: one word of [`Role::ALL`], as text.
fn role(at: &str, value: &toml::Value) -> Result<Role, String> {
    let field = format!("{at}.{ROLE_KEY}");
    let words: Vec<String> = Role::ALL
        .iter()
        .map(|role| format!("{:?}", role.word()))
        .collect();
    let roles = word_list(&words);
    let Some(word) = value.as_str() else {
        return Err(format!(
            "{field}: must be text, one word; the roles are {roles}"
        ));
    };
    Role::of_word(word).ok_or_else(|| {
        format!("{field}: {word:?} is not a role that proctor knows; the roles are {roles}")
    })
}

/// The `banned-packages` of a layer: a list of names, each one text. A layer with no key has
/// no list.
fn banned_packages(at: &str, value: Option<&toml::Value>) -> Result<Vec<String>, String> {
    let Some(value) = value else {
        return Ok(Vec::new());
    };
    let names: Option<Vec<String>> = value.as_array().and_then(|names| {
        names
            .iter()
            .map(|name| name.as_str().map(str::to_owned))
            .collect()
    });
    names.ok_or_else(|| {
        format!("{at}.{BANNED_PACKAGES_KEY}: must be a list of package names, each one text")
    })
}

/// The globs of one key of a layer, as a set and as written (in the order of the set), or
/// `None` when the layer lacks the key. `paths` must hold at least one glob.
fn globs(
    at: &str,
    key: &str,
    value: Option<&toml::Value>,
) -> Result<Option<(GlobSet, Vec<String>)>, String> {
    let Some(value) = value else {
        return Ok(None);
    };
    let field = format!("{at}.{key}");
    let written: Option<Vec<String>> = value.as_array().and_then(|globs| {
        globs
            .iter()
            .map(|glob| glob.as_str().map(str::to_owned))
            .collect()
    });
    let Some(written) = written else {
        return Err(format!("{field}: must be a list of globs, each one text"));
    };
    if key == PATHS_KEY && written.is_empty() {
        return Err(format!("{field}: must hold at least one glob"));
    }
    let set = compile_globs(&field, &written)?;
    Ok(Some((set, written)))
}

/// The `may-import` of a layer: a list of layer names, or the word `any`.
fn may_import(at: &str, value: Option<&toml::Value>) -> Result<MayImport, String> {
    let field = format!("{at}.{MAY_IMPORT_KEY}");
    let Some(value) = value else {
        return Err(format!(
            "{field}: missing; write a list of layer names, or \"{ANY}\" for every layer"
        ));
    };
    if value.as_str() == Some(ANY) {
        return Ok(MayImport::Any);
    }
    let names: Option<Vec<String>> = value.as_array().and_then(|names| {
        names
            .iter()
            .map(|name| name.as_str().map(str::to_owned))
            .collect()
    });
    names.map(MayImport::Layers).ok_or_else(|| {
        format!("{field}: must be a list of layer names, each one text, or the word \"{ANY}\"")
    })
}
