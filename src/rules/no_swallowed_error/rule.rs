//! The name, words and patterns of R1 `no-swallowed-error`.

use crate::language::Language;
use crate::pattern::LanguagePattern;
use crate::rules::{AgentWords, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-swallowed-error",
    code: "R1",
    summary: "an error is caught and then dropped, so nobody learns that it happened",
    message: "the error is dropped, not handled",
    fix: "handle the error, pass it to the caller, or say in code why it's safe to ignore",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "the error is dropped, not handled",
        fix: "handle the error, or pass it to the caller so the caller sees it",
    },
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
        },
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
        },
        // TypeScript and TSX share one YAML: their grammars give the same node
        // kinds for what the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
        },
    ]),
};
