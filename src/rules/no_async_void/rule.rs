//! The name, words and pattern of C7 `no-async-void`
//! (docs/design/language-rules.md, "CS1 `no-async-void`": CS1 was its working name).
//! C# only: Java and Rust have no `async void`, and a TypeScript `async` function always
//! returns a `Promise`.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-async-void",
    code: "C7",
    summary: "an `async void` method can't be awaited, so its errors reach no caller",
    message: "this `async void` method hides its errors from every caller",
    fix: "return `Task`, and await it",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "nobody can await this `async void` method or see its errors",
        fix: "return `Task` and await the call; if a framework needs this exact signature, say so in your report",
    },
    // The next free edition of `core`: edition 8.
    membership: Some(Membership {
        pack: CORE,
        edition: 8,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[LanguagePattern {
        language: Language::CSharp,
        yaml: include_str!("csharp.yml"),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }]),
};
