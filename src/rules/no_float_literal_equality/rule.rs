//! The name, words and patterns of C17 `no-float-literal-equality`
//! (docs/design/values-and-secrets.md, "V2 `no-float-literal-equality`": V2 was its working name).
//! Rust, Java, TypeScript, TSX and C#: `==` or `!=` with a floating-point literal, other than
//! zero, on one side.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-float-literal-equality",
    code: "C17",
    summary: "a floating-point value is compared to a literal with `==` or `!=`, and floating-point values that should be equal often aren't",
    message: "this compares a floating-point value to a literal exactly",
    fix: "compare the difference with a small tolerance",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this compares a floating-point value to a literal exactly, and a computed value is rarely exact",
        fix: "check that the absolute difference is less than a small tolerance; if this value is only ever set, never computed, say so in your report",
    },
    // The next free edition of `core`: edition 18.
    membership: Some(Membership {
        pack: CORE,
        edition: 18,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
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
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
