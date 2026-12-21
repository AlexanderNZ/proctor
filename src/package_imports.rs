//! The Java and C# package-name reader of L3 (docs/design/layers.md, "L3
//! `no-banned-package-import`", the Java and C# rows). It reads the name that each `import`
//! of a Java file and each `using` of a C# file is written with, from the syntax tree of the
//! file. It never follows a name to a file: a Java import names a package, and a C# `using`
//! names a namespace.

use ast_grep_core::Node;
use ast_grep_core::tree_sitter::StrDoc;
use ast_grep_language::{LanguageExt, SupportLang};

use crate::language::Language;

/// One name that [`package_imports`] read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageImport {
    /// The name, with a `.` between its parts and no white space or comment:
    /// `jakarta.persistence` for `import jakarta.persistence.*;`, and `N.Type` for
    /// `using Alias = N.Type;`. A `.*` is not part of the name. The `global::` of a C# name
    /// is not part of it. The type arguments of a C# generic name are not part of it.
    pub name: String,
    /// The line where the name starts, counted from 1.
    pub line: usize,
    /// The column where the name starts, counted from 1 in characters.
    pub column: usize,
    /// True for a Java `import N.*;` and `import static N.Type.*;`: the name is a package or a
    /// type, and the import takes every name in it. It is false for a C# `using`.
    pub wildcard: bool,
}

type SyntaxNode<'r> = Node<'r, StrDoc<SupportLang>>;

/// Reads the name of every `import` of the Java file `path`, or of every `using` of the C#
/// file `path`, whose text is `source`, in source order. `path` tells the language from its
/// ending, and a file of any other language has no imports.
///
/// Java: `import N;`, `import N.*;`, `import static N.Type.member;` and `import static N.Type.*;`.
/// C#: `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each of them with
/// `global`. A `using` statement of code (`using (var x = …)`) is no import. The same words
/// in a comment or in a string are not read. A name written in full with no import
/// (`@jakarta.persistence.Entity`) is not read, by design. A C# alias for a type that has no
/// name (`using Pair = (int, int);`) has no name to read.
///
/// The tree is walked once, so the cost grows with the size of `source`.
#[must_use]
pub fn package_imports(path: &str, source: &str) -> Vec<PackageImport> {
    let Some(language @ (Language::Java | Language::CSharp)) = Language::of_path(path) else {
        return Vec::new();
    };
    let tree = language.grammar().ast_grep(source);
    let directive = match language {
        Language::Java => "import_declaration",
        _ => "using_directive",
    };
    tree.root()
        .dfs()
        .filter(|node| node.kind() == directive)
        .filter_map(|node| read_name(&node))
        .collect()
}

/// The name of the import or `using` that `directive` is, with the position of its start.
fn read_name(directive: &SyntaxNode<'_>) -> Option<PackageImport> {
    // The name is the last child that is a name: before it come `static` and the alias of
    // `using Alias = N;` (both can be absent), and after it a `.*` (Java) or a comment.
    let mut parts = Vec::new();
    directive
        .children()
        .filter(|child| child.is_named() && child.kind() != "comment")
        .filter(|child| child.kind() != "asterisk")
        .last()
        .map(|name| name_parts(&name, &mut parts))?;
    let first = parts.first()?;
    let position = first.start_pos();
    let wildcard = directive.children().any(|child| child.kind() == "asterisk");
    Some(PackageImport {
        name: parts
            .iter()
            .map(|part| part.text().into_owned())
            .collect::<Vec<_>>()
            .join("."),
        line: position.line() + 1,
        column: position.column(first) + 1,
        wildcard,
    })
}

/// Adds the identifiers of the name `node` to `parts`, left to right. A node that is not a name
/// (a tuple type, a pointer type, a nullable type) adds nothing. A C# `global::` and the type
/// arguments of a generic name add nothing either.
pub(crate) fn name_parts<'r>(node: &SyntaxNode<'r>, parts: &mut Vec<SyntaxNode<'r>>) {
    match &*node.kind() {
        "identifier" => parts.push(node.clone()),
        // A Java name is a `scoped_identifier`, and a C# name is a `qualified_name`.
        "scoped_identifier" | "qualified_name" => {
            for child in node.children() {
                name_parts(&child, parts);
            }
        }
        // `global::N`: the part before the `::` is the alias, and it is not read.
        "alias_qualified_name" => {
            if let Some(name) = node.field("name") {
                name_parts(&name, parts);
            }
        }
        // `List<int>`: the name is the identifier before the arguments.
        "generic_name" => {
            if let Some(name) = node.children().find(|child| child.kind() == "identifier") {
                parts.push(name);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the finding of L3 shows the name that it reads, and these
    //! tests hold the forms that no example repository lists one by one.

    use super::*;

    /// What a test checks of each name: text, line and column.
    type Seen = (String, usize, usize);

    fn read(path: &str, source: &str) -> Vec<Seen> {
        package_imports(path, source)
            .into_iter()
            .map(|import| (import.name, import.line, import.column))
            .collect()
    }

    fn seen(name: &str, line: usize, column: usize) -> Seen {
        (name.to_owned(), line, column)
    }

    fn names(path: &str, source: &str) -> Vec<String> {
        read(path, source)
            .into_iter()
            .map(|(name, ..)| name)
            .collect()
    }

    #[test]
    fn each_java_import_form_is_read_with_the_position_of_its_name() {
        let source = concat!(
            "package app.orders;\n",
            "import java.util.List;\n",
            "import static org.junit.Assert.assertEquals;\n",
            "import jakarta.persistence.*;\n",
            "import static org.junit.Assert.*;\n",
        );
        assert_eq!(
            read("src/Order.java", source),
            vec![
                seen("java.util.List", 2, 8),
                seen("org.junit.Assert.assertEquals", 3, 15),
                seen("jakarta.persistence", 4, 8),
                seen("org.junit.Assert", 5, 15),
            ]
        );
    }

    #[test]
    fn only_a_java_import_that_ends_in_a_star_is_a_wildcard() {
        let source = concat!(
            "import java.util.List;\n",
            "import static org.junit.Assert.assertEquals;\n",
            "import jakarta.persistence.*;\n",
            "import static org.junit.Assert.*;\n",
        );
        let wildcards: Vec<bool> = package_imports("src/Order.java", source)
            .into_iter()
            .map(|import| import.wildcard)
            .collect();
        assert_eq!(wildcards, [false, false, true, true]);
    }

    #[test]
    fn each_csharp_using_form_is_read_with_the_position_of_its_name() {
        let source = concat!(
            "using System.Text;\n",
            "using static System.Math;\n",
            "using Json = System.Text.Json.JsonSerializer;\n",
            "global using Microsoft.EntityFrameworkCore;\n",
            "global using static System.Console;\n",
            "global using Db = Microsoft.EntityFrameworkCore.DbContext;\n",
        );
        assert_eq!(
            read("src/Order.cs", source),
            vec![
                seen("System.Text", 1, 7),
                seen("System.Math", 2, 14),
                seen("System.Text.Json.JsonSerializer", 3, 14),
                seen("Microsoft.EntityFrameworkCore", 4, 14),
                seen("System.Console", 5, 21),
                seen("Microsoft.EntityFrameworkCore.DbContext", 6, 19),
            ]
        );
    }

    #[test]
    fn a_name_of_one_part_is_read() {
        assert_eq!(names("A.java", "import util.*;\n"), ["util"]);
        assert_eq!(names("A.cs", "using System;\n"), ["System"]);
    }

    #[test]
    fn a_name_that_is_spread_over_white_space_and_comments_is_one_name_at_its_start() {
        assert_eq!(
            read("A.java", "import  a . /* c */ b\n    .C ;\n"),
            vec![seen("a.b.C", 1, 9)]
        );
        assert_eq!(
            read("A.cs", "using /* c */ N . T /* d */ ;\n"),
            vec![seen("N.T", 1, 15)]
        );
    }

    #[test]
    fn the_column_counts_characters_and_an_import_may_start_after_other_code() {
        assert_eq!(
            read("A.java", "import é.Ü; import x.Y;\n"),
            vec![seen("é.Ü", 1, 8), seen("x.Y", 1, 20)]
        );
        assert_eq!(
            read("A.cs", "using É.T; using X.Y;\n"),
            vec![seen("É.T", 1, 7), seen("X.Y", 1, 18)]
        );
        assert_eq!(read("A.cs", "\tusing N.T;\n"), vec![seen("N.T", 1, 8)]);
    }

    #[test]
    fn the_words_in_a_comment_or_a_string_are_not_read() {
        let java = concat!(
            "// import banned.One;\n",
            "/* import banned.Two; */\n",
            "/** import banned.Three; */\n",
            "class A { String s = \"import banned.Four;\"; String t = \"\"\"\n",
            "import banned.Five;\n",
            "\"\"\"; }\n",
        );
        assert_eq!(names("A.java", java), Vec::<String>::new());
        let csharp = concat!(
            "// using banned.One;\n",
            "/* using banned.Two; */\n",
            "class A { string s = \"using banned.Three;\"; string t = @\"\n",
            "using banned.Four;\"; string u = $\"using {s};\"; }\n",
        );
        assert_eq!(names("A.cs", csharp), Vec::<String>::new());
    }

    #[test]
    fn a_name_written_in_full_with_no_import_is_not_read() {
        let java = "@jakarta.persistence.Entity\nclass A extends org.example.Base {\n  java.util.List<String> xs;\n}\n";
        assert_eq!(names("A.java", java), Vec::<String>::new());
        let csharp = "class A : Microsoft.EntityFrameworkCore.DbContext {\n  System.Collections.Generic.List<int> xs;\n}\n";
        assert_eq!(names("A.cs", csharp), Vec::<String>::new());
    }

    #[test]
    fn a_csharp_using_statement_and_declaration_are_no_import() {
        let source = concat!(
            "class A {\n",
            "  void F() {\n",
            "    using (var a = Open()) { }\n",
            "    using var b = Open();\n",
            "    using System.IO.Stream c = Open();\n",
            "  }\n",
            "}\n",
        );
        assert_eq!(names("A.cs", source), Vec::<String>::new());
    }

    #[test]
    fn a_csharp_using_inside_a_namespace_is_read() {
        let block = "namespace App {\n    using System.Text;\n}\n";
        assert_eq!(read("A.cs", block), vec![seen("System.Text", 2, 11)]);
        let file_scoped = "namespace App;\nusing System.Text;\n";
        assert_eq!(read("A.cs", file_scoped), vec![seen("System.Text", 2, 7)]);
    }

    #[test]
    fn the_global_alias_is_not_part_of_a_csharp_name_and_the_name_starts_after_it() {
        assert_eq!(
            read("A.cs", "using global::System.Text;\n"),
            vec![seen("System.Text", 1, 15)]
        );
        assert_eq!(
            read("A.cs", "using global::System;\n"),
            vec![seen("System", 1, 15)]
        );
        assert_eq!(
            read("A.cs", "using T = global::N.Type;\n"),
            vec![seen("N.Type", 1, 19)]
        );
        assert_eq!(
            read("A.cs", "using static global::N.Type;\n"),
            vec![seen("N.Type", 1, 22)]
        );
    }

    #[test]
    fn the_type_arguments_of_a_csharp_alias_are_not_part_of_its_name() {
        assert_eq!(
            read(
                "A.cs",
                "using Ids = System.Collections.Generic.List<Other.Id>;\n"
            ),
            vec![seen("System.Collections.Generic.List", 1, 13)]
        );
        assert_eq!(names("A.cs", "using Ids = List<int>;\n"), ["List"]);
    }

    #[test]
    fn a_csharp_alias_for_a_type_with_no_name_has_no_name_to_read() {
        let source = concat!(
            "using Count = int;\n",
            "using Pair = (int, string);\n",
            "using Maybe = N.T?;\n",
            "using Pointer = int*;\n",
            "using Real = N.T;\n",
        );
        assert_eq!(names("A.cs", source), ["N.T"]);
    }

    #[test]
    fn a_file_of_another_language_has_no_names() {
        let source = "import java.util.List;\nusing System;\n";
        for path in ["A.ts", "A.rs", "A.tsx", "A.py", "A", "README.md"] {
            assert_eq!(names(path, source), Vec::<String>::new(), "{path}");
        }
    }

    #[test]
    fn the_language_comes_from_the_ending_and_not_from_the_text() {
        assert_eq!(names("A.java", "using System;\n"), Vec::<String>::new());
        assert_eq!(
            names("A.cs", "import java.util.List;\n"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_file_with_no_import_has_no_names() {
        assert_eq!(names("A.java", ""), Vec::<String>::new());
        assert_eq!(names("A.cs", "class A { }\n"), Vec::<String>::new());
    }

    #[test]
    fn the_imports_that_follow_a_syntax_error_are_still_read() {
        assert_eq!(
            names("A.java", "import a.B;\nclass { {{\nimport c.D;\n"),
            ["a.B", "c.D"]
        );
    }
}
