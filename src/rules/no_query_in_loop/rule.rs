//! The name, words and patterns of D1 `no-query-in-loop` (docs/design/data-access.md, "D1
//! `no-query-in-loop`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, DATABASE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-query-in-loop",
    code: "D1",
    summary: "a database read inside a loop costs one round trip for each pass, where one query could load every row",
    message: "this database read runs once for each pass of the loop",
    fix: "load the rows for every pass with one query before the loop",
    explain: include_str!("explain.md"),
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
    // A finding starts at the name of the read method, and its fingerprint holds the whole call,
    // so two reads of one method in one function have two fingerprints ("One read, one
    // finding"). Rust has no repository read (mark 3), so it has no pattern in this edition.
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        },
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        },
    ]),
};
