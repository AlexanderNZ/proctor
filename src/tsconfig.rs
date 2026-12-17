//! The `tsconfig.json` reader of the path-alias design (docs/design/ts-aliases.md, "Which
//! `tsconfig.json` governs a file" and "Reading a `tsconfig.json`"). It finds the governing
//! `tsconfig.json` of a folder, follows its `extends` chain, and returns `compilerOptions.paths`
//! and `compilerOptions.baseUrl`. It reads no other key.

use std::collections::BTreeSet;
use std::fmt;
use std::io;

use serde_json::Value;

use crate::typescript_imports::join_folder;

/// What the governing `tsconfig.json` of a folder says about aliases. Each path is from the top
/// of the repository, with `/` between folders, and the empty string is the top itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TsconfigAliases {
    /// The governing `tsconfig.json`: the file that the chain starts from.
    pub config: String,
    /// Every file that the chain read: the governing file, and each relative base that it
    /// extends, however deep. A `tsconfig*.json` that is not in this list is not part of the
    /// answer.
    pub chain: Vec<String>,
    /// The folder that `compilerOptions.baseUrl` names, worked out against the file that wrote
    /// it. `None` when no file of the chain sets it, and also when it names a folder outside
    /// the repository: no committed file is there, so no import can lead to one.
    pub base_url: Option<String>,
    /// The entries of `compilerOptions.paths`, in the order of the patterns.
    pub paths: Vec<PathAlias>,
}

/// One entry of `compilerOptions.paths`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathAlias {
    /// The pattern as written: `@/*`. It has at most one `*`.
    pub pattern: String,
    /// The targets in the order that the file wrote them, each one already resolved to the
    /// folder that it resolves against: `baseUrl` when the chain sets one, else the folder of
    /// the file that wrote `paths`, and the governing folder for a `${configDir}` target. A
    /// `*` stays as written. A target that leaves the repository is not listed: it names no
    /// committed file.
    pub targets: Vec<String>,
}

/// Why a chain of `tsconfig.json` files cannot be read. Each variant names a file, and the
/// text of [`fmt::Display`] says what is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TsconfigError {
    /// A file of the chain cannot be read.
    Unreadable { file: String, message: String },
    /// A file of the chain is not strict JSON. TypeScript allows comments and trailing commas
    /// there, and proctor does not.
    NotJson { file: String, message: String },
    /// A key that proctor reads holds a value of another kind than TypeScript allows. `key`
    /// is `None` when the top level of the file is the wrong kind.
    WrongShape {
        file: String,
        key: Option<&'static str>,
        expected: &'static str,
    },
    /// A relative `extends` names no committed file.
    MissingBase { file: String, extends: String },
    /// The chain goes round in a circle: `chain` lists the files from the start to the file
    /// that comes a second time, which is also the last item.
    Circular { chain: Vec<String> },
}

impl fmt::Display for TsconfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable { file, message } => {
                write!(formatter, "{file}: cannot read the file: {message}")
            }
            Self::NotJson { file, message } => write!(
                formatter,
                "{file}: the file is not valid JSON ({message}); proctor reads strict JSON, so \
                 comments and trailing commas are not allowed"
            ),
            Self::WrongShape {
                file,
                key: Some(key),
                expected,
            } => write!(formatter, "{file}: `{key}` must be {expected}"),
            Self::WrongShape {
                file,
                key: None,
                expected,
            } => write!(formatter, "{file}: the top level must be {expected}"),
            Self::MissingBase { file, extends } => write!(
                formatter,
                "{file}: `extends` names `{extends}`, which is not a file that git would commit"
            ),
            Self::Circular { chain } => write!(
                formatter,
                "the `extends` chain goes round in a circle: {}",
                chain.join(" -> ")
            ),
        }
    }
}

impl std::error::Error for TsconfigError {}

/// Reads the aliases that govern a file in `folder`: the nearest `tsconfig.json` in `folder` or
/// a folder above it, among `files`, and its `extends` chain.
///
/// `files` is the set of files that git would commit, and `read` gives the bytes of one of
/// them. `folder` is a path from the top of the repository, and the empty string is the top.
/// The result is `None` when no `tsconfig.json` is in `folder` or above it.
///
/// The base of an `extends` is read first, and the inheriting file overrides it key by key. A
/// list of bases is read in order, so a later one overrides an earlier one. An inherited
/// `paths` is replaced whole, never merged. A relative path resolves against the file that wrote
/// it. A relative `extends` must name a committed file, with `.json` added when it is missing.
/// An `extends` into a package names a file that git does not commit, so it adds nothing. A
/// `null` value counts as no value.
///
/// # Errors
///
/// A [`TsconfigError`] when a file of the chain cannot be read or is not strict JSON, when a
/// key has the wrong kind of value, when a relative `extends` names no committed file, or when
/// the chain goes round in a circle.
pub fn read_aliases<F>(
    folder: &str,
    files: &BTreeSet<String>,
    read: F,
) -> Result<Option<TsconfigAliases>, TsconfigError>
where
    F: Fn(&str) -> io::Result<Vec<u8>>,
{
    let Some(config) = governing(folder, files) else {
        return Ok(None);
    };
    let config_dir = folder_of(&config).to_owned();
    let chain = Chain {
        files,
        read: &read,
        config_dir: &config_dir,
    };
    let merged = chain.load(&config, &mut Vec::new())?;
    Ok(Some(merged.finish(config, &config_dir)))
}

/// The key of a `tsconfig` that sets path aliases. A file that proctor does not read as a chain
/// is searched for this text and for nothing else.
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

/// The name of the file that governs a folder.
const NAME: &str = "tsconfig.json";

/// The text in a path that stands for the folder of the governing `tsconfig.json` (TypeScript
/// 5.5).
const CONFIG_DIR: &str = "${configDir}";

/// The folder of the file `path`: the part before the last `/`, and the empty string for a file
/// at the top.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// `folder` and each folder above it, up to the top (the empty string), in that order.
pub(crate) fn folders_up(folder: &str) -> impl Iterator<Item = &str> {
    // A folder with N `/` has N + 1 parts, so the walk gives no more than N + 2 folders, the top
    // included. The bound makes the walk end even if `folder_of` gives a wrong value.
    let steps = folder.matches('/').count() + 2;
    std::iter::successors(Some(folder), |above| {
        (!above.is_empty()).then(|| folder_of(above))
    })
    .take(steps)
}

/// The nearest `tsconfig.json` in `folder` or a folder above it, among `files`: the file that
/// governs the TypeScript files of `folder`.
#[must_use]
pub fn governing(folder: &str, files: &BTreeSet<String>) -> Option<String> {
    folders_up(folder.trim_matches('/'))
        .map(|folder| {
            if folder.is_empty() {
                NAME.to_owned()
            } else {
                format!("{folder}/{NAME}")
            }
        })
        .find(|candidate| files.contains(candidate))
}

/// A place in the repository, or a place outside it. Nothing outside the repository is a
/// committed file.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Place {
    Inside(String),
    Outside,
}

impl Place {
    /// Where the path `written` leads. A `${configDir}` path starts at `config_dir`, an
    /// absolute path is outside the repository, and any other path starts at `against`.
    fn resolve(written: &str, against: &Self, config_dir: &str) -> Self {
        let (start, rest) = match written.strip_prefix(CONFIG_DIR) {
            Some(rest) => (Self::Inside(config_dir.to_owned()), rest),
            None if written.starts_with('/') => return Self::Outside,
            None => (against.clone(), written),
        };
        match start {
            Self::Inside(folder) => join_folder(&folder, rest).map_or(Self::Outside, Self::Inside),
            Self::Outside => Self::Outside,
        }
    }
}

/// The values that a chain gives so far, with the later file overriding the earlier one.
#[derive(Debug, Default)]
struct Merged {
    base_url: Option<Place>,
    paths: Option<WrittenPaths>,
    /// The files read so far, a base before the file that extends it.
    chain: Vec<String>,
}

/// The `paths` of one file, with the folder of the file that wrote them.
#[derive(Debug)]
struct WrittenPaths {
    folder: String,
    entries: Vec<(String, Vec<String>)>,
}

impl Merged {
    /// Lets `later` override what is here, key by key.
    fn overlay(&mut self, later: Self) {
        self.chain.extend(later.chain);
        if later.base_url.is_some() {
            self.base_url = later.base_url;
        }
        if later.paths.is_some() {
            self.paths = later.paths;
        }
    }

    /// The result: each target resolved against `baseUrl` when the chain sets one, else against
    /// the folder of the file that wrote `paths`.
    fn finish(self, config: String, config_dir: &str) -> TsconfigAliases {
        let paths = self.paths.map_or_else(Vec::new, |written| {
            let against = self
                .base_url
                .clone()
                .unwrap_or_else(|| Place::Inside(written.folder.clone()));
            written
                .entries
                .into_iter()
                .map(|(pattern, targets)| PathAlias {
                    pattern,
                    targets: targets
                        .iter()
                        .filter_map(
                            |target| match Place::resolve(target, &against, config_dir) {
                                Place::Inside(path) => Some(path),
                                Place::Outside => None,
                            },
                        )
                        .collect(),
                })
                .collect()
        });
        TsconfigAliases {
            config,
            chain: self.chain,
            base_url: match self.base_url {
                Some(Place::Inside(folder)) => Some(folder),
                Some(Place::Outside) | None => None,
            },
            paths,
        }
    }
}

/// The reading of one chain: the files that exist, the way to read one, and the folder of the
/// governing `tsconfig.json`.
struct Chain<'a, F> {
    files: &'a BTreeSet<String>,
    read: &'a F,
    config_dir: &'a str,
}

impl<F> Chain<'_, F>
where
    F: Fn(&str) -> io::Result<Vec<u8>>,
{
    /// Reads `file` and the bases that it extends. `stack` holds the files that lead here.
    fn load(&self, file: &str, stack: &mut Vec<String>) -> Result<Merged, TsconfigError> {
        if stack.iter().any(|seen| seen == file) {
            let mut chain = stack.clone();
            chain.extend([file.to_owned()]);
            return Err(TsconfigError::Circular { chain });
        }
        let bytes = (self.read)(file).map_err(|error| TsconfigError::Unreadable {
            file: file.to_owned(),
            message: error.to_string(),
        })?;
        let own = Own::parse(file, &bytes)?;
        stack.extend([file.to_owned()]);
        let mut merged = Merged::default();
        for base in &own.extends {
            if let Some(path) = self.relative_base(file, base)? {
                merged.overlay(self.load(&path, stack)?);
            }
        }
        let _ = stack.pop();
        merged.chain.push(file.to_owned());
        let folder = folder_of(file);
        if let Some(written) = &own.base_url {
            let at_folder = Place::Inside(folder.to_owned());
            merged.overlay(Merged {
                base_url: Some(Place::resolve(written, &at_folder, self.config_dir)),
                paths: None,
                chain: Vec::new(),
            });
        }
        if let Some(entries) = own.paths {
            merged.overlay(Merged {
                base_url: None,
                paths: Some(WrittenPaths {
                    folder: folder.to_owned(),
                    entries,
                }),
                chain: Vec::new(),
            });
        }
        Ok(merged)
    }

    /// The committed file that the relative `base` of `file` names. `None` for a base in a
    /// package, which names a file that git does not commit.
    fn relative_base(&self, file: &str, base: &str) -> Result<Option<String>, TsconfigError> {
        let relative = base.starts_with("./")
            || base.starts_with("../")
            || base.starts_with('/')
            || matches!(base, "." | "..");
        if !relative {
            return Ok(None);
        }
        let missing = || TsconfigError::MissingBase {
            file: file.to_owned(),
            extends: base.to_owned(),
        };
        if base.starts_with('/') {
            return Err(missing());
        }
        let path = join_folder(folder_of(file), base).ok_or_else(missing)?;
        // TypeScript adds `.json` when the name has no such ending, and reads the
        // `tsconfig.json` of a folder.
        let has_json_ending = std::path::Path::new(&path)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        let candidates = if has_json_ending {
            vec![path]
        } else {
            vec![format!("{path}.json"), format!("{path}/{NAME}")]
        };
        candidates
            .into_iter()
            .find(|candidate| self.files.contains(candidate))
            .map(Some)
            .ok_or_else(missing)
    }
}

/// The three keys of one file that proctor reads, as the file wrote them.
struct Own {
    extends: Vec<String>,
    base_url: Option<String>,
    paths: Option<Vec<(String, Vec<String>)>>,
}

impl Own {
    fn parse(file: &str, bytes: &[u8]) -> Result<Self, TsconfigError> {
        // A byte order mark is not part of the JSON, and TypeScript skips it.
        let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
        let value: Value =
            serde_json::from_slice(bytes).map_err(|error| TsconfigError::NotJson {
                file: file.to_owned(),
                message: error.to_string(),
            })?;
        let wrong = |key: Option<&'static str>, expected: &'static str| TsconfigError::WrongShape {
            file: file.to_owned(),
            key,
            expected,
        };
        let Value::Object(top) = value else {
            return Err(wrong(None, "an object"));
        };
        let extends = match top.get("extends") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::String(base)) => vec![base.clone()],
            Some(Value::Array(bases)) => bases
                .iter()
                .map(|base| base.as_str().map(str::to_owned))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| wrong(Some("extends"), "a string or a list of strings"))?,
            Some(_) => return Err(wrong(Some("extends"), "a string or a list of strings")),
        };
        let options = match top.get("compilerOptions") {
            None | Some(Value::Null) => None,
            Some(Value::Object(options)) => Some(options),
            Some(_) => return Err(wrong(Some("compilerOptions"), "an object")),
        };
        let base_url = match options.and_then(|options| options.get("baseUrl")) {
            None | Some(Value::Null) => None,
            Some(Value::String(folder)) => Some(folder.clone()),
            Some(_) => return Err(wrong(Some("compilerOptions.baseUrl"), "a string")),
        };
        let paths_wrong = || {
            wrong(
                Some("compilerOptions.paths"),
                "an object whose values are lists of strings",
            )
        };
        let paths = match options.and_then(|options| options.get("paths")) {
            None | Some(Value::Null) => None,
            Some(Value::Object(entries)) => Some(
                entries
                    .iter()
                    .map(|(pattern, targets)| {
                        let targets = targets
                            .as_array()
                            .and_then(|list| {
                                list.iter()
                                    .map(|target| target.as_str().map(str::to_owned))
                                    .collect::<Option<Vec<_>>>()
                            })
                            .ok_or_else(paths_wrong)?;
                        Ok((pattern.clone(), targets))
                    })
                    .collect::<Result<Vec<_>, TsconfigError>>()?,
            ),
            Some(_) => return Err(paths_wrong()),
        };
        Ok(Self {
            extends,
            base_url,
            paths,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// A tree of files, each with its text.
    struct Tree(BTreeMap<&'static str, &'static str>);

    impl Tree {
        fn new(entries: &[(&'static str, &'static str)]) -> Self {
            Self(entries.iter().copied().collect())
        }

        fn read(&self, folder: &str) -> Result<Option<TsconfigAliases>, TsconfigError> {
            let files: BTreeSet<String> = self.0.keys().map(|key| (*key).to_owned()).collect();
            read_aliases(folder, &files, |file| {
                self.0
                    .get(file)
                    .map(|text| text.as_bytes().to_vec())
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such file"))
            })
        }

        fn aliases(&self, folder: &str) -> TsconfigAliases {
            self.read(folder)
                .expect("the chain reads")
                .expect("a tsconfig governs the folder")
        }
    }

    fn alias(pattern: &str, targets: &[&str]) -> PathAlias {
        PathAlias {
            pattern: pattern.to_owned(),
            targets: targets.iter().map(|target| (*target).to_owned()).collect(),
        }
    }

    #[test]
    fn a_folder_with_no_tsconfig_above_it_has_no_aliases() {
        let tree = Tree::new(&[("src/a.ts", ""), ("tsconfig.app.json", "{}")]);
        assert_eq!(tree.read("src"), Ok(None));
    }

    #[test]
    fn a_tsconfig_with_no_compiler_options_gives_no_paths_and_no_base_url() {
        let tree = Tree::new(&[("tsconfig.json", "{}")]);
        assert_eq!(
            tree.aliases(""),
            TsconfigAliases {
                config: "tsconfig.json".to_owned(),
                chain: vec!["tsconfig.json".to_owned()],
                base_url: None,
                paths: Vec::new(),
            }
        );
    }

    #[test]
    fn paths_resolve_against_the_folder_of_the_file_that_wrote_them() {
        let tree = Tree::new(&[(
            "app/tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@/*": ["./src/*"], "ui": ["src/ui/index.ts", "../shared/ui"] } } }"#,
        )]);
        let found = tree.aliases("app/src/ui");
        assert_eq!(found.config, "app/tsconfig.json");
        assert_eq!(found.base_url, None);
        assert_eq!(
            found.paths,
            vec![
                alias("@/*", &["app/src/*"]),
                alias("ui", &["app/src/ui/index.ts", "shared/ui"]),
            ]
        );
    }

    #[test]
    fn base_url_is_worked_out_against_its_file_and_paths_resolve_against_it() {
        let tree = Tree::new(&[(
            "app/tsconfig.json",
            r#"{ "compilerOptions": { "baseUrl": "src", "paths": { "@/*": ["lib/*"] } } }"#,
        )]);
        let found = tree.aliases("app");
        assert_eq!(found.base_url, Some("app/src".to_owned()));
        assert_eq!(found.paths, vec![alias("@/*", &["app/src/lib/*"])]);
    }

    #[test]
    fn base_url_dot_at_the_top_is_the_empty_folder() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "compilerOptions": { "baseUrl": "." } }"#,
        )]);
        assert_eq!(tree.aliases("").base_url, Some(String::new()));
    }

    #[test]
    fn the_nearest_tsconfig_governs_and_one_above_is_not_read() {
        let tree = Tree::new(&[
            ("tsconfig.json", "not json"),
            (
                "app/tsconfig.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["./*"] } } }"#,
            ),
        ]);
        assert_eq!(tree.aliases("app/src").config, "app/tsconfig.json");
        assert_eq!(tree.aliases("app").config, "app/tsconfig.json");
    }

    #[test]
    fn a_tsconfig_above_governs_a_folder_that_has_none() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@/*": ["src/*"] } } }"#,
        )]);
        assert_eq!(tree.aliases("a/b/c").config, "tsconfig.json");
        // A folder with no `/` is one step below the top: the walk must reach the top from it.
        assert_eq!(tree.aliases("a").config, "tsconfig.json");
    }

    #[test]
    fn config_dir_is_the_folder_of_the_governing_tsconfig_even_in_a_base() {
        let tree = Tree::new(&[
            (
                "base/tsconfig.base.json",
                r#"{ "compilerOptions": { "baseUrl": "${configDir}/src", "paths": { "@/*": ["${configDir}/lib/*"] } } }"#,
            ),
            (
                "app/tsconfig.json",
                r#"{ "extends": "../base/tsconfig.base.json" }"#,
            ),
        ]);
        let found = tree.aliases("app");
        assert_eq!(found.base_url, Some("app/src".to_owned()));
        // A `${configDir}` target is anchored at the governing folder, not at `baseUrl`.
        assert_eq!(found.paths, vec![alias("@/*", &["app/lib/*"])]);
    }

    #[test]
    fn config_dir_at_the_top_of_the_repository_names_the_top() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "@/*": ["${configDir}/src/*"] } } }"#,
        )]);
        assert_eq!(tree.aliases("").paths, vec![alias("@/*", &["src/*"])]);
    }

    #[test]
    fn a_relative_extends_is_followed_and_its_paths_resolve_against_the_base_file() {
        let tree = Tree::new(&[
            (
                "config/base.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["../app/src/*"] } } }"#,
            ),
            ("app/tsconfig.json", r#"{ "extends": "../config/base" }"#),
        ]);
        // `.json` is added when the name has no ending, as TypeScript does.
        assert_eq!(
            tree.aliases("app").paths,
            vec![alias("@/*", &["app/src/*"])]
        );
    }

    #[test]
    fn the_chain_lists_every_file_that_was_read_and_no_other_tsconfig() {
        let tree = Tree::new(&[
            ("root.json", "{}"),
            ("base.json", r#"{ "extends": "./root.json" }"#),
            ("tsconfig.json", r#"{ "extends": "./base.json" }"#),
            (
                "tsconfig.app.json",
                r#"{ "compilerOptions": { "paths": {} } }"#,
            ),
        ]);
        let mut chain = tree.aliases("").chain;
        chain.sort();
        assert_eq!(chain, ["base.json", "root.json", "tsconfig.json"]);
    }

    #[test]
    fn an_inherited_paths_is_replaced_whole_and_never_merged() {
        let tree = Tree::new(&[
            (
                "base.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["a/*"], "old": ["old"] } } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "extends": "./base.json", "compilerOptions": { "paths": { "~/*": ["b/*"] } } }"#,
            ),
        ]);
        assert_eq!(tree.aliases("").paths, vec![alias("~/*", &["b/*"])]);
    }

    #[test]
    fn an_empty_paths_replaces_an_inherited_one() {
        let tree = Tree::new(&[
            (
                "base.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["a/*"] } } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "extends": "./base.json", "compilerOptions": { "paths": {} } }"#,
            ),
        ]);
        assert_eq!(tree.aliases("").paths, Vec::new());
    }

    #[test]
    fn an_inherited_paths_resolves_against_the_base_url_of_the_inheriting_file() {
        let tree = Tree::new(&[
            (
                "base.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["lib/*"] } } }"#,
            ),
            (
                "app/tsconfig.json",
                r#"{ "extends": "../base.json", "compilerOptions": { "baseUrl": "src" } }"#,
            ),
        ]);
        let found = tree.aliases("app");
        assert_eq!(found.base_url, Some("app/src".to_owned()));
        assert_eq!(found.paths, vec![alias("@/*", &["app/src/lib/*"])]);
    }

    #[test]
    fn an_inheriting_file_overrides_the_base_url_of_its_base() {
        let tree = Tree::new(&[
            (
                "base.json",
                r#"{ "compilerOptions": { "baseUrl": "one" } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "extends": "./base.json", "compilerOptions": { "baseUrl": "two" } }"#,
            ),
        ]);
        assert_eq!(tree.aliases("").base_url, Some("two".to_owned()));
    }

    #[test]
    fn a_base_url_that_the_child_does_not_set_comes_from_the_base() {
        let tree = Tree::new(&[
            (
                "base/base.json",
                r#"{ "compilerOptions": { "baseUrl": "." } }"#,
            ),
            ("app/tsconfig.json", r#"{ "extends": "../base/base.json" }"#),
        ]);
        assert_eq!(tree.aliases("app").base_url, Some("base".to_owned()));
    }

    #[test]
    fn a_list_of_bases_is_read_in_order_and_a_later_base_overrides_an_earlier_one() {
        let tree = Tree::new(&[
            (
                "one.json",
                r#"{ "compilerOptions": { "baseUrl": "one", "paths": { "a": ["one/a"] } } }"#,
            ),
            (
                "two.json",
                r#"{ "compilerOptions": { "paths": { "b": ["two/b"] } } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "extends": ["./one.json", "./two.json"] }"#,
            ),
        ]);
        let found = tree.aliases("");
        // `baseUrl` comes from the first base, which the second one leaves alone; `paths` comes
        // from the second base whole, and resolves against that `baseUrl`.
        assert_eq!(found.base_url, Some("one".to_owned()));
        assert_eq!(found.paths, vec![alias("b", &["one/two/b"])]);
    }

    #[test]
    fn an_extends_into_a_package_adds_nothing_and_is_no_error() {
        let tree = Tree::new(&[
            (
                "base.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["src/*"] } } }"#,
            ),
            (
                "tsconfig.json",
                r#"{ "extends": ["astro/tsconfigs/strict", "@tsconfig/node20/tsconfig.json", "./base.json"] }"#,
            ),
        ]);
        assert_eq!(tree.aliases("").paths, vec![alias("@/*", &["src/*"])]);
        let only_a_package = Tree::new(&[(
            "tsconfig.json",
            r#"{ "extends": "astro/tsconfigs/strict" }"#,
        )]);
        assert_eq!(only_a_package.aliases("").paths, Vec::new());
    }

    #[test]
    fn a_base_that_two_bases_share_is_no_circle() {
        let tree = Tree::new(&[
            ("root.json", r#"{ "compilerOptions": { "baseUrl": "." } }"#),
            ("a.json", r#"{ "extends": "./root.json" }"#),
            ("b.json", r#"{ "extends": "./root.json" }"#),
            (
                "tsconfig.json",
                r#"{ "extends": ["./a.json", "./b.json"] }"#,
            ),
        ]);
        assert_eq!(tree.aliases("").base_url, Some(String::new()));
    }

    #[test]
    fn a_circular_chain_is_an_error_that_lists_the_files() {
        let tree = Tree::new(&[
            ("tsconfig.json", r#"{ "extends": "./a.json" }"#),
            ("a.json", r#"{ "extends": "./b.json" }"#),
            ("b.json", r#"{ "extends": "./a.json" }"#),
        ]);
        assert_eq!(
            tree.read(""),
            Err(TsconfigError::Circular {
                chain: ["tsconfig.json", "a.json", "b.json", "a.json"]
                    .map(str::to_owned)
                    .to_vec()
            })
        );
    }

    #[test]
    fn a_file_that_extends_itself_is_a_circle() {
        let tree = Tree::new(&[("tsconfig.json", r#"{ "extends": "./tsconfig.json" }"#)]);
        assert!(matches!(
            tree.read(""),
            Err(TsconfigError::Circular { chain }) if chain == ["tsconfig.json", "tsconfig.json"]
        ));
    }

    #[test]
    fn a_relative_base_that_is_not_committed_names_the_file_and_the_base() {
        let tree = Tree::new(&[(
            "app/tsconfig.json",
            r#"{ "extends": "../tsconfig.base.json" }"#,
        )]);
        let error = tree.read("app").expect_err("the base is missing");
        assert_eq!(
            error,
            TsconfigError::MissingBase {
                file: "app/tsconfig.json".to_owned(),
                extends: "../tsconfig.base.json".to_owned(),
            }
        );
        assert_eq!(
            error.to_string(),
            "app/tsconfig.json: `extends` names `../tsconfig.base.json`, which is not a file that git would commit"
        );
    }

    #[test]
    fn an_extends_that_starts_with_a_slash_is_a_missing_base_even_when_such_a_file_is_committed() {
        let tree = Tree::new(&[
            ("tsconfig.json", r#"{ "extends": "/base.json" }"#),
            ("base.json", "{}"),
        ]);
        assert_eq!(
            tree.read(""),
            Err(TsconfigError::MissingBase {
                file: "tsconfig.json".to_owned(),
                extends: "/base.json".to_owned(),
            })
        );
    }

    #[test]
    fn an_extends_of_one_dot_names_the_tsconfig_of_its_own_folder_so_it_is_a_circle() {
        let tree = Tree::new(&[("a/b/tsconfig.json", r#"{ "extends": "." }"#)]);
        assert_eq!(
            tree.read("a/b"),
            Err(TsconfigError::Circular {
                chain: ["a/b/tsconfig.json", "a/b/tsconfig.json"]
                    .map(str::to_owned)
                    .to_vec()
            })
        );
    }

    #[test]
    fn an_extends_of_two_dots_names_the_tsconfig_of_the_folder_above() {
        let tree = Tree::new(&[
            (
                "a/tsconfig.json",
                r#"{ "compilerOptions": { "paths": { "@/*": ["src/*"] } } }"#,
            ),
            ("a/b/tsconfig.json", r#"{ "extends": ".." }"#),
        ]);
        assert_eq!(tree.aliases("a/b").paths, vec![alias("@/*", &["a/src/*"])]);
    }

    #[test]
    fn a_relative_base_above_the_top_of_the_repository_is_missing() {
        let tree = Tree::new(&[("tsconfig.json", r#"{ "extends": "../shared/base.json" }"#)]);
        assert!(matches!(
            tree.read(""),
            Err(TsconfigError::MissingBase { .. })
        ));
    }

    #[test]
    fn a_comment_is_an_error_that_names_the_file_and_says_what_is_wrong() {
        let tree = Tree::new(&[(
            "app/tsconfig.json",
            "{\n  // the paths\n  \"compilerOptions\": {}\n}\n",
        )]);
        let error = tree.read("app").expect_err("a comment is not JSON");
        assert!(
            matches!(&error, TsconfigError::NotJson { file, .. } if file == "app/tsconfig.json")
        );
        let text = error.to_string();
        assert!(
            text.starts_with("app/tsconfig.json: the file is not valid JSON ("),
            "{text}"
        );
        assert!(text.contains("line 2"), "{text}");
        assert!(
            text.contains("comments and trailing commas are not allowed"),
            "{text}"
        );
    }

    #[test]
    fn a_trailing_comma_is_an_error_that_names_the_file() {
        let tree = Tree::new(&[("tsconfig.json", r#"{ "compilerOptions": {}, }"#)]);
        assert!(matches!(
            tree.read(""),
            Err(TsconfigError::NotJson { file, .. }) if file == "tsconfig.json"
        ));
    }

    #[test]
    fn a_file_that_is_not_json_in_the_chain_is_named_not_the_file_that_extends_it() {
        let tree = Tree::new(&[
            ("tsconfig.json", r#"{ "extends": "./base.json" }"#),
            ("base.json", "{ nope"),
        ]);
        assert!(matches!(
            tree.read(""),
            Err(TsconfigError::NotJson { file, .. }) if file == "base.json"
        ));
    }

    #[test]
    fn a_byte_order_mark_is_not_an_error() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            "\u{feff}{ \"compilerOptions\": { \"baseUrl\": \".\" } }",
        )]);
        assert_eq!(tree.aliases("").base_url, Some(String::new()));
    }

    #[test]
    fn a_file_that_cannot_be_read_is_an_error_that_names_it() {
        let files: BTreeSet<String> = ["tsconfig.json".to_owned()].into();
        let error = read_aliases("", &files, |_| {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
        })
        .expect_err("the file cannot be read");
        assert_eq!(
            error,
            TsconfigError::Unreadable {
                file: "tsconfig.json".to_owned(),
                message: "denied".to_owned(),
            }
        );
    }

    #[test]
    fn a_value_of_the_wrong_kind_is_an_error_that_names_the_file_and_the_key() {
        for (text, key) in [
            (r#"{ "extends": 3 }"#, "extends"),
            (r#"{ "extends": ["./a.json", 3] }"#, "extends"),
            (r#"{ "compilerOptions": [] }"#, "compilerOptions"),
            (
                r#"{ "compilerOptions": { "baseUrl": 3 } }"#,
                "compilerOptions.baseUrl",
            ),
            (
                r#"{ "compilerOptions": { "paths": [] } }"#,
                "compilerOptions.paths",
            ),
            (
                r#"{ "compilerOptions": { "paths": { "@/*": "src/*" } } }"#,
                "compilerOptions.paths",
            ),
            (
                r#"{ "compilerOptions": { "paths": { "@/*": [1] } } }"#,
                "compilerOptions.paths",
            ),
        ] {
            let tree = Tree::new(&[("tsconfig.json", text)]);
            assert!(
                matches!(
                    tree.read(""),
                    Err(TsconfigError::WrongShape { file, key: found, .. })
                        if file == "tsconfig.json" && found == Some(key)
                ),
                "{text}"
            );
        }
    }

    #[test]
    fn a_top_level_that_is_not_an_object_is_an_error_that_names_the_file() {
        let tree = Tree::new(&[("tsconfig.json", "[]")]);
        let error = tree.read("").expect_err("an array is not a tsconfig");
        assert_eq!(
            error.to_string(),
            "tsconfig.json: the top level must be an object"
        );
    }

    #[test]
    fn a_value_of_the_wrong_kind_says_what_it_must_be() {
        let tree = Tree::new(&[("tsconfig.json", r#"{ "extends": 3 }"#)]);
        let error = tree.read("").expect_err("a number is not a base");
        assert_eq!(
            error.to_string(),
            "tsconfig.json: `extends` must be a string or a list of strings"
        );
    }

    #[test]
    fn a_null_value_counts_as_no_value() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "extends": null, "compilerOptions": { "baseUrl": null, "paths": null } }"#,
        )]);
        let found = tree.aliases("");
        assert_eq!(found.base_url, None);
        assert_eq!(found.paths, Vec::new());
    }

    #[test]
    fn a_target_that_leaves_the_repository_is_not_listed() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "compilerOptions": { "paths": { "x": ["../outside/x", "/abs/x", "inside/x"] } } }"#,
        )]);
        assert_eq!(tree.aliases("").paths, vec![alias("x", &["inside/x"])]);
    }

    #[test]
    fn a_base_url_outside_the_repository_is_none_and_lists_no_relative_target() {
        let tree = Tree::new(&[(
            "tsconfig.json",
            r#"{ "compilerOptions": { "baseUrl": "..", "paths": { "x": ["x"], "y": ["${configDir}/y"] } } }"#,
        )]);
        let found = tree.aliases("");
        assert_eq!(found.base_url, None);
        assert_eq!(found.paths, vec![alias("x", &[]), alias("y", &["y"])]);
    }
}
