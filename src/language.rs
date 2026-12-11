//! The languages that pattern rules check, and the grammar that parses each one
//! (docs/design/pattern-rules.md, "Languages").

use ast_grep_core::{Doc, Node};
use ast_grep_language::{LanguageExt, SupportLang};

/// A language that proctor parses. TypeScript and C# arrive with their tickets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Java,
}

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
    pub const ALL: &'static [Self] = &[Self::Rust, Self::Java];

    /// The language of a source file, from its extension, or `None` for a file
    /// that proctor does not check.
    #[must_use]
    pub fn of_path(path: &str) -> Option<Self> {
        let (_, extension) = path.rsplit_once('.')?;
        Self::ALL
            .iter()
            .copied()
            .find(|language| language.extension() == extension)
    }

    /// The lower-case name, used as the folder of a rule's examples
    /// (`examples/<name>/bad.<extension>`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::Java => "java",
        }
    }

    /// The file extension of the language's source files, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Rust => "rs",
            Self::Java => "java",
        }
    }

    /// True when a syntax node of the kind `kind` is a function that has a
    /// `name` field. A fingerprint uses the name of the function around a finding.
    #[must_use]
    pub fn is_function(self, kind: &str) -> bool {
        match self {
            Self::Rust => kind == "function_item",
            Self::Java => matches!(kind, "method_declaration" | "constructor_declaration"),
        }
    }

    /// True when a syntax node of the kind `kind` is a comment that starts with
    /// `//` and ends with its line.
    fn is_line_comment(self, kind: &str) -> bool {
        match self {
            Self::Rust | Self::Java => kind == "line_comment",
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

    /// Every line comment in `source`, in source order. A `//` inside a string
    /// is not a comment.
    #[must_use]
    pub fn line_comments(self, source: &str) -> Vec<LineComment> {
        let root = self.grammar().ast_grep(source);
        root.root()
            .dfs()
            .filter(|node| self.is_line_comment(&node.kind()))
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
        }
    }
}
