//! The name, words and patterns of C1 `no-catch-all`
//! (docs/design/catch-all.md). Rust has no pattern: a bug is a panic there, not
//! an `Err`, so the problem that the rule checks for does not exist.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-catch-all",
    code: "C1",
    summary: "a `catch` takes every error, so a bug gets the same handling as the failure the code expected",
    message: "this catches every error, also the ones nobody expected",
    fix: "catch the errors you expect, and rethrow the rest",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `catch` takes every error, so a bug is handled like an expected failure",
        fix: "catch only the errors you expect, and rethrow the others; if this place must catch every error, say so in your report",
    },
    // The first rule to join `core` after it was made: edition 2. It recommends
    // `report-only`, so in a repository that reviewed edition 1 the trial and the
    // level look the same.
    membership: Some(Membership {
        pack: CORE,
        edition: 2,
        recommended: Level::ReportOnly,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        // TypeScript and TSX share one YAML: their grammars give the same node
        // kinds for what the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
