//! The name, words and pattern of C10 `no-throw-in-dispose-or-finalizer`
//! (docs/design/language-rules.md, "CS4 `no-throw-in-dispose-or-finalizer`": CS4 was its working
//! name). C# only. Java's try-with-resources and TypeScript's `using` keep a failure of the
//! cleanup as a suppressed error, and a Rust `drop` cannot return an error.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-throw-in-dispose-or-finalizer",
    code: "C10",
    summary: "an exception thrown from `Dispose` or a finalizer hides the error that was already on its way, or ends the process",
    message: "this `throw` can leave a `Dispose` method or a finalizer, which hides the error that was already on its way",
    fix: "catch the failure inside the method, and record it",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `throw` can escape `Dispose` or a finalizer",
        fix: "handle the failure inside the method and record it, without throwing",
    },
    // The next free edition of `core`: edition 11.
    membership: Some(Membership {
        pack: CORE,
        edition: 11,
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
