//! The Java import resolver of L1 and L2 (docs/design/java-imports.md). A Java import names a
//! type, and Java puts the files of a package in a folder of the same name under a source
//! root. So [`source_roots`] finds the roots from the `package` lines of the checked Java
//! files, and [`import_targets`] finds the committed files that an import names under them.
//! No rule uses the resolver yet.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Bound;

use ast_grep_language::LanguageExt;

use crate::language::Language;
use crate::package_imports::name_parts;

/// The source roots of the checked Java files (docs/design/java-imports.md, "Where a
/// package's folders start"). A root is a folder written as a prefix of the paths under it:
/// empty for the top of the repository, else a path that ends in `/`, as `api/src/main/java/`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SourceRoots {
    /// The root that each file gives, by the path of the file.
    of_file: BTreeMap<String, String>,
    /// Each root once, in byte order.
    all: BTreeSet<String>,
}

impl SourceRoots {
    /// Each root once, in byte order.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.all.iter().map(String::as_str)
    }

    /// The root that the file `path` gives, or `None` when it gives none: a file with no
    /// package, a file whose folder does not end in its package's path, and a file that
    /// [`source_roots`] did not read.
    #[must_use]
    pub fn of_file(&self, path: &str) -> Option<&str> {
        self.of_file.get(path).map(String::as_str)
    }
}

/// Finds the source root of each Java file of `sources`, given as its path from the top of
/// the repository (with `/` between folders) and its text. The root of a file is its folder
/// less the path of the package that its `package` line names: `api/src/main/java/` for
/// `api/src/main/java/com/acme/Gift.java` with `package com.acme;`. A file with no `package`
/// line gives no root, and so does a file whose folder does not end in its package's path.
///
/// proctor opens no other file: the roots come from the files that it checks. Each file is
/// parsed once, so the cost grows with the size of the texts.
#[must_use]
pub fn source_roots<'a>(sources: impl IntoIterator<Item = (&'a str, &'a str)>) -> SourceRoots {
    let mut roots = SourceRoots::default();
    for (path, text) in sources {
        if let Some(root) = root_of(path, text) {
            let _ = roots.all.insert(root.clone());
            let _ = roots.of_file.insert(path.to_owned(), root);
        }
    }
    roots
}

/// The root of the Java file `path` whose text is `text`, or `None` when the file has no
/// `package` line or its folder does not end in the package's path.
fn root_of(path: &str, text: &str) -> Option<String> {
    let package = package_of(text)?;
    let mut folders: Vec<&str> = path.split('/').collect();
    // The last part is the name of the file.
    let _ = folders.pop();
    let start = folders.len().checked_sub(package.len())?;
    if folders[start..] != package[..] {
        return None;
    }
    Some(
        folders[..start]
            .iter()
            .fold(String::new(), |mut root, part| {
                root.push_str(part);
                root.push('/');
                root
            }),
    )
}

/// The parts of the package that the `package` line of the Java text `text` names, or `None`
/// when the text has no `package` line. Annotations, comments and white space are not part of
/// the name.
fn package_of(text: &str) -> Option<Vec<String>> {
    let tree = Language::Java.grammar().ast_grep(text);
    let declaration = tree
        .root()
        .children()
        .find(|node| node.kind() == "package_declaration")?;
    // The name is the last child that is a name: the annotations come before it.
    let name = declaration
        .children()
        .filter(|child| child.is_named() && child.kind() != "comment")
        .last()?;
    // The grammar ends a package line with a name: a name that is not written is a part with
    // no text, and no folder has that name, so the file gives no root.
    let mut parts = Vec::new();
    name_parts(&name, &mut parts);
    Some(parts.iter().map(|part| part.text().into_owned()).collect())
}

/// The name of one Java import, as written with `.` between its parts and with no `.*`.
/// `static` does not change it: the member of `import static a.b.Gift.NAME;` is read as part
/// of the name, as a nested type is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JavaImportName<'a> {
    /// `import a.b.Gift;` and `import static a.b.Gift.NAME;`: the name of a type or a member.
    Single(&'a str),
    /// `import a.b.*;` and `import static a.b.Gift.*;`: the name before the `.*`, a type or
    /// a package.
    Wildcard(&'a str),
}

/// The committed files that the import `name` of the Java file `importer` leads to, in byte
/// order (docs/design/java-imports.md, "Resolving an import"). `files` is the set of files
/// that git would commit, each one a path from the top of the repository with `/` between
/// folders.
///
/// Under each root, the target of a name is the file of its longest leading part, of two parts
/// or more, that is a committed `.java` file: `a/b/Gift.java` for `a.b.Gift.Line`. When more
/// than one root gives a file, the file under the root of `importer` wins, else the first by
/// path in byte order. A wildcard is tried as the name of a type first; when no root gives a
/// file for it, it names a package, and the targets are the `.java` files directly in the
/// package's folder under each root. Otherwise the import has no target: an empty list, as
/// for a library.
///
/// Each part of the name costs one lookup in `files` for each root; a wildcard of a package
/// costs, in addition, the files of its folders.
#[must_use]
pub fn import_targets(
    importer: &str,
    name: JavaImportName<'_>,
    roots: &SourceRoots,
    files: &BTreeSet<String>,
) -> Vec<String> {
    match name {
        JavaImportName::Single(name) => type_file(importer, name, roots, files)
            .into_iter()
            .collect(),
        JavaImportName::Wildcard(name) => match type_file(importer, name, roots, files) {
            Some(file) => vec![file],
            None => package_files(name, roots, files),
        },
    }
}

/// The file of the type that `name` names: under each root, the file of the longest leading
/// part of two parts or more; the file under the root of `importer` first, else the first by
/// path. `None` when no root gives a file.
fn type_file(
    importer: &str,
    name: &str,
    roots: &SourceRoots,
    files: &BTreeSet<String>,
) -> Option<String> {
    let parts: Vec<&str> = name.split('.').collect();
    let own = roots.of_file(importer);
    let mut first: Option<String> = None;
    for root in roots.iter() {
        let Some(file) = type_file_under(root, &parts, files) else {
            continue;
        };
        if own == Some(root) {
            return Some(file);
        }
        if first.as_ref().is_none_or(|first| file < *first) {
            first = Some(file);
        }
    }
    first
}

/// The file under `root` of the longest leading part of `parts`, of two parts or more, that is
/// a committed `.java` file. A name of one part names a type of no package, which no import
/// can name.
fn type_file_under(root: &str, parts: &[&str], files: &BTreeSet<String>) -> Option<String> {
    (2..=parts.len()).rev().find_map(|length| {
        let file = format!("{root}{}.java", parts[..length].join("/"));
        files.contains(&file).then_some(file)
    })
}

/// The committed `.java` files directly in the folder of the package `name` under each root,
/// in byte order. The files of its subfolders are in other packages.
fn package_files(name: &str, roots: &SourceRoots, files: &BTreeSet<String>) -> Vec<String> {
    let folder = name.replace('.', "/");
    let mut found = BTreeSet::new();
    for root in roots.iter() {
        let prefix = format!("{root}{folder}/");
        let below = files
            .range::<str, _>((Bound::Included(prefix.as_str()), Bound::Unbounded))
            .take_while(|file| file.starts_with(&prefix));
        for file in below {
            let rest = &file[prefix.len()..];
            if !rest.contains('/') && Language::of_path(rest) == Some(Language::Java) {
                let _ = found.insert(file.clone());
            }
        }
    }
    found.into_iter().collect()
}

#[cfg(test)]
mod tests {
    //! Unit tests of the two pure functions (docs/design/java-imports.md, "How we'll know it
    //! works", tests 1 and 2). The rules that use them are tested through the binary.

    use super::*;

    fn roots_of(sources: &[(&str, &str)]) -> SourceRoots {
        source_roots(sources.iter().copied())
    }

    fn all(roots: &SourceRoots) -> Vec<&str> {
        roots.iter().collect()
    }

    fn committed(paths: &[&str]) -> BTreeSet<String> {
        paths.iter().map(|path| (*path).to_owned()).collect()
    }

    #[test]
    fn the_root_of_a_file_is_its_folder_less_its_package_path() {
        let roots = roots_of(&[(
            "api/src/main/java/com/acme/gift/domain/Gift.java",
            "package com.acme.gift.domain;\nclass Gift {}\n",
        )]);
        assert_eq!(all(&roots), ["api/src/main/java/"]);
        assert_eq!(
            roots.of_file("api/src/main/java/com/acme/gift/domain/Gift.java"),
            Some("api/src/main/java/")
        );
    }

    #[test]
    fn a_package_at_the_top_of_the_repository_gives_the_empty_root() {
        let roots = roots_of(&[("com/acme/Gift.java", "package com.acme;\n")]);
        assert_eq!(all(&roots), [""]);
        assert_eq!(roots.of_file("com/acme/Gift.java"), Some(""));
    }

    #[test]
    fn a_package_line_with_an_annotation_comments_and_spaces_is_read() {
        let roots = roots_of(&[(
            "src/a/b/package-info.java",
            "/** Doc. */\n@Deprecated\npackage  a . /* c */ b ;\n",
        )]);
        assert_eq!(all(&roots), ["src/"]);
    }

    #[test]
    fn a_file_whose_folder_does_not_end_in_its_package_path_gives_no_root() {
        let roots = roots_of(&[
            ("src/main/java/com/acme/Gift.java", "package com.other;\n"),
            // The folder ends in the text `acme`, not in the folder `acme`.
            ("src/main/java/com/xacme/Item.java", "package com.acme;\n"),
            // The package is longer than the folders.
            ("acme/Order.java", "package com.acme;\n"),
            // The file is in the root, not in the package's folder.
            ("src/main/java/Line.java", "package com.acme;\n"),
        ]);
        assert_eq!(all(&roots), Vec::<&str>::new());
        assert_eq!(roots.of_file("src/main/java/com/acme/Gift.java"), None);
        assert_eq!(roots.of_file("src/main/java/Line.java"), None);
    }

    #[test]
    fn a_file_with_no_package_gives_no_root() {
        let roots = roots_of(&[
            ("src/Main.java", "class Main {}\n"),
            (
                "src/a/Doc.java",
                "// package a;\nclass Doc { String s = \"package a;\"; }\n",
            ),
        ]);
        assert_eq!(all(&roots), Vec::<&str>::new());
        assert_eq!(roots.of_file("src/Main.java"), None);
        assert_eq!(roots.of_file("src/a/Doc.java"), None);
    }

    #[test]
    fn a_package_line_with_no_name_gives_no_root() {
        let roots = roots_of(&[
            ("src/a/A.java", "@Deprecated package ;\n"),
            ("src/a/B.java", "package ;\n"),
            ("src/a/C.java", "package a.;\n"),
        ]);
        assert_eq!(all(&roots), Vec::<&str>::new());
    }

    #[test]
    fn the_roots_are_given_once_each_in_byte_order() {
        let roots = roots_of(&[
            ("web/src/main/java/a/A.java", "package a;\n"),
            ("api/src/test/java/a/b/T.java", "package a.b;\n"),
            ("api/src/main/java/a/B.java", "package a;\n"),
            ("api/src/main/java/a/b/C.java", "package a.b;\n"),
            ("Api/src/main/java/a/D.java", "package a;\n"),
            ("api/src/main/java/E.java", "class E {}\n"),
        ]);
        assert_eq!(
            all(&roots),
            [
                "Api/src/main/java/",
                "api/src/main/java/",
                "api/src/test/java/",
                "web/src/main/java/",
            ]
        );
        assert_eq!(
            roots.of_file("api/src/main/java/a/b/C.java"),
            Some("api/src/main/java/")
        );
    }

    #[test]
    fn a_file_that_was_not_read_gives_no_root() {
        let roots = roots_of(&[("src/a/A.java", "package a;\n")]);
        assert_eq!(roots.of_file("src/a/B.java"), None);
    }

    /// The repository of most resolver tests: a main root and a test root, a nested type's
    /// file, a package folder with a subfolder, and a file under no root.
    fn example() -> (SourceRoots, BTreeSet<String>) {
        let files = committed(&[
            "api/src/main/java/com/acme/gift/Gift.java",
            "api/src/main/java/com/acme/gift/GiftStore.java",
            "api/src/main/java/com/acme/gift/notes.txt",
            "api/src/main/java/com/acme/gift/sub/Deep.java",
            "api/src/main/java/com/acme/web/Page.java",
            "api/src/test/java/com/acme/gift/GiftTest.java",
            "vendor/org/lib/Thing.java",
        ]);
        let roots = roots_of(&[
            (
                "api/src/main/java/com/acme/gift/Gift.java",
                "package com.acme.gift;\n",
            ),
            (
                "api/src/test/java/com/acme/gift/GiftTest.java",
                "package com.acme.gift;\n",
            ),
        ]);
        (roots, files)
    }

    const IMPORTER: &str = "api/src/test/java/com/acme/gift/GiftTest.java";

    fn targets(name: JavaImportName<'_>) -> Vec<String> {
        let (roots, files) = example();
        import_targets(IMPORTER, name, &roots, &files)
    }

    #[test]
    fn an_import_of_a_top_level_type_leads_to_its_file() {
        assert_eq!(
            targets(JavaImportName::Single("com.acme.gift.GiftStore")),
            ["api/src/main/java/com/acme/gift/GiftStore.java"]
        );
    }

    #[test]
    fn an_import_of_a_nested_type_leads_to_the_file_of_its_top_level_type() {
        assert_eq!(
            targets(JavaImportName::Single("com.acme.gift.Gift.Line")),
            ["api/src/main/java/com/acme/gift/Gift.java"]
        );
        assert_eq!(
            targets(JavaImportName::Single("com.acme.gift.Gift.Line.Part")),
            ["api/src/main/java/com/acme/gift/Gift.java"]
        );
    }

    #[test]
    fn a_static_import_of_a_member_or_of_all_members_leads_to_the_file_of_its_type() {
        assert_eq!(
            targets(JavaImportName::Single("com.acme.gift.Gift.MAX")),
            ["api/src/main/java/com/acme/gift/Gift.java"]
        );
        assert_eq!(
            targets(JavaImportName::Wildcard("com.acme.gift.Gift")),
            ["api/src/main/java/com/acme/gift/Gift.java"]
        );
    }

    #[test]
    fn a_wildcard_of_a_nested_type_leads_to_the_file_of_its_top_level_type() {
        assert_eq!(
            targets(JavaImportName::Wildcard("com.acme.gift.Gift.Line")),
            ["api/src/main/java/com/acme/gift/Gift.java"]
        );
    }

    #[test]
    fn a_wildcard_of_a_package_leads_to_the_java_files_directly_in_its_folder_under_each_root() {
        assert_eq!(
            targets(JavaImportName::Wildcard("com.acme.gift")),
            [
                "api/src/main/java/com/acme/gift/Gift.java",
                "api/src/main/java/com/acme/gift/GiftStore.java",
                "api/src/test/java/com/acme/gift/GiftTest.java",
            ]
        );
        assert_eq!(
            targets(JavaImportName::Wildcard("com.acme.web")),
            ["api/src/main/java/com/acme/web/Page.java"]
        );
    }

    #[test]
    fn a_wildcard_of_a_package_with_no_java_file_directly_in_its_folder_has_no_target() {
        assert_eq!(
            targets(JavaImportName::Wildcard("com.acme")),
            Vec::<String>::new()
        );
        assert_eq!(
            targets(JavaImportName::Wildcard("com")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_wildcard_of_a_package_does_not_take_a_folder_whose_name_starts_the_same() {
        let files = committed(&[
            "src/a/b/One.java",
            "src/a/bc/Two.java",
            "src/a/b.d/Three.java",
        ]);
        let roots = roots_of(&[("src/a/b/One.java", "package a.b;\n")]);
        assert_eq!(
            import_targets(
                "src/a/b/One.java",
                JavaImportName::Wildcard("a.b"),
                &roots,
                &files
            ),
            ["src/a/b/One.java"]
        );
    }

    #[test]
    fn the_root_of_the_importing_file_wins_then_the_first_by_path() {
        let files = committed(&[
            "a/src/x/Gift.java",
            "b/src/x/Gift.java",
            "c/src/x/Gift.java",
            "c/src/x/Own.java",
            "d/src/x/Other.java",
        ]);
        let roots = roots_of(&[
            ("c/src/x/Own.java", "package x;\n"),
            ("b/src/x/Gift.java", "package x;\n"),
            ("a/src/x/Gift.java", "package x;\n"),
            ("d/src/x/Other.java", "package x;\n"),
        ]);
        let gift = JavaImportName::Single("x.Gift");
        assert_eq!(
            import_targets("c/src/x/Own.java", gift, &roots, &files),
            ["c/src/x/Gift.java"]
        );
        assert_eq!(
            import_targets("d/src/x/Other.java", gift, &roots, &files),
            ["a/src/x/Gift.java"]
        );
        // A file that gives no root has no root to win.
        assert_eq!(
            import_targets("c/src/y/Odd.java", gift, &roots, &files),
            ["a/src/x/Gift.java"]
        );
    }

    #[test]
    fn the_root_of_the_importing_file_wins_over_a_longer_name_under_another_root() {
        let files = committed(&[
            "a/x/Gift.java",
            "a/x/Gift/Line.java",
            "b/x/Gift.java",
            "b/x/Own.java",
        ]);
        let roots = roots_of(&[
            ("a/x/Gift/Line.java", "package x.Gift;\n"),
            ("b/x/Own.java", "package x;\n"),
        ]);
        let line = JavaImportName::Single("x.Gift.Line");
        assert_eq!(
            import_targets("b/x/Own.java", line, &roots, &files),
            ["b/x/Gift.java"]
        );
        assert_eq!(
            import_targets("a/x/Gift/Line.java", line, &roots, &files),
            ["a/x/Gift/Line.java"]
        );
    }

    #[test]
    fn a_library_name_that_ends_like_a_committed_file_under_no_root_is_not_followed() {
        assert_eq!(
            targets(JavaImportName::Single("org.lib.Thing")),
            Vec::<String>::new()
        );
        assert_eq!(
            targets(JavaImportName::Single("lib.Thing")),
            Vec::<String>::new()
        );
        assert_eq!(
            targets(JavaImportName::Wildcard("org.lib")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_name_with_no_committed_file_is_a_library() {
        assert_eq!(
            targets(JavaImportName::Single("java.util.List")),
            Vec::<String>::new()
        );
        assert_eq!(
            targets(JavaImportName::Single("com.acme.gift.Missing")),
            Vec::<String>::new()
        );
        assert_eq!(
            targets(JavaImportName::Wildcard("org.junit.Assert")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_name_of_one_part_is_no_type_and_a_file_that_is_not_java_is_no_target() {
        let files = committed(&["src/Gift.java", "src/a/Gift.kt", "src/a/B.java"]);
        let roots = roots_of(&[("src/a/B.java", "package a;\n")]);
        let resolve = |name| import_targets("src/a/B.java", name, &roots, &files);
        assert_eq!(
            resolve(JavaImportName::Single("Gift")),
            Vec::<String>::new()
        );
        assert_eq!(
            resolve(JavaImportName::Single("a.Gift")),
            Vec::<String>::new()
        );
        assert_eq!(resolve(JavaImportName::Wildcard("a")), ["src/a/B.java"]);
    }
}
