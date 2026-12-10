//! The languages that pattern rules check, and the grammar that parses each one
//! (docs/design/pattern-rules.md, "Languages").

use ast_grep_language::SupportLang;

/// A language that proctor parses. Java, TypeScript and C# arrive with their
/// tickets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
}

impl Language {
    /// The lower-case name, used as the folder of a rule's examples
    /// (`examples/<name>/bad.<extension>`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "rust",
        }
    }

    /// The file extension of the language's source files, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Rust => "rs",
        }
    }

    /// The ast-grep grammar that parses the language.
    pub(crate) fn grammar(self) -> SupportLang {
        match self {
            Self::Rust => SupportLang::Rust,
        }
    }
}
