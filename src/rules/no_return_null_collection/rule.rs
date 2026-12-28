//! The name, words and patterns of C16 `no-return-null-collection`
//! (docs/design/values-and-secrets.md, "V1 `no-return-null-collection`": V1 was its working name).
//! Java, TypeScript, TSX and C#. Rust has no `null`: a function that may return no list says so in
//! its type, and its callers must handle `None` to compile.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-return-null-collection",
    code: "C16",
    summary: "a method that returns a collection returns `null`, so every caller needs a null check, and one of them will forget",
    message: "this returns null where its callers expect a collection",
    fix: "return an empty one, or throw",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this returns null from a method whose callers expect a collection, an array or an `Optional`",
        fix: "return an empty one, or throw; if callers must be able to tell 'none' from 'empty', say so in your report",
    },
    // The next free edition of `core`: edition 17.
    membership: Some(Membership {
        pack: CORE,
        edition: 17,
        recommended: Level::Required,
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
