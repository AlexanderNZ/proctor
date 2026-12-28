//! The name, words and patterns of D2 `no-sql-string-concatenation` (docs/design/data-access.md,
//! "D2 `no-sql-string-concatenation`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::no_query_in_loop::rule::{
    CSHARP_IMPORTS, JAVA_IMPORTS, RUST_IMPORTS, TYPESCRIPT_IMPORTS,
};
use crate::rules::{AgentWords, DATABASE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-sql-string-concatenation",
    code: "D2",
    summary: "a query text built from values is compiled again on every call, and a value in it can change what the query does",
    message: "this query text is built from a value, not given the value as a parameter",
    fix: "keep the query text constant, and pass each value as a parameter",
    // The explanation ends with the section on the import gates, which every rule of the pack that
    // reads a library's calls shares. The section is one file, in the folder of D1, where the
    // gates are.
    explain: concat!(
        include_str!("explain.md"),
        "\n",
        include_str!("../no_query_in_loop/imports/imports.md")
    ),
    agent: AgentWords {
        message: "this query text has a value written into it, so the value can change the query and the database can't reuse it",
        fix: "write a placeholder in the text and pass the value as a parameter; if the part is a table or column name from a fixed set, say so in your report",
    },
    membership: Some(Membership {
        pack: DATABASE,
        edition: 2,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    // A finding starts at the start of the built text, and its fingerprint holds that text, so the
    // matched node is the whole text ("A finding starts at the start of the built text, and its
    // fingerprint holds that text").
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(JAVA_IMPORTS),
        },
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(TYPESCRIPT_IMPORTS),
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(TYPESCRIPT_IMPORTS),
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(CSHARP_IMPORTS),
        },
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(RUST_IMPORTS),
        },
    ]),
};
