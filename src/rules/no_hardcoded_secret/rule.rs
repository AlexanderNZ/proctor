//! The name, words and patterns of C15 `no-hardcoded-secret`
//! (docs/design/values-and-secrets.md, "S1 `no-hardcoded-secret`": S1 was its working name).
//! The rule has three forms, all in each language's pattern file: the named form (a name that says
//! secret is given a string literal), the private key form (a string literal that holds a whole
//! PEM private key, under any name) and the header form (a string literal that is a `Bearer` or
//! `Basic` value with its credential, under any name).

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-hardcoded-secret",
    code: "C15",
    summary: "a secret is written in the code, so everyone who can read the code can read the secret",
    message: "this puts a secret in the code, where everyone who can read the code can read it",
    fix: "read the secret at runtime, from the environment or a secret store",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this puts a secret into the code, where everyone who can read the code can read it",
        fix: "read the secret at runtime, from the environment or the project's secret store, with no value written in the code as a fallback; if this value isn't a secret, such as a placeholder or a key that is public by design, say so in your report",
    },
    // The next free edition of `core`: edition 16.
    membership: Some(Membership {
        pack: CORE,
        edition: 16,
        recommended: Level::Required,
        later_languages: &[],
    }),
    // Test code is where fake secrets live (docs/design/values-and-secrets.md, "Test code").
    skips_test_code: true,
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
        // TypeScript and TSX have a YAML each: only the grammar of TSX has JSX attributes.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("tsx.yml"),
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
