//! The alias resolver of the path-alias design (docs/design/ts-aliases.md, "Resolving an
//! alias"). It turns an import string that is not relative into the committed file that
//! `paths` or `baseUrl` of the governing `tsconfig.json` leads to, in the order that
//! TypeScript uses. [`AliasMap`] reads the `tsconfig.json` files that govern the TypeScript
//! files of a run, once for each governing file, and gives the resolver the right one for a
//! folder.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;

use crate::tsconfig::{
    ALIAS_KEY_TEXT, PathAlias, TsconfigAliases, TsconfigError, folder_of, governing, is_tsconfig,
    read_aliases, sets_paths,
};
use crate::typescript_imports::{committed_file, is_relative, join_folder, names_folder};

/// The folder name that holds the packages of a library, which git does not commit.
const LIBRARY_FOLDER: &str = "node_modules";

/// The file that the import `specifier` names through the aliases of a `tsconfig.json`, or
/// `None` when no committed file is named: a library, or a string that no alias leads out of.
///
/// `files` is the set of files that git would commit. A relative `specifier` is never
/// touched: it has no target here, and the relative-import resolution of
/// [`typescript_imports`](crate::typescript_imports::typescript_imports) is the one place that
/// reads it.
///
/// The order is the one of TypeScript:
///
/// 1. `paths`. The pattern with the longest prefix before its `*` is the only one used, and
///    the first pattern wins a tie. A pattern with no `*` matches only itself. The `*` binds
///    to the rest of the string and is put into each target. Each target is tried in order,
///    and resolves as a relative import does. The first target that names a committed file
///    is the answer.
/// 2. `baseUrl`, when no entry of `paths` gives a target: the string resolves against
///    that folder as a relative import does.
///
/// A target in a `node_modules` folder is a library, and so is a target that names no
/// committed file: neither gives an answer.
#[must_use]
pub fn resolve_alias(
    specifier: &str,
    aliases: &TsconfigAliases,
    files: &BTreeSet<String>,
) -> Option<String> {
    if is_relative(specifier) || specifier.starts_with('/') {
        return None;
    }
    let from_paths = best_match(specifier, &aliases.paths).and_then(|(alias, bound)| {
        alias.targets.iter().find_map(|target| {
            let written = match bound {
                Some(rest) => target.replacen('*', rest, 1),
                None => target.clone(),
            };
            committed(&written, files)
        })
    });
    from_paths.or_else(|| {
        let base_url = aliases.base_url.as_deref()?;
        committed(&format!("{base_url}/{specifier}"), files)
    })
}

/// The entry whose pattern has the longest prefix before its `*` among those that match
/// `specifier`, the first one on a tie, with the part of the string that its `*` binds to
/// (`None` for a pattern with no `*`, which matches only itself).
fn best_match<'a>(
    specifier: &'a str,
    paths: &'a [PathAlias],
) -> Option<(&'a PathAlias, Option<&'a str>)> {
    let mut best: Option<(&PathAlias, Option<&str>, usize)> = None;
    for alias in paths {
        let (prefix_length, bound) = match alias.pattern.split_once('*') {
            None => {
                if alias.pattern != specifier {
                    continue;
                }
                (alias.pattern.len(), None)
            }
            Some((prefix, suffix)) => {
                // The prefix and the suffix must not share a character of the string.
                let Some(rest) = specifier
                    .strip_prefix(prefix)
                    .and_then(|rest| rest.strip_suffix(suffix))
                else {
                    continue;
                };
                (prefix.len(), Some(rest))
            }
        };
        if best.is_none_or(|(_, _, longest)| prefix_length > longest) {
            best = Some((alias, bound, prefix_length));
        }
    }
    best.map(|(alias, bound, _)| (alias, bound))
}

/// The committed file that the path `written` names, as a relative import names it. `None`
/// when no committed file is named, when the path leaves the repository, and when it is in a
/// `node_modules` folder.
fn committed(written: &str, files: &BTreeSet<String>) -> Option<String> {
    let base = join_folder("", written)?;
    if base.split('/').any(|part| part == LIBRARY_FOLDER) {
        return None;
    }
    committed_file(&base, names_folder(written), files)
}

/// The aliases that govern the TypeScript files of one run: the `tsconfig.json` of each folder
/// that holds one of those files, read once for each governing file, however many folders it
/// governs (docs/design/ts-aliases.md, "Speed").
#[derive(Debug, Default)]
pub struct AliasMap {
    /// The aliases of each governing `tsconfig.json`, by its path.
    configs: BTreeMap<String, TsconfigAliases>,
    /// The governing `tsconfig.json` of each folder that holds a TypeScript file, `None` when
    /// no `tsconfig.json` is in the folder or above it.
    governing: BTreeMap<String, Option<String>>,
}

/// Why the aliases of the TypeScript files of a run cannot be read. The text of
/// [`fmt::Display`] names the file and says what is wrong, and never says how to leave a rule
/// out of the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AliasError {
    /// A file of a governing chain cannot be read, is not JSON, or is not a chain.
    Chain(TsconfigError),
    /// A `tsconfig*.json` over a TypeScript file has a `"paths"` key, and the governing chain
    /// does not include it: proctor would miss its aliases.
    NotInChain {
        /// The file with the key.
        tsconfig: String,
        /// The `tsconfig.json` that governs `typescript_file`, when one does.
        governing: Option<String>,
        /// A TypeScript file that `tsconfig` covers.
        typescript_file: String,
    },
}

impl fmt::Display for AliasError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chain(error) => error.fmt(formatter),
            Self::NotInChain {
                tsconfig,
                governing,
                typescript_file,
            } => {
                let nearest = match governing {
                    Some(governing) => format!(
                        "the nearest tsconfig.json, {governing}, does not extend it, so proctor does not read it"
                    ),
                    None => {
                        "no tsconfig.json is in its folder or above it, so proctor does not read it"
                            .to_owned()
                    }
                };
                write!(
                    formatter,
                    "{tsconfig}: the file has a `{ALIAS_KEY_TEXT}` key, and it covers the TypeScript file {typescript_file}, but {nearest}; imports of that file may use aliases that proctor can't follow, so a clean result would prove nothing. Put the key in the nearest tsconfig.json, or have that file extend {tsconfig}"
                )
            }
        }
    }
}

impl std::error::Error for AliasError {}

/// What the search for a `tsconfig*.json` that no chain reads shares between folders.
struct TsconfigCheck<'a> {
    /// The `tsconfig*.json` files of each folder.
    by_folder: BTreeMap<&'a str, Vec<&'a String>>,
    /// Whether a file sets `"paths"`, found once for each file.
    sets: BTreeMap<&'a String, bool>,
}

impl<'a> TsconfigCheck<'a> {
    fn new(files: &'a BTreeSet<String>) -> Self {
        let mut by_folder: BTreeMap<&str, Vec<&String>> = BTreeMap::new();
        for file in files.iter().filter(|file| is_tsconfig(file)) {
            by_folder.entry(folder_of(file)).or_default().push(file);
        }
        Self {
            by_folder,
            sets: BTreeMap::new(),
        }
    }
}

impl AliasMap {
    /// Reads the aliases that govern each of the TypeScript files `typescript`: the checked ones
    /// that are in a layer. `files` is the set of files that git would commit, and `read` gives
    /// the bytes of one of them.
    ///
    /// # Errors
    ///
    /// An [`AliasError`] when a file of a governing chain cannot be read, is not strict JSON, or
    /// is not a chain (a relative `extends` that names no committed file, or a circle); or when
    /// a `tsconfig*.json` in the folder of a TypeScript file, or above it, has a `"paths"` key
    /// and the governing chain of that file does not include it. The last check is a search for
    /// the text of the key: a file that no chain reads is not parsed.
    pub fn read<F>(
        typescript: &[&str],
        files: &BTreeSet<String>,
        read: F,
    ) -> Result<Self, AliasError>
    where
        F: Fn(&str) -> io::Result<Vec<u8>>,
    {
        let mut map = Self::default();
        // The first TypeScript file of each folder, for the message about a file out of a chain.
        let mut first_file: BTreeMap<&str, &str> = BTreeMap::new();
        for path in typescript {
            let folder = folder_of(path);
            if first_file.contains_key(folder) {
                continue;
            }
            let _ = first_file.insert(folder, path);
            map.add_folder(folder, files, &read)?;
        }
        let mut check = TsconfigCheck::new(files);
        for (folder, typescript_file) in &first_file {
            map.check_folder(folder, typescript_file, &mut check, &read)?;
        }
        Ok(map)
    }

    /// Like [`AliasMap::read`], but a folder that the rows of "When proctor can't read it" stop
    /// does not stop the others: it has no alias in the map, and its error is in the second
    /// part of the result, by the folder (docs/design/ts-aliases.md, "The draft"). The
    /// errors come in the byte order of the folders.
    pub fn read_each_folder<F>(
        typescript: &[&str],
        files: &BTreeSet<String>,
        read: F,
    ) -> (Self, BTreeMap<String, AliasError>)
    where
        F: Fn(&str) -> io::Result<Vec<u8>>,
    {
        let mut map = Self::default();
        let mut stopped = BTreeMap::new();
        let mut folders: BTreeMap<&str, &str> = BTreeMap::new();
        for path in typescript {
            let _ = folders.entry(folder_of(path)).or_insert(path);
        }
        let mut check = TsconfigCheck::new(files);
        for (folder, typescript_file) in folders {
            let result = map
                .add_folder(folder, files, &read)
                .and_then(|()| map.check_folder(folder, typescript_file, &mut check, &read));
            if let Err(error) = result {
                let _ = map.governing.remove(folder);
                let _ = stopped.insert(folder.to_owned(), error);
            }
        }
        (map, stopped)
    }

    /// Notes the governing `tsconfig.json` of `folder`, and reads its chain unless an earlier
    /// folder had it read.
    fn add_folder<F>(
        &mut self,
        folder: &str,
        files: &BTreeSet<String>,
        read: &F,
    ) -> Result<(), AliasError>
    where
        F: Fn(&str) -> io::Result<Vec<u8>>,
    {
        let config = governing(folder, files);
        if let Some(config) = &config
            && !self.configs.contains_key(config)
            && let Some(aliases) = read_aliases(folder, files, read).map_err(AliasError::Chain)?
        {
            let _ = self.configs.insert(config.clone(), aliases);
        }
        let _ = self.governing.insert(folder.to_owned(), config);
        Ok(())
    }

    /// The row of "When proctor can't read it" for a `tsconfig*.json` that no chain reads, for
    /// the folder `folder`. `typescript_file` is the first TypeScript file of the folder.
    fn check_folder<F>(
        &self,
        folder: &str,
        typescript_file: &str,
        check: &mut TsconfigCheck<'_>,
        read: &F,
    ) -> Result<(), AliasError>
    where
        F: Fn(&str) -> io::Result<Vec<u8>>,
    {
        let governing = self.governing.get(folder).and_then(Option::as_ref);
        let chain: &[String] = governing
            .and_then(|config| self.configs.get(config))
            .map_or(&[], |aliases| aliases.chain.as_slice());
        let mut above = folder;
        loop {
            for tsconfig in check.by_folder.get(above).into_iter().flatten() {
                if chain.contains(tsconfig) {
                    continue;
                }
                let found = if let Some(known) = check.sets.get(tsconfig) {
                    *known
                } else {
                    let bytes = read(tsconfig).map_err(|error| {
                        AliasError::Chain(TsconfigError::Unreadable {
                            file: (*tsconfig).clone(),
                            message: error.to_string(),
                        })
                    })?;
                    let found = sets_paths(&bytes);
                    let _ = check.sets.insert(tsconfig, found);
                    found
                };
                if found {
                    return Err(AliasError::NotInChain {
                        tsconfig: (*tsconfig).clone(),
                        governing: governing.cloned(),
                        typescript_file: typescript_file.to_owned(),
                    });
                }
            }
            if above.is_empty() {
                break;
            }
            above = folder_of(above);
        }
        Ok(())
    }

    /// The file that the import `specifier`, written in a file of `folder`, names through the
    /// aliases that govern that folder, or `None` ([`resolve_alias`]). A folder that no
    /// `tsconfig.json` governs, and a folder that [`AliasMap::read`] did not see, have no alias.
    #[must_use]
    pub fn resolve(
        &self,
        folder: &str,
        specifier: &str,
        files: &BTreeSet<String>,
    ) -> Option<String> {
        let config = self.governing.get(folder)?.as_ref()?;
        resolve_alias(specifier, self.configs.get(config)?, files)
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of pure functions: the resolver, and the choice of the `tsconfig.json` that
    //! governs a folder. The binary shows the result of both, so the tests here pin the cases
    //! that its output alone does not tell apart.

    use super::*;
    use crate::tsconfig::PathAlias;

    fn files(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|file| (*file).to_owned()).collect()
    }

    fn alias(pattern: &str, targets: &[&str]) -> PathAlias {
        PathAlias {
            pattern: pattern.to_owned(),
            targets: targets.iter().map(|target| (*target).to_owned()).collect(),
        }
    }

    fn aliases(base_url: Option<&str>, paths: Vec<PathAlias>) -> TsconfigAliases {
        TsconfigAliases {
            config: "tsconfig.json".to_owned(),
            chain: vec!["tsconfig.json".to_owned()],
            base_url: base_url.map(str::to_owned),
            paths,
        }
    }

    fn resolve(
        specifier: &str,
        base_url: Option<&str>,
        paths: Vec<PathAlias>,
        list: &[&str],
    ) -> Option<String> {
        resolve_alias(specifier, &aliases(base_url, paths), &files(list))
    }

    #[test]
    fn a_star_pattern_puts_the_rest_of_the_string_into_the_target() {
        let found = resolve(
            "@/lib/money",
            None,
            vec![alias("@/*", &["app/src/*"])],
            &["app/src/lib/money.ts"],
        );
        assert_eq!(found, Some("app/src/lib/money.ts".to_owned()));
    }

    #[test]
    fn a_target_resolves_as_a_relative_import_does() {
        let paths = || vec![alias("@/*", &["src/*"])];
        let cases = [
            ("@/a", "src/a.tsx"),
            ("@/a", "src/a/index.ts"),
            ("@/a.js", "src/a.ts"),
        ];
        for (specifier, file) in cases {
            assert_eq!(
                resolve(specifier, None, paths(), &[file]),
                Some(file.to_owned()),
                "{specifier} names {file}"
            );
        }
        // A stylesheet is never a target.
        assert_eq!(resolve("@/a.css", None, paths(), &["src/a.css"]), None);
    }

    #[test]
    fn the_empty_rest_of_a_star_pattern_names_the_index_of_the_target_folder() {
        let found = resolve(
            "@/",
            None,
            vec![alias("@/*", &["src/*"])],
            &["src/index.ts"],
        );
        assert_eq!(found, Some("src/index.ts".to_owned()));
    }

    #[test]
    fn the_pattern_with_the_longest_prefix_wins() {
        let paths = vec![
            alias("*", &["fallback/*"]),
            alias("@/*", &["short/*"]),
            alias("@/lib/*", &["long/*"]),
        ];
        let found = resolve(
            "@/lib/money",
            None,
            paths,
            &[
                "fallback/@/lib/money.ts",
                "short/lib/money.ts",
                "long/money.ts",
            ],
        );
        assert_eq!(found, Some("long/money.ts".to_owned()));
    }

    #[test]
    fn the_longest_prefix_wins_even_when_its_target_names_no_file() {
        let paths = vec![alias("@/*", &["short/*"]), alias("@/lib/*", &["long/*"])];
        let found = resolve("@/lib/money", None, paths, &["short/lib/money.ts"]);
        assert_eq!(found, None);
    }

    #[test]
    fn the_first_of_two_patterns_with_the_same_prefix_wins() {
        let paths = vec![alias("@/*.js", &["first/*"]), alias("@/*", &["second/*"])];
        let found = resolve("@/a.js", None, paths, &["first/a.ts", "second/a.js"]);
        assert_eq!(found, Some("first/a.ts".to_owned()));
    }

    #[test]
    fn a_pattern_with_a_suffix_must_match_the_suffix() {
        let paths = vec![alias("@/*.svg", &["icons/*.ts"])];
        assert_eq!(
            resolve("@/a.png", None, paths.clone(), &["icons/a.ts"]),
            None
        );
        assert_eq!(
            resolve("@/a.svg", None, paths, &["icons/a.ts"]),
            Some("icons/a.ts".to_owned())
        );
    }

    #[test]
    fn a_pattern_cannot_match_with_its_prefix_and_suffix_overlapping() {
        let paths = vec![alias("ab*ba", &["x/*"])];
        assert_eq!(resolve("aba", None, paths, &["x/.ts", "x/index.ts"]), None);
    }

    #[test]
    fn a_pattern_with_no_star_matches_only_itself() {
        let paths = vec![alias("ui", &["src/ui/index.ts"])];
        let list = ["src/ui/index.ts", "src/ui/index.ts/more.ts"];
        assert_eq!(
            resolve("ui", None, paths.clone(), &list),
            Some("src/ui/index.ts".to_owned())
        );
        assert_eq!(resolve("ui/button", None, paths.clone(), &list), None);
        assert_eq!(resolve("uix", None, paths, &list), None);
    }

    #[test]
    fn the_first_committed_target_wins() {
        let paths = vec![alias("@/*", &["gen/*", "src/*", "old/*"])];
        let list = ["src/a.ts", "old/a.ts"];
        assert_eq!(
            resolve("@/a", None, paths.clone(), &list),
            Some("src/a.ts".to_owned())
        );
        assert_eq!(
            resolve("@/a", None, paths, &["gen/a.ts", "src/a.ts"]),
            Some("gen/a.ts".to_owned())
        );
    }

    #[test]
    fn a_target_in_node_modules_is_a_library() {
        let paths = vec![alias("react", &["node_modules/react/index.ts"])];
        let found = resolve("react", None, paths, &["node_modules/react/index.ts"]);
        assert_eq!(found, None);
    }

    #[test]
    fn a_node_modules_folder_below_the_top_is_a_library_too() {
        let paths = vec![alias("lib/*", &["app/node_modules/lib/*"])];
        let found = resolve("lib/a", None, paths, &["app/node_modules/lib/a.ts"]);
        assert_eq!(found, None);
    }

    #[test]
    fn a_target_in_node_modules_gives_way_to_the_next_committed_target() {
        let paths = vec![alias("lib/*", &["node_modules/lib/*", "vendor/lib/*"])];
        let list = ["node_modules/lib/a.ts", "vendor/lib/a.ts"];
        assert_eq!(
            resolve("lib/a", None, paths, &list),
            Some("vendor/lib/a.ts".to_owned())
        );
    }

    #[test]
    fn a_folder_that_only_starts_with_node_modules_is_not_a_library() {
        let paths = vec![alias("lib/*", &["node_modules_copy/*"])];
        let found = resolve("lib/a", None, paths, &["node_modules_copy/a.ts"]);
        assert_eq!(found, Some("node_modules_copy/a.ts".to_owned()));
    }

    #[test]
    fn a_target_that_names_no_committed_file_is_a_library() {
        let paths = vec![alias("@/*", &["src/*"])];
        assert_eq!(resolve("@/missing", None, paths, &["src/other.ts"]), None);
    }

    #[test]
    fn a_string_that_no_pattern_matches_and_no_base_url_covers_has_no_target() {
        let paths = vec![alias("@/*", &["src/*"])];
        assert_eq!(
            resolve("react", None, paths, &["src/react.ts", "react.ts"]),
            None
        );
    }

    #[test]
    fn base_url_is_tried_when_no_path_matches() {
        let found = resolve(
            "lib/money",
            Some("app/src"),
            Vec::new(),
            &["app/src/lib/money.ts"],
        );
        assert_eq!(found, Some("app/src/lib/money.ts".to_owned()));
    }

    #[test]
    fn base_url_at_the_top_resolves_against_the_top() {
        let found = resolve("lib/money", Some(""), Vec::new(), &["lib/money.ts"]);
        assert_eq!(found, Some("lib/money.ts".to_owned()));
    }

    #[test]
    fn base_url_is_tried_when_the_matching_path_gives_no_file() {
        let paths = vec![alias("@/*", &["src/*"])];
        let found = resolve("@/a", Some("base"), paths, &["base/@/a.ts"]);
        assert_eq!(found, Some("base/@/a.ts".to_owned()));
    }

    #[test]
    fn paths_come_before_base_url() {
        let paths = vec![alias("lib/*", &["mapped/*"])];
        let list = ["mapped/a.ts", "base/lib/a.ts"];
        assert_eq!(
            resolve("lib/a", Some("base"), paths, &list),
            Some("mapped/a.ts".to_owned())
        );
    }

    #[test]
    fn a_package_name_under_base_url_that_names_no_file_is_a_library() {
        let found = resolve("react", Some("src"), Vec::new(), &["src/other.ts"]);
        assert_eq!(found, None);
    }

    #[test]
    fn a_base_url_in_node_modules_is_a_library() {
        let found = resolve(
            "a",
            Some("node_modules/x"),
            Vec::new(),
            &["node_modules/x/a.ts"],
        );
        assert_eq!(found, None);
    }

    #[test]
    fn a_relative_import_is_never_touched() {
        let paths = vec![alias("*", &["src/*"])];
        let list = ["src/a.ts", "src/./a.ts", "a.ts", "src/../a.ts"];
        for specifier in ["./a", "../a", ".", "..", "./", "/a"] {
            assert_eq!(
                resolve(specifier, Some("src"), paths.clone(), &list),
                None,
                "{specifier} has no alias target"
            );
        }
    }

    #[test]
    fn a_rest_that_climbs_out_of_the_repository_names_no_file() {
        let paths = vec![alias("@/*", &["src/*"])];
        assert_eq!(
            resolve("@/../../a", None, paths, &["a.ts", "src/a.ts"]),
            None
        );
    }

    use std::cell::RefCell;

    /// A tree of files, each with its text, and the files that `AliasMap::read` asked for.
    struct Tree {
        texts: BTreeMap<&'static str, &'static str>,
        asked: RefCell<Vec<String>>,
    }

    impl Tree {
        fn new(texts: &[(&'static str, &'static str)]) -> Self {
            Self {
                texts: texts.iter().copied().collect(),
                asked: RefCell::new(Vec::new()),
            }
        }

        fn read(&self, typescript: &[&str]) -> Result<AliasMap, AliasError> {
            let files: BTreeSet<String> = self.texts.keys().map(|key| (*key).to_owned()).collect();
            AliasMap::read(typescript, &files, |file| {
                self.asked.borrow_mut().push(file.to_owned());
                self.texts
                    .get(file)
                    .map(|text| text.as_bytes().to_vec())
                    .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no such file"))
            })
        }

        fn files(&self) -> BTreeSet<String> {
            self.texts.keys().map(|key| (*key).to_owned()).collect()
        }
    }

    const AT_SRC: &str = r#"{ "compilerOptions": { "paths": { "@/*": ["./src/*"] } } }"#;

    #[test]
    fn a_folder_is_resolved_with_the_nearest_tsconfig_and_not_the_one_above() {
        let tree = Tree::new(&[
            ("tsconfig.json", AT_SRC),
            (
                "app/tsconfig.json",
                r#"{ "extends": "../tsconfig.json", "compilerOptions": { "paths": { "@/*": ["./lib/*"] } } }"#,
            ),
            ("src/a.ts", ""),
            ("app/lib/a.ts", ""),
            ("app/x.ts", ""),
            ("y.ts", ""),
        ]);
        let map = tree.read(&["app/x.ts", "y.ts"]).expect("the chains read");
        let files = tree.files();
        assert_eq!(
            map.resolve("app", "@/a", &files),
            Some("app/lib/a.ts".to_owned())
        );
        assert_eq!(map.resolve("", "@/a", &files), Some("src/a.ts".to_owned()));
    }

    #[test]
    fn a_folder_that_no_tsconfig_json_governs_has_no_alias() {
        let tree = Tree::new(&[("x/a.ts", ""), ("x/b.ts", ""), ("tsconfig.app.json", "{}")]);
        let map = tree.read(&["x/a.ts"]).expect("nothing to read");
        assert_eq!(map.resolve("x", "@/b", &tree.files()), None);
        // A folder that the map did not see has none either.
        assert_eq!(map.resolve("other", "@/b", &tree.files()), None);
    }

    #[test]
    fn a_governing_tsconfig_is_read_once_however_many_folders_it_governs() {
        let tree = Tree::new(&[
            ("tsconfig.json", AT_SRC),
            ("src/a/x.ts", ""),
            ("src/b/y.ts", ""),
            ("src/b/c/z.ts", ""),
        ]);
        let _ = tree
            .read(&["src/a/x.ts", "src/b/y.ts", "src/b/c/z.ts"])
            .expect("the chain reads");
        let asked = tree.asked.borrow();
        assert_eq!(
            asked.iter().filter(|file| *file == "tsconfig.json").count(),
            1,
            "{asked:?}"
        );
    }

    #[test]
    fn a_tsconfig_with_paths_out_of_the_chain_names_both_files_and_the_first_file_it_covers() {
        let tree = Tree::new(&[
            ("app/tsconfig.json", "{}"),
            ("app/tsconfig.app.json", AT_SRC),
            ("app/a/x.ts", ""),
            ("app/b/y.ts", ""),
        ]);
        assert_eq!(
            tree.read(&["app/a/x.ts", "app/b/y.ts"]).unwrap_err(),
            AliasError::NotInChain {
                tsconfig: "app/tsconfig.app.json".to_owned(),
                governing: Some("app/tsconfig.json".to_owned()),
                typescript_file: "app/a/x.ts".to_owned(),
            }
        );
    }

    #[test]
    fn with_no_governing_tsconfig_the_error_has_no_governing_file() {
        let tree = Tree::new(&[("tsconfig.base.json", AT_SRC), ("x.ts", "")]);
        assert_eq!(
            tree.read(&["x.ts"]).unwrap_err(),
            AliasError::NotInChain {
                tsconfig: "tsconfig.base.json".to_owned(),
                governing: None,
                typescript_file: "x.ts".to_owned(),
            }
        );
    }

    #[test]
    fn reading_each_folder_keeps_the_aliases_of_a_folder_that_is_not_stopped() {
        let tree = Tree::new(&[
            ("a/tsconfig.json", AT_SRC),
            ("a/src/lib/x.ts", ""),
            ("a/page.ts", ""),
            ("b/tsconfig.json", r#"{ "extends": "./gone.json" }"#),
            ("b/y.ts", ""),
            ("c/tsconfig.json", "{}"),
            ("c/tsconfig.app.json", AT_SRC),
            ("c/z.ts", ""),
        ]);
        let files = tree.files();
        let (map, stopped) =
            AliasMap::read_each_folder(&["a/page.ts", "b/y.ts", "c/z.ts"], &files, |file| {
                Ok(tree.texts[file].as_bytes().to_vec())
            });
        assert_eq!(
            stopped.keys().map(String::as_str).collect::<Vec<_>>(),
            ["b", "c"]
        );
        assert!(matches!(
            stopped["b"],
            AliasError::Chain(TsconfigError::MissingBase { .. })
        ));
        assert!(matches!(stopped["c"], AliasError::NotInChain { .. }));
        assert_eq!(
            map.resolve("a", "@/lib/x", &files),
            Some("a/src/lib/x.ts".to_owned())
        );
        assert_eq!(map.resolve("b", "@/lib/x", &files), None);
    }

    #[test]
    fn a_tsconfig_in_a_folder_below_or_beside_the_file_is_not_looked_at() {
        let tree = Tree::new(&[
            ("tsconfig.json", "{}"),
            ("app/x.ts", ""),
            ("app/deep/tsconfig.paths.json", AT_SRC),
            ("other/tsconfig.other.json", AT_SRC),
        ]);
        assert!(tree.read(&["app/x.ts"]).is_ok());
    }

    #[test]
    fn a_tsconfig_in_the_chain_or_without_paths_is_no_error() {
        let tree = Tree::new(&[
            ("tsconfig.json", r#"{ "extends": "./tsconfig.base.json" }"#),
            ("tsconfig.base.json", AT_SRC),
            ("tsconfig.node.json", r#"{ "compilerOptions": {} }"#),
            ("x.ts", ""),
        ]);
        assert!(tree.read(&["x.ts"]).is_ok());
    }

    #[test]
    fn a_tsconfig_that_no_chain_reads_and_cannot_be_read_is_an_error_naming_it() {
        let files: BTreeSet<String> = ["tsconfig.json", "tsconfig.app.json", "x.ts"]
            .iter()
            .map(|file| (*file).to_owned())
            .collect();
        let error = AliasMap::read(&["x.ts"], &files, |file| {
            if file == "tsconfig.json" {
                Ok(b"{}".to_vec())
            } else {
                Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
            }
        })
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "tsconfig.app.json: cannot read the file: denied"
        );
    }

    #[test]
    fn a_chain_error_is_shown_as_the_chain_shows_it() {
        let tree = Tree::new(&[("tsconfig.json", "{"), ("x.ts", "")]);
        let message = tree.read(&["x.ts"]).unwrap_err().to_string();
        assert!(
            message.starts_with("tsconfig.json: the file is not valid JSON"),
            "{message}"
        );
    }
}
