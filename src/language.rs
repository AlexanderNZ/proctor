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
    /// Every language, in the order that the docs list them.
    pub const ALL: &'static [Self] = &[Self::Rust];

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
        }
    }

    /// The file extension of the language's source files, without the dot.
    #[must_use]
    pub fn extension(self) -> &'static str {
        match self {
            Self::Rust => "rs",
        }
    }

    /// True when a syntax node of the kind `kind` is a function that has a
    /// `name` field. A fingerprint uses the name of the function around a finding.
    #[must_use]
    pub fn is_function(self, kind: &str) -> bool {
        match self {
            Self::Rust => kind == "function_item",
        }
    }

    /// The ast-grep grammar that parses the language.
    pub(crate) fn grammar(self) -> SupportLang {
        match self {
            Self::Rust => SupportLang::Rust,
        }
    }
}
