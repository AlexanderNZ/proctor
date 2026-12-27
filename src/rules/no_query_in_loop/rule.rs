//! The name, words and patterns of D1 `no-query-in-loop` (docs/design/data-access.md, "D1
//! `no-query-in-loop`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode, SharedUtils};
use crate::rules::{AgentWords, DATABASE, Membership, RuleKind, RuleSpec};

/// A file of import gates in `imports/`, with its path in the repository beside its text, so an
/// error in the file names it.
macro_rules! imports {
    ($file:literal) => {
        SharedUtils {
            path: concat!("src/rules/no_query_in_loop/imports/", $file),
            yaml: include_str!(concat!("imports/", $file)),
        }
    };
}

// The import gates of the database libraries, one file for each language: one `utils` entry for
// each library on the list. The rules of the `database` pack that read a library's calls share
// them (docs/design/data-access.md, "One list in one place"). The files are in this folder because
// each folder directly in `src/rules/` belongs to one rule.

/// The import gates in Java.
pub const JAVA_IMPORTS: SharedUtils = imports!("java.yml");
/// The import gates in C#.
pub const CSHARP_IMPORTS: SharedUtils = imports!("csharp.yml");
/// The import gates in TypeScript and TSX: their grammars give the same node kinds for an import.
pub const TYPESCRIPT_IMPORTS: SharedUtils = imports!("typescript.yml");
/// The import gates in Rust.
pub const RUST_IMPORTS: SharedUtils = imports!("rust.yml");

pub const RULE: RuleSpec = RuleSpec {
    id: "no-query-in-loop",
    code: "D1",
    summary: "a database read inside a loop costs one round trip for each pass, where one query could load every row",
    message: "this database read runs once for each pass of the loop",
    fix: "load the rows for every pass with one query before the loop",
    // The explanation ends with the section on the import gates, which every rule of the pack that
    // reads a library's calls shares.
    explain: concat!(
        include_str!("explain.md"),
        "\n",
        include_str!("imports/imports.md")
    ),
    agent: AgentWords {
        message: "this database read runs once for each pass of the loop, so N items cost N round trips",
        fix: "load the rows for every pass with one query before the loop, such as `WHERE id IN (..)`, and look each one up in memory; if this is a page loop, a retry or a loop over a short fixed list, say so in your report",
    },
    membership: Some(Membership {
        pack: DATABASE,
        edition: 1,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    // A finding starts at the name of the read method, and its fingerprint holds the whole call,
    // so two reads of one method in one function have two fingerprints ("One read, one
    // finding"). Rust has mark 2 only: it has no repository read (mark 3).
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: Some(JAVA_IMPORTS),
        },
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: Some(TYPESCRIPT_IMPORTS),
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: Some(TYPESCRIPT_IMPORTS),
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: Some(CSHARP_IMPORTS),
        },
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: Some(RUST_IMPORTS),
        },
    ]),
};
