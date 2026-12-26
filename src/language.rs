//! The languages that pattern rules check, and the grammar that parses each one
//! (docs/design/pattern-rules.md, "Languages").

use ast_grep_core::{Doc, Node};
use ast_grep_language::{LanguageExt, SupportLang};

/// A language that proctor parses. TSX has its own
/// grammar, so it is a language of its own: the grammar of TypeScript cannot
/// read JSX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Java,
    TypeScript,
    Tsx,
    CSharp,
}

/// The file extensions of JavaScript, which proctor does not parse. An import can lead to
/// a file of this kind (docs/design/layers.md, "What 'depends on' means").
pub(crate) const JAVASCRIPT_EXTENSIONS: &[&str] = &["js", "jsx", "mjs", "cjs"];

/// A line comment in a source file: `//` to the end of its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineComment {
    /// The line where the comment starts, counted from 1.
    pub line: usize,
    /// The column where the comment starts, counted from 1 in characters.
    pub column: usize,
    /// True when only white space comes before the comment on its line.
    pub on_its_own_line: bool,
    /// The text of the comment, from `//` to the end of the line.
    pub text: String,
    /// The name of the innermost function that holds the comment, or `None`
    /// when no function holds it.
    pub function: Option<String>,
}

impl Language {
    /// Every language, in the order that the docs list them.
    pub const ALL: &'static [Self] = &[
        Self::Rust,
        Self::Java,
        Self::TypeScript,
        Self::Tsx,
        Self::CSharp,
    ];

    /// The text between the parts of a package name as this language writes it, which L3 reads
    /// to tell what a `banned-packages` entry bans (docs/design/layers.md, "L3
    /// `no-banned-package-import`"): `.` in Java and C#, `/` in TypeScript and `::` in Rust.
    #[must_use]
    pub const fn package_separator(self) -> &'static str {
        match self {
            Self::Java | Self::CSharp => ".",
            Self::TypeScript | Self::Tsx => "/",
            Self::Rust => "::",
        }
    }

    /// The language of a source file, from its extension, or `None` for a file
    /// that proctor does not check.
    #[must_use]
    pub fn of_path(path: &str) -> Option<Self> {
        let (_, extension) = path.rsplit_once('.')?;
        Self::ALL
            .iter()
            .copied()
            .find(|language| language.extensions().contains(&extension))
    }

    /// True for a file that can be the source or the target of a finding: a file in a
    /// language that proctor parses, or in JavaScript, which proctor does not parse.
    #[must_use]
    pub fn is_source_path(path: &str) -> bool {
        Self::of_path(path).is_some()
            || path
                .rsplit_once('.')
                .is_some_and(|(_, extension)| JAVASCRIPT_EXTENSIONS.contains(&extension))
    }

    /// The lower-case name, used as the folder of a rule's examples
    /// (`examples/<name>/bad.<extension>`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Java => "java",
            Self::TypeScript => "typescript",
            Self::Tsx => "tsx",
            Self::CSharp => "csharp",
        }
    }

    /// The name of the language as a person writes it, used in the notes about a language on
    /// trial (docs/design/java-imports.md, "The trial").
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Java => "Java",
            Self::TypeScript => "TypeScript",
            Self::Tsx => "TSX",
            Self::CSharp => "C#",
        }
    }

    /// The file extensions of the language's source files, without the dot.
    /// The first one is the extension of the language's rule examples.
    #[must_use]
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Rust => &["rs"],
            Self::Java => &["java"],
            Self::TypeScript => &["ts", "mts", "cts"],
            Self::Tsx => &["tsx"],
            Self::CSharp => &["cs"],
        }
    }

    /// True when a syntax node of the kind `kind` is a function that has a
    /// `name` field. A fingerprint uses the name of the function around a finding.
    #[must_use]
    pub fn is_function(self, kind: &str) -> bool {
        match self {
            Self::Rust => kind == "function_item",
            Self::Java => matches!(kind, "method_declaration" | "constructor_declaration"),
            Self::TypeScript | Self::Tsx => matches!(
                kind,
                "function_declaration" | "generator_function_declaration" | "method_definition"
            ),
            Self::CSharp => matches!(
                kind,
                "method_declaration" | "constructor_declaration" | "local_function_statement"
            ),
        }
    }

    /// True when a syntax node of the kind `kind` and the text `text` is a
    /// comment that starts with `//` and ends with its line.
    fn is_line_comment(self, kind: &str, text: &str) -> bool {
        match self {
            Self::Rust | Self::Java => kind == "line_comment",
            // The TypeScript and C# grammars have one kind for line and block comments.
            Self::TypeScript | Self::Tsx | Self::CSharp => {
                kind == "comment" && text.starts_with("//")
            }
        }
    }

    /// The name of the innermost function that holds `node`, or `None` when no
    /// function holds it.
    pub(crate) fn enclosing_function<D: Doc>(self, node: &Node<'_, D>) -> Option<String> {
        node.ancestors()
            .find(|ancestor| self.is_function(&ancestor.kind()))
            .and_then(|function| function.field("name"))
            .map(|name| name.text().into_owned())
    }

    /// The call that `node` is the method word of, as the word `catch` of
    /// `job.catch(..)`:
    ///
    /// - TypeScript and TSX: a node that sits directly in a member expression
    ///   that is the callee of a call;
    /// - Java: the `name` of a `method_invocation`;
    /// - C#: the `name` of a `member_access_expression` that is the `function`
    ///   of an `invocation_expression`;
    /// - Rust: the `field` of a `field_expression` that is the `function` of a
    ///   `call_expression`.
    ///
    /// `None` for any other node, such as the receiver of a call or a member
    /// that is read and not called (docs/design/data-access.md, "One read, one
    /// finding").
    pub(crate) fn call_of_method_word<'r, D: Doc>(self, node: &Node<'r, D>) -> Option<Node<'r, D>> {
        match self {
            Self::TypeScript | Self::Tsx => node
                .parent()
                .filter(|member| member.kind() == "member_expression")
                .and_then(|member| member.parent())
                .filter(|call| call.kind() == "call_expression"),
            Self::Java => parent_through(node, "method_invocation", "name"),
            Self::CSharp => parent_through(node, "member_access_expression", "name")
                .and_then(|member| parent_through(&member, "invocation_expression", "function")),
            Self::Rust => parent_through(node, "field_expression", "field")
                .and_then(|field| parent_through(&field, "call_expression", "function")),
        }
    }

    /// Every line comment in `source`, in source order. A `//` inside a string
    /// is not a comment.
    #[must_use]
    pub fn line_comments(self, source: &str) -> Vec<LineComment> {
        let root = self.grammar().ast_grep(source);
        root.root()
            .dfs()
            .filter(|node| self.is_line_comment(&node.kind(), &node.text()))
            .map(|node| {
                let start = node.range().start;
                // The text before the comment on its line. It starts at the newline
                // before the line (or at 0), and `trim` drops that newline.
                let line_start = source[..start].rfind('\n').unwrap_or(0);
                let position = node.start_pos();
                LineComment {
                    line: position.line() + 1,
                    column: position.column(&node) + 1,
                    on_its_own_line: source[line_start..start].trim().is_empty(),
                    text: node.text().trim_end().to_owned(),
                    function: self.enclosing_function(&node),
                }
            })
            .collect()
    }

    /// The ast-grep grammar that parses the language.
    pub(crate) fn grammar(self) -> SupportLang {
        match self {
            Self::Rust => SupportLang::Rust,
            Self::Java => SupportLang::Java,
            Self::TypeScript => SupportLang::TypeScript,
            Self::Tsx => SupportLang::Tsx,
            Self::CSharp => SupportLang::CSharp,
        }
    }
}

/// The parent of `node` when the parent is of `kind` and holds `node` as its child `field`.
fn parent_through<'r, D: Doc>(node: &Node<'r, D>, kind: &str, field: &str) -> Option<Node<'r, D>> {
    node.parent().filter(|parent| {
        parent.kind() == kind
            && parent
                .field(field)
                .is_some_and(|child| child.node_id() == node.node_id())
    })
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: no output of the built binary tells a block comment from a
    //! line comment, because an `allow` comment is parsed from its text as well.

    use super::*;

    #[test]
    fn typescript_line_comments_are_the_double_slash_comments_and_not_the_block_comments() {
        let source = "/* block */\nconst a = 1; // after code\n// own line\n/** doc */\nconst s = \"// not a comment\";\n";

        for language in [Language::TypeScript, Language::Tsx] {
            let found: Vec<(usize, String)> = language
                .line_comments(source)
                .into_iter()
                .map(|comment| (comment.line, comment.text))
                .collect();
            assert_eq!(
                found,
                [
                    (2, "// after code".to_owned()),
                    (3, "// own line".to_owned())
                ],
                "{language:?}"
            );
        }
    }
}
