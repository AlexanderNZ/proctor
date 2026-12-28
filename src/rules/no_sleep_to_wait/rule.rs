//! The name, words and patterns of F7 `no-sleep-to-wait`.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-sleep-to-wait",
    code: "F7",
    summary: "a call pauses for a fixed time instead of waiting for the thing it needs",
    message: "this call pauses for a fixed time",
    fix: "wait for the thing itself, such as a channel, a signal or a condition",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this call pauses for a fixed time",
        fix: "wait for the thing itself, such as a channel, a signal or a condition; if the pause is deliberate, such as a backoff between retries or a rate limit, say so in your report",
    },
    membership: Some(Membership {
        pack: CORE,
        edition: 1,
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
