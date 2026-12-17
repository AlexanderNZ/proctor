//! The alias resolver of the path-alias design (docs/design/ts-aliases.md, "Resolving an
//! alias"). It turns an import string that is not relative into the committed file that
//! `paths` or `baseUrl` of the governing `tsconfig.json` leads to, in the order that
//! TypeScript uses.

use std::collections::BTreeSet;

use crate::tsconfig::{PathAlias, TsconfigAliases};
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

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: no rule uses the resolver yet, so no output of the built
    //! binary shows what it reads.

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
}
