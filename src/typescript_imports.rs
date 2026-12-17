//! The TypeScript import reader of L1, L2 and L3 (docs/design/layers.md, "What 'depends on'
//! means" and "L3 `no-banned-package-import`", the TypeScript rows). It reads the imports of
//! a `.ts`, `.mts`, `.cts` or `.tsx` file from its syntax tree, and it names the file that a
//! relative import leads to from the list of files that git would commit.

use std::collections::BTreeSet;

use ast_grep_core::Node;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_language::{LanguageExt, SupportLang};

use crate::language::{JAVASCRIPT_EXTENSIONS, Language};
use crate::pattern::first_line_width;

/// One import that [`typescript_imports`] read: the string of the import and the file that it
/// names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeScriptImport {
    /// The text of the string, with no quotes: `./order` for `import { a } from "./order"`.
    pub specifier: String,
    /// The line where the text of the string starts, counted from 1.
    pub line: usize,
    /// The column where the text of the string starts (the character after the opening
    /// quote), counted from 1 in characters.
    pub column: usize,
    /// How many characters of its first line the text of the string covers, at least 1.
    pub width: usize,
    /// The name of the innermost function that holds the import, or `None` when no function
    /// holds it.
    pub function: Option<String>,
    /// True for `import type …`, `import type x = require("x")` and `export type … from`.
    /// A line that mixes types and values (`import { type A, b }`) is not type-only.
    pub type_only: bool,
    /// The file that the import names, or `None` when proctor cannot name one.
    pub target: Option<String>,
}

/// The endings of the TypeScript files that an import can name, in the order that the
/// reader tries them. `.d.ts` is last: a declaration file is the weakest answer.
const TYPESCRIPT_ENDINGS: [&str; 5] = [".ts", ".tsx", ".mts", ".cts", ".d.ts"];

/// Each JavaScript ending with the ending of its TypeScript twin, from the one list of
/// JavaScript extensions. TypeScript reads an import that ends in `.js` as the file with the
/// ending `.ts`: `js` becomes `ts` in `js`, `jsx`, `mjs` and `cjs`.
fn twin_endings() -> impl Iterator<Item = (String, String)> {
    JAVASCRIPT_EXTENSIONS.iter().map(|extension| {
        (
            format!(".{extension}"),
            format!(".{}", extension.replacen("js", "ts", 1)),
        )
    })
}

type TypeScriptNode<'r> = Node<'r, StrDoc<SupportLang>>;

/// Reads every import of the TypeScript file `path` whose text is `source`, in source order.
///
/// An import is one of these, when its module is written out as a string: `import … from "x"`,
/// `import "x"`, `export … from "x"`, `import x = require("x")`, `import("x")` and
/// `require("x")` (docs/design/layers.md, "What 'depends on' means"). An import with a
/// computed module, and the same words in a comment or in a string, are not read. A file
/// whose ending is not a TypeScript ending has no imports.
///
/// Only a relative `x` has a target: the first file of `files` that
/// the design lists for the import. `files` is the set of files that git would commit, each
/// one a path from the top of the repository with `/` between folders.
///
/// The tree is walked once, so the cost grows with the size of `source`. Each import costs
/// work in the length of its string and in the number of candidates, a fixed number.
#[must_use]
pub fn typescript_imports(
    path: &str,
    source: &str,
    files: &BTreeSet<String>,
) -> Vec<TypeScriptImport> {
    let Some(language @ (Language::TypeScript | Language::Tsx)) = Language::of_path(path) else {
        return Vec::new();
    };
    let tree = language.grammar().ast_grep(source);
    tree.root()
        .dfs()
        .filter_map(|node| read_import(&node))
        .map(|(string, type_only)| {
            let text = string.text();
            // A string is its text between two quotes, each one character wide.
            let specifier = text.get(1..text.len() - 1).unwrap_or_default().to_owned();
            let position = string.start_pos();
            TypeScriptImport {
                line: position.line() + 1,
                // The text starts one character after the quote.
                column: position.column(&string) + 2,
                width: first_line_width(&specifier),
                function: language.enclosing_function(&string),
                type_only,
                target: target(path, &specifier, files),
                specifier,
            }
        })
        .collect()
}

/// The string of the import that `node` is, and whether the import is type-only. `None` for a
/// node that is no import, and for an import whose module is not a plain string.
fn read_import<'r>(node: &TypeScriptNode<'r>) -> Option<(TypeScriptNode<'r>, bool)> {
    let kind = node.kind();
    match &*kind {
        "import_statement" => {
            // `import x = require("x")` holds its string in the clause, not in the statement.
            let string = node.field("source").or_else(|| {
                node.children()
                    .find(|child| child.kind() == "import_require_clause")
                    .and_then(|clause| clause.children().find(|part| part.kind() == "string"))
            })?;
            Some((string, has_type_word(node)))
        }
        "export_statement" => match node.field("source") {
            Some(string) => Some((string, has_type_word(node))),
            None => exported_require(node),
        },
        "call_expression" => {
            let callee = node.field("function")?;
            let is_import_call = callee.kind() == "import"
                || (callee.kind() == "identifier" && callee.text() == "require");
            let first_argument = node
                .field("arguments")?
                .children()
                .find(|child| child.is_named() && child.kind() != "comment")?;
            (is_import_call && first_argument.kind() == "string").then_some((first_argument, false))
        }
        _ => None,
    }
}

/// The string of `export import x = require("x")` and whether the import is type-only. The
/// grammar has no node for this form: it reads `export import x = require` as an alias of the
/// name `require` that ends in a missing `;`, and `("x");` as the statement after it. The
/// missing `;` (a child with no text) is what tells this form from a real alias followed by a
/// parenthesised string. `None` for any other export statement.
fn exported_require<'r>(export: &TypeScriptNode<'r>) -> Option<(TypeScriptNode<'r>, bool)> {
    let alias = export
        .children()
        .find(|child| child.kind() == "import_alias")?;
    let parts: Vec<_> = alias.children().collect();
    let last_name = parts.iter().rev().find(|part| part.is_named())?;
    let missing_semicolon = parts
        .last()
        .is_some_and(|part| part.kind() == ";" && part.text().is_empty());
    if !(last_name.kind() == "identifier" && last_name.text() == "require" && missing_semicolon) {
        return None;
    }
    let string = export
        .next()
        .filter(|next| next.kind() == "expression_statement")?
        .children()
        .find(|child| child.kind() == "parenthesized_expression")?
        .children()
        .find(|child| child.is_named() && child.kind() != "comment")
        .filter(|child| child.kind() == "string")?;
    // Before the `=`, `type b` is a named `type` and a named `b`; `b` alone is one name.
    let names_before_equals = parts
        .iter()
        .take_while(|part| part.kind() != "=")
        .filter(|part| part.is_named())
        .collect::<Vec<_>>();
    let type_only = names_before_equals.len() > 1 && names_before_equals[0].text() == "type";
    Some((string, type_only))
}

/// True when the statement has the word `type` as a direct child, as `import type { A } from
/// "a"` does, and not inside its braces. The check does not look at the place of the word: the
/// grammar gives a direct child that is the word `type` and has no name only to that form, and
/// a binding that is called `type` is a named child. The grammar reads `export type * from "x"`
/// as an error node that holds the word, so the check looks at that node too.
fn has_type_word(statement: &TypeScriptNode<'_>) -> bool {
    statement.children().any(|child| {
        (child.kind() == "type" && !child.is_named())
            || (child.kind() == "ERROR" && child.text() == "type")
    })
}

/// True when the import `specifier` is relative: `.`, `..`, or a path that starts with `./` or
/// `../`. A relative import names a file of the repository. Any other specifier names a package
/// or an alias (docs/design/layers.md, "What 'depends on' means" and "L3
/// `no-banned-package-import`").
#[must_use]
pub fn is_relative(specifier: &str) -> bool {
    matches!(specifier, "." | "..") || specifier.starts_with("./") || specifier.starts_with("../")
}

/// The file that the import `specifier` of the file `importer` names, or `None` for a
/// specifier that is not relative and for one that names no file in `files`.
fn target(importer: &str, specifier: &str, files: &BTreeSet<String>) -> Option<String> {
    if !is_relative(specifier) {
        return None;
    }
    let base = join(importer, specifier)?;
    committed_file(&base, names_folder(specifier), files)
}

/// The first file of `files` that an import of `base` can name, by the order of
/// [`candidates`]. `base` is a path from the top of the repository, and `is_folder` is true
/// when the import names a folder. The one place that turns a path into a file, for a relative
/// import and for an alias.
pub(crate) fn committed_file(
    base: &str,
    is_folder: bool,
    files: &BTreeSet<String>,
) -> Option<String> {
    candidates(base, is_folder)
        .into_iter()
        .find(|candidate| files.contains(candidate))
}

/// True when the relative `specifier` names a folder: it ends with `/`, or its last part is
/// `.` or `..`. TypeScript resolves such a specifier as the index of that folder and never as
/// a file of the same name beside the folder.
pub(crate) fn names_folder(specifier: &str) -> bool {
    specifier.ends_with('/') || matches!(specifier.rsplit('/').next(), Some("." | ".."))
}

/// The path of the relative `specifier` from the folder of `importer`, with `.` and `..`
/// worked out. `None` when the path leaves the top of the repository. A path at the top is the
/// empty string.
fn join(importer: &str, specifier: &str) -> Option<String> {
    // The last part is the file itself, so what stays is its folder.
    let folder = importer.rsplit_once('/').map_or("", |(folder, _)| folder);
    join_folder(folder, specifier)
}

/// The path of `relative` from `folder`, with `.` and `..` worked out. `folder` is a path from
/// the top of the repository, and the empty string is the top. `None` when the path leaves the
/// top of the repository.
pub(crate) fn join_folder(folder: &str, relative: &str) -> Option<String> {
    let mut parts: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                let _ = parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

/// The files that an import of `base` can name, from the best answer to the weakest
/// (docs/design/layers.md, "What 'depends on' means", the TypeScript row):
///
/// 1. `base` as written, when it ends as a TypeScript or a JavaScript file does;
/// 2. the TypeScript twin of a JavaScript ending on `base`; `base` with each TypeScript ending;
///    and `base/index` with each TypeScript ending;
/// 3. `base` with each JavaScript ending.
///
/// No other kind of file is ever listed, so a stylesheet or a JSON file is never a target.
/// `base` is the empty string for the top of the repository, which has an index and no name
/// that an ending can follow. When `is_folder` is true, `base` is a folder and only its
/// index files are listed: TypeScript never reads a folder name as the file beside it.
fn candidates(base: &str, is_folder: bool) -> Vec<String> {
    let mut found = Vec::new();
    if is_folder {
        return index_files(base);
    }
    let twins: Vec<(String, String)> = twin_endings().collect();
    let ends_as_script = TYPESCRIPT_ENDINGS
        .iter()
        .any(|ending| base.ends_with(ending))
        || twins
            .iter()
            .any(|(javascript, _)| base.ends_with(javascript.as_str()));
    if ends_as_script {
        found.push(base.to_owned());
    }
    if !base.is_empty() {
        found.extend(twins.iter().filter_map(|(javascript, typescript)| {
            let stem = base.strip_suffix(javascript.as_str())?;
            Some(format!("{stem}{typescript}"))
        }));
        found.extend(
            TYPESCRIPT_ENDINGS
                .iter()
                .map(|ending| format!("{base}{ending}")),
        );
    }
    found.extend(index_files(base));
    if !base.is_empty() {
        found.extend(
            twins
                .iter()
                .map(|(javascript, _)| format!("{base}{javascript}")),
        );
    }
    found
}

/// The index files of the folder `base` (the empty string for the top of the repository),
/// one for each TypeScript ending.
fn index_files(base: &str) -> Vec<String> {
    let index = if base.is_empty() {
        "index".to_owned()
    } else {
        format!("{base}/index")
    };
    TYPESCRIPT_ENDINGS
        .iter()
        .map(|ending| format!("{index}{ending}"))
        .collect()
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the rules that use it do not exist yet, so no output
    //! of the built binary shows what it reads. Each test runs on a `.ts` file and on a `.tsx`
    //! file, because the two have a grammar each.

    use super::*;

    /// What a test checks of each import: text, line, column, type-only and target.
    type Seen = (String, usize, usize, bool, Option<String>);

    const IMPORTERS: [&str; 2] = ["src/app/main.ts", "src/app/main.tsx"];

    fn files(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|file| (*file).to_owned()).collect()
    }

    fn read(path: &str, source: &str, list: &[&str]) -> Vec<Seen> {
        typescript_imports(path, source, &files(list))
            .into_iter()
            .map(|import| {
                (
                    import.specifier,
                    import.line,
                    import.column,
                    import.type_only,
                    import.target,
                )
            })
            .collect()
    }

    /// The specifiers and the targets only, the same for both kinds of importer.
    fn leads(source: &str, list: &[&str]) -> Vec<(String, Option<String>)> {
        let mut results = IMPORTERS.iter().map(|importer| {
            read(importer, source, list)
                .into_iter()
                .map(|(specifier, _, _, _, target)| (specifier, target))
                .collect::<Vec<_>>()
        });
        let first = results.next().unwrap_or_default();
        for other in results {
            assert_eq!(other, first, "the .tsx file reads as the .ts file");
        }
        first
    }

    /// The target of the one import `specifier`, written in `src/app/main.ts` and in
    /// `src/app/main.tsx`.
    fn target_of(specifier: &str, list: &[&str]) -> Option<String> {
        let source = format!("import \"{specifier}\";\n");
        let found = leads(&source, list);
        assert_eq!(found.len(), 1, "{specifier}");
        found.into_iter().next().and_then(|(_, target)| target)
    }

    fn seen(
        specifier: &str,
        line: usize,
        column: usize,
        type_only: bool,
        target: Option<&str>,
    ) -> Seen {
        (
            specifier.to_owned(),
            line,
            column,
            type_only,
            target.map(str::to_owned),
        )
    }

    /// The files `src/app/order.<ending>` for each ending from `index` on, so that the file
    /// with the ending at `index` is the first that the reader should find.
    fn from_ending(folder: &str, endings: &[&str], index: usize) -> Vec<String> {
        endings[index..]
            .iter()
            .map(|ending| format!("{folder}.{ending}"))
            .collect()
    }

    #[test]
    fn each_import_form_is_read_with_the_position_of_its_text_and_its_target() {
        let source = concat!(
            "import a from \"./a\";\n",
            "import { b } from './b';\n",
            "import * as c from \"./c\";\n",
            "import \"./d\";\n",
            "export * from \"./e\";\n",
            "export { f } from \"./f\";\n",
            "import g = require(\"./g\");\n",
            "const h = await import(\"./h\");\n",
            "const i = require('./i');\n",
        );
        let list = [
            "src/app/a.ts",
            "src/app/b.ts",
            "src/app/c.ts",
            "src/app/d.ts",
            "src/app/e.ts",
            "src/app/f.ts",
            "src/app/g.ts",
            "src/app/h.ts",
            "src/app/i.ts",
        ];
        let expected = [
            seen("./a", 1, 16, false, Some("src/app/a.ts")),
            seen("./b", 2, 20, false, Some("src/app/b.ts")),
            seen("./c", 3, 21, false, Some("src/app/c.ts")),
            seen("./d", 4, 9, false, Some("src/app/d.ts")),
            seen("./e", 5, 16, false, Some("src/app/e.ts")),
            seen("./f", 6, 20, false, Some("src/app/f.ts")),
            seen("./g", 7, 21, false, Some("src/app/g.ts")),
            seen("./h", 8, 25, false, Some("src/app/h.ts")),
            seen("./i", 9, 20, false, Some("src/app/i.ts")),
        ];

        for importer in IMPORTERS {
            assert_eq!(read(importer, source, &list), expected, "{importer}");
        }
    }

    #[test]
    fn the_column_counts_characters_and_the_import_may_start_after_other_code() {
        let source = "const é = 1; import { ü } from \"./a\";\n";

        for importer in IMPORTERS {
            assert_eq!(
                read(importer, source, &["src/app/a.ts"]),
                [seen("./a", 1, 33, false, Some("src/app/a.ts"))],
                "{importer}"
            );
        }
    }

    #[test]
    fn an_import_that_spans_lines_is_at_the_line_of_its_string() {
        let source = "import {\n  a,\n  b,\n} from \"./a\";\n";

        for importer in IMPORTERS {
            assert_eq!(
                read(importer, source, &["src/app/a.ts"]),
                [seen("./a", 4, 9, false, Some("src/app/a.ts"))],
                "{importer}"
            );
        }
    }

    #[test]
    fn an_import_inside_a_function_or_a_class_is_read() {
        let source = "function f() {\n  return require(\"./a\");\n}\nclass C {\n  async m() {\n    return import(\"./b\");\n  }\n}\n";

        assert_eq!(
            leads(source, &["src/app/a.ts", "src/app/b.ts"]),
            [
                ("./a".to_owned(), Some("src/app/a.ts".to_owned())),
                ("./b".to_owned(), Some("src/app/b.ts".to_owned())),
            ]
        );
    }

    #[test]
    fn an_export_modifier_on_an_import_equals_require_is_read() {
        let source =
            "export import a = require(\"./a\");\nexport import type b = require(\"./b\");\n";

        assert_eq!(
            read("src/app/main.ts", source, &["src/app/a.ts", "src/app/b.ts"]),
            [
                seen("./a", 1, 28, false, Some("src/app/a.ts")),
                seen("./b", 2, 33, true, Some("src/app/b.ts")),
            ]
        );
    }

    #[test]
    fn an_exported_import_whose_one_name_is_type_is_not_type_only() {
        // `type` alone before the `=` is the name of the alias, not the `type` modifier.
        let source = "export import type = require(\"./x\");\n";

        assert_eq!(
            read("src/app/main.ts", source, &["src/app/x.ts"]),
            [seen("./x", 1, 31, false, Some("src/app/x.ts"))]
        );
    }

    #[test]
    fn an_exported_alias_is_no_import_even_before_a_parenthesised_string() {
        let source = concat!(
            "export import a = b.c;\n",
            "export import d = require;\n",
            "(\"./d\");\n",
            "export import e = require(name);\n",
        );

        assert_eq!(leads(source, &["src/app/d.ts"]), []);
    }

    #[test]
    fn a_comment_before_the_string_of_a_call_does_not_hide_the_import() {
        let source = concat!(
            "const a = require(/* c */ \"./a\");\n",
            "const b = import(/* c */ \"./b\");\n",
            "const c = require(/* \"./c\" */ name);\n",
        );

        assert_eq!(
            leads(source, &["src/app/a.ts", "src/app/b.ts", "src/app/c.ts"]),
            [
                ("./a".to_owned(), Some("src/app/a.ts".to_owned())),
                ("./b".to_owned(), Some("src/app/b.ts".to_owned())),
            ]
        );
    }

    #[test]
    fn a_computed_import_and_a_computed_require_are_not_read() {
        let source = "const a = await import(name);\nconst b = require(name);\nconst c = import(`./${name}`);\nconst d = require(\"./x\" + y);\nconst e = require(first, \"./x\");\nconst f = import();\n";

        assert_eq!(leads(source, &["src/app/x.ts"]), []);
    }

    #[test]
    fn the_same_words_in_a_comment_or_a_string_are_not_read() {
        let source = concat!(
            "// import \"./a\";\n",
            "/* import b from \"./b\"; */\n",
            "const s = 'import c from \"./c\"';\n",
            "const t = \"require('./d')\";\n",
            "const u = `import(\"./e\")`;\n",
            "/** export * from \"./f\"; */\n",
        );
        let list = [
            "src/app/a.ts",
            "src/app/b.ts",
            "src/app/c.ts",
            "src/app/d.ts",
            "src/app/e.ts",
            "src/app/f.ts",
        ];

        assert_eq!(leads(source, &list), []);
    }

    #[test]
    fn a_call_to_a_method_named_require_is_not_an_import() {
        let source = "loader.require(\"./a\");\nnew require(\"./b\");\n";

        assert_eq!(leads(source, &["src/app/a.ts", "src/app/b.ts"]), []);
    }

    #[test]
    fn a_call_to_another_function_with_a_string_is_not_an_import() {
        let source = "foo(\"./a\");\nlog('./a', 1);\nnew Loader(\"./a\");\nrequired(\"./a\");\nawait loader.import(\"./a\");\n";

        assert_eq!(leads(source, &["src/app/a.ts"]), []);
    }

    #[test]
    fn a_name_that_is_the_word_type_does_not_make_an_import_type_only() {
        let source = concat!(
            "import type from \"./a\";\n",
            "import type, { b } from \"./b\";\n",
            "import { type } from \"./c\";\n",
            "import { type as d } from \"./d\";\n",
            "export { type } from \"./e\";\n",
            "import type f from \"./f\";\n",
        );
        let expected = [
            ("./a", false),
            ("./b", false),
            ("./c", false),
            ("./d", false),
            ("./e", false),
            ("./f", true),
        ]
        .map(|(specifier, type_only)| (specifier.to_owned(), type_only));

        for importer in IMPORTERS {
            let found: Vec<(String, bool)> = read(importer, source, &[])
                .into_iter()
                .map(|(specifier, _, _, type_only, _)| (specifier, type_only))
                .collect();
            assert_eq!(found, expected, "{importer}");
        }
    }

    #[test]
    fn only_the_import_type_and_export_type_lines_are_type_only() {
        let source = concat!(
            "import type { A } from \"./a\";\n",
            "import type B from \"./b\";\n",
            "import type * as C from \"./c\";\n",
            "export type { D } from \"./d\";\n",
            "export type * from \"./e\";\n",
            "import type F = require(\"./f\");\n",
            "import { type G, h } from \"./g\";\n",
            "import { type I } from \"./i\";\n",
            "export { type J, k } from \"./j\";\n",
            "import L = require(\"./l\");\n",
            "import M from \"./m\";\n",
            "export * from \"./n\";\n",
            "const o = import(\"./o\");\n",
            "const p = require(\"./p\");\n",
        );
        let expected = [
            ("./a", true),
            ("./b", true),
            ("./c", true),
            ("./d", true),
            ("./e", true),
            ("./f", true),
            ("./g", false),
            ("./i", false),
            ("./j", false),
            ("./l", false),
            ("./m", false),
            ("./n", false),
            ("./o", false),
            ("./p", false),
        ]
        .map(|(specifier, type_only)| (specifier.to_owned(), type_only));

        for importer in IMPORTERS {
            let found: Vec<(String, bool)> = read(importer, source, &[])
                .into_iter()
                .map(|(specifier, _, _, type_only, _)| (specifier, type_only))
                .collect();
            assert_eq!(found, expected, "{importer}");
        }
    }

    #[test]
    fn a_type_alias_that_starts_with_export_type_is_no_import() {
        let source = "export type Order = { id: string };\ntype Other = string;\n";

        assert_eq!(leads(source, &[]), []);
    }

    #[test]
    fn a_tsx_file_with_markup_is_read() {
        let source = "import { Button } from \"./button\";\nexport const App = () => <Button label=\"import './x'\" />;\n";

        assert_eq!(
            read(
                "src/app/main.tsx",
                source,
                &["src/app/button.tsx", "src/app/x.ts"]
            ),
            [seen("./button", 1, 25, false, Some("src/app/button.tsx"))]
        );
    }

    #[test]
    fn a_ts_file_with_an_angle_bracket_assertion_is_read() {
        let source = "import { a } from \"./a\";\nconst b = <number>a;\n";

        assert_eq!(
            read("src/app/main.mts", source, &["src/app/a.ts"]),
            [seen("./a", 1, 20, false, Some("src/app/a.ts"))]
        );
    }

    #[test]
    fn a_file_that_is_not_typescript_has_no_imports() {
        let source = "import \"./a\";\n";

        for importer in ["src/app/main.js", "src/app/main.rs", "src/app/main"] {
            assert_eq!(read(importer, source, &["src/app/a.ts"]), [], "{importer}");
        }
    }

    #[test]
    fn the_mts_and_cts_endings_are_read_as_typescript() {
        let source = "import \"./a\";\n";

        for importer in ["src/app/main.mts", "src/app/main.cts", "src/app/main.d.ts"] {
            assert_eq!(
                read(importer, source, &["src/app/a.ts"]),
                [seen("./a", 1, 9, false, Some("src/app/a.ts"))],
                "{importer}"
            );
        }
    }

    // Step 1 of the target: the text as written.

    #[test]
    fn a_text_that_ends_as_a_typescript_file_does_is_the_file_when_it_exists() {
        for name in [
            "order.ts",
            "order.tsx",
            "order.mts",
            "order.cts",
            "order.d.ts",
        ] {
            let file = format!("src/app/{name}");
            assert_eq!(
                target_of(&format!("./{name}"), &[&file]),
                Some(file.clone()),
                "{name}"
            );
        }
    }

    #[test]
    fn a_text_that_ends_as_a_javascript_file_does_is_the_file_when_it_exists() {
        for name in ["order.js", "order.jsx", "order.mjs", "order.cjs"] {
            let file = format!("src/app/{name}");
            assert_eq!(
                target_of(&format!("./{name}"), &[&file]),
                Some(file.clone()),
                "{name}"
            );
        }
    }

    #[test]
    fn a_js_text_is_the_js_file_when_it_exists_even_beside_its_typescript_twin() {
        for (js, ts) in [
            ("order.js", "order.ts"),
            ("order.jsx", "order.tsx"),
            ("order.mjs", "order.mts"),
            ("order.cjs", "order.cts"),
        ] {
            let js_file = format!("src/app/{js}");
            let ts_file = format!("src/app/{ts}");
            assert_eq!(
                target_of(&format!("./{js}"), &[&ts_file, &js_file]),
                Some(js_file.clone()),
                "{js}"
            );
        }
    }

    // Step 2: the TypeScript twin, the text with a TypeScript ending, the index of the folder.

    #[test]
    fn a_js_text_names_its_typescript_twin_when_the_js_file_is_missing() {
        for (js, ts) in [
            ("order.js", "order.ts"),
            ("order.jsx", "order.tsx"),
            ("order.mjs", "order.mts"),
            ("order.cjs", "order.cts"),
        ] {
            let ts_file = format!("src/app/{ts}");
            assert_eq!(
                target_of(&format!("./{js}"), &[&ts_file]),
                Some(ts_file.clone()),
                "{js}"
            );
        }
    }

    #[test]
    fn a_js_text_names_only_its_own_twin() {
        assert_eq!(target_of("./order.jsx", &["src/app/order.ts"]), None);
        assert_eq!(target_of("./order.mjs", &["src/app/order.cts"]), None);
    }

    #[test]
    fn a_text_with_no_ending_gets_each_typescript_ending_in_turn() {
        let endings = ["ts", "tsx", "mts", "cts", "d.ts"];
        for (index, ending) in endings.iter().enumerate() {
            let here = from_ending("src/app/order", &endings, index);
            let list: Vec<&str> = here.iter().map(String::as_str).collect();
            assert_eq!(
                target_of("./order", &list),
                Some(format!("src/app/order.{ending}")),
                "{ending}"
            );
        }
    }

    #[test]
    fn a_text_with_no_ending_is_the_index_of_the_folder_with_each_typescript_ending() {
        let endings = ["ts", "tsx", "mts", "cts", "d.ts"];
        for (index, ending) in endings.iter().enumerate() {
            let here = from_ending("src/app/order/index", &endings, index);
            let list: Vec<&str> = here.iter().map(String::as_str).collect();
            assert_eq!(
                target_of("./order", &list),
                Some(format!("src/app/order/index.{ending}")),
                "{ending}"
            );
        }
    }

    #[test]
    fn a_file_with_a_typescript_ending_comes_before_the_index_of_a_folder_of_the_same_name() {
        assert_eq!(
            target_of("./order", &["src/app/order/index.ts", "src/app/order.d.ts"]),
            Some("src/app/order.d.ts".to_owned())
        );
    }

    #[test]
    fn a_trailing_slash_names_the_folder() {
        assert_eq!(
            target_of("./order/", &["src/app/order/index.mts"]),
            Some("src/app/order/index.mts".to_owned())
        );
    }

    // Step 3: the text with a JavaScript ending added.

    #[test]
    fn a_text_with_no_ending_gets_each_javascript_ending_when_no_typescript_file_fits() {
        let endings = ["js", "jsx", "mjs", "cjs"];
        for (index, ending) in endings.iter().enumerate() {
            let here = from_ending("src/app/order", &endings, index);
            let list: Vec<&str> = here.iter().map(String::as_str).collect();
            assert_eq!(
                target_of("./order", &list),
                Some(format!("src/app/order.{ending}")),
                "{ending}"
            );
        }
    }

    #[test]
    fn a_typescript_file_comes_before_a_javascript_file_of_the_same_name() {
        assert_eq!(
            target_of("./order", &["src/app/order.js", "src/app/order/index.ts"]),
            Some("src/app/order/index.ts".to_owned())
        );
        assert_eq!(
            target_of("./order", &["src/app/order.js", "src/app/order.ts"]),
            Some("src/app/order.ts".to_owned())
        );
    }

    #[test]
    fn the_index_of_a_folder_is_not_found_with_a_javascript_ending() {
        assert_eq!(target_of("./order", &["src/app/order/index.js"]), None);
    }

    // What is never a target.

    #[test]
    fn a_stylesheet_or_a_json_file_is_never_a_target() {
        let list = [
            "src/app/style.css",
            "src/app/data.json",
            "src/app/order.css",
            "src/app/order.json",
            "src/app/page/index.css",
        ];

        assert_eq!(target_of("./style.css", &list), None);
        assert_eq!(target_of("./data.json", &list), None);
        assert_eq!(target_of("./order", &list), None);
        assert_eq!(target_of("./page", &list), None);
    }

    #[test]
    fn a_file_that_does_not_exist_is_no_target() {
        assert_eq!(target_of("./missing", &["src/app/other.ts"]), None);
        assert_eq!(target_of("./missing.ts", &["src/app/other.ts"]), None);
    }

    #[test]
    fn a_stylesheet_import_is_read_with_no_target() {
        let source = "import \"./style.css\";\nimport styles from \"./style.module.css\";\n";

        assert_eq!(
            leads(source, &["src/app/style.css", "src/app/style.module.css"]),
            [
                ("./style.css".to_owned(), None),
                ("./style.module.css".to_owned(), None),
            ]
        );
    }

    #[test]
    fn a_name_that_is_not_relative_has_no_target_even_when_a_file_has_that_path() {
        let source = concat!(
            "import \"react\";\n",
            "import \"@scope/pkg\";\n",
            "import \"src/app/order\";\n",
            "import \"/src/app/order\";\n",
            "import \"app/order\";\n",
            "import \"order\";\n",
            "import \".hidden/order\";\n",
            "import \"...\";\n",
            "import \"\";\n",
        );
        // `order` from `src/app/` would name `src/app/order.ts` if a bare name were relative.
        let list = ["src/app/order.ts", "order.ts", "app/order.ts"];

        let found = leads(source, &list);

        assert_eq!(found.len(), 9);
        assert!(
            found.iter().all(|(_, target)| target.is_none()),
            "{found:?}"
        );
    }

    // The folder of the importing file.

    #[test]
    fn a_relative_text_is_resolved_against_the_folder_of_the_importing_file() {
        let list = [
            "src/app/sub/x.ts",
            "src/app/y.ts",
            "src/z.ts",
            "w.ts",
            "src/other/q.ts",
        ];

        assert_eq!(
            target_of("./sub/x", &list),
            Some("src/app/sub/x.ts".to_owned())
        );
        assert_eq!(target_of("../z", &list), Some("src/z.ts".to_owned()));
        assert_eq!(target_of("../../w", &list), Some("w.ts".to_owned()));
        assert_eq!(
            target_of("../other/q", &list),
            Some("src/other/q.ts".to_owned())
        );
        assert_eq!(
            target_of("./sub/../y", &list),
            Some("src/app/y.ts".to_owned())
        );
        assert_eq!(target_of("././y", &list), Some("src/app/y.ts".to_owned()));
    }

    #[test]
    fn a_text_that_leaves_the_top_of_the_repository_has_no_target() {
        let list = ["w.ts", "src/app/w.ts"];

        assert_eq!(target_of("../../../w", &list), None);
        assert_eq!(target_of("../../../../w", &list), None);
    }

    #[test]
    fn a_dot_or_two_dots_name_the_index_of_the_folder() {
        let list = ["src/app/index.ts", "src/index.mts"];

        assert_eq!(target_of(".", &list), Some("src/app/index.ts".to_owned()));
        assert_eq!(target_of("./", &list), Some("src/app/index.ts".to_owned()));
        assert_eq!(target_of("..", &list), Some("src/index.mts".to_owned()));
    }

    #[test]
    fn a_name_of_a_folder_is_never_the_file_of_the_same_name_beside_it() {
        // `src/app.ts` and `src.ts` sit beside the folders, and come first in a file list.
        let list = [
            "src/app.ts",
            "src.ts",
            "src/app/index.ts",
            "src/index.mts",
            "src/app/order.ts",
            "src/app/order/index.ts",
            "src/app/order.js",
            "index.ts",
        ];

        assert_eq!(target_of(".", &list), Some("src/app/index.ts".to_owned()));
        assert_eq!(target_of("./", &list), Some("src/app/index.ts".to_owned()));
        assert_eq!(target_of("..", &list), Some("src/index.mts".to_owned()));
        assert_eq!(target_of("../", &list), Some("src/index.mts".to_owned()));
        assert_eq!(
            target_of("./order/", &list),
            Some("src/app/order/index.ts".to_owned())
        );
        assert_eq!(target_of("./order/.", &list), target_of("./order/", &list));
        assert_eq!(target_of("../app/..", &list), target_of("..", &list));
    }

    #[test]
    fn a_name_of_a_folder_with_no_index_has_no_target_although_a_file_has_the_name() {
        let list = [
            "src/app.ts",
            "src.ts",
            "src/app/order.ts",
            "src/app/order.js",
        ];

        assert_eq!(target_of(".", &list), None);
        assert_eq!(target_of("..", &list), None);
        assert_eq!(target_of("./order/", &list), None);
    }

    #[test]
    fn a_file_at_the_top_of_the_repository_resolves_beside_itself() {
        let found = read(
            "main.ts",
            "import \"./a\";\nimport \".\";\n",
            &["a.ts", "index.ts"],
        );

        assert_eq!(
            found,
            [
                seen("./a", 1, 9, false, Some("a.ts")),
                seen(".", 2, 9, false, Some("index.ts")),
            ]
        );
        assert_eq!(
            read("main.ts", "import \"..\";\n", &["index.ts"]),
            [seen("..", 1, 9, false, None)]
        );
    }

    #[test]
    fn the_top_of_the_repository_has_no_file_named_by_an_ending_alone() {
        assert_eq!(
            read("main.ts", "import \".\";\n", &[".ts", ".js", "/index.ts"]),
            [seen(".", 1, 9, false, None)]
        );
    }

    #[test]
    fn a_long_chain_of_calls_is_read_without_overflowing_the_stack() {
        let mut source = String::from("const a = x");
        for _ in 0..5000 {
            source.extend([".then((v) => v)"]);
        }
        source.extend([";\nimport \"./a\";\n"]);

        let found = std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(move || read("src/app/main.ts", &source, &["src/app/a.ts"]))
            .map(std::thread::JoinHandle::join)
            .expect("the thread starts")
            .expect("the thread does not panic");

        assert_eq!(found, [seen("./a", 2, 9, false, Some("src/app/a.ts"))]);
    }
}
