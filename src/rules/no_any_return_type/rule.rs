//! The name, words and pattern of C12 `no-any-return-type`
//! (docs/design/language-rules.md, "TS2 `no-any-return-type`": TS2 was its working name).
//! TypeScript and TSX only. Java and Rust have no `any`, and no source backs a rule for the
//! `dynamic` type of C# yet.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-any-return-type",
    code: "C12",
    summary: "a function that returns `any` turns off type checking in every caller",
    message: "this function returns `any`, so its callers lose type checking",
    fix: "declare the type it returns, or `unknown`",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this function is declared to return `any`",
        fix: "declare the precise type it returns, or `unknown` and let the caller narrow it",
    },
    // The next free edition of `core`: edition 13.
    membership: Some(Membership {
        pack: CORE,
        edition: 13,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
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
    ]),
};
