//! The name, words and pattern of C4 `no-interrupt-swallow` (docs/design/language-rules.md,
//! "J3 `no-interrupt-swallow`": J3 was its working name). Java only: C# has `Thread.Interrupt`,
//! and a `catch` of `ThreadInterruptedException` can swallow it the same way, but no source backs
//! a rule there yet, so it is a candidate for a later language edition. TypeScript and Rust have
//! no thread interrupt.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-interrupt-swallow",
    code: "C4",
    summary: "a caught interrupt that isn't restored is lost, so the code that asked the thread to stop never learns it",
    message: "this `catch` swallows the interrupt, so the code that asked this thread to stop can't see it",
    fix: "call `Thread.currentThread().interrupt()` in the `catch`, or rethrow",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `catch` clears the thread's interrupt and doesn't restore it",
        fix: "call `Thread.currentThread().interrupt()` in the `catch`, or rethrow the exception",
    },
    // The next free edition of `core`: edition 5.
    membership: Some(Membership {
        pack: CORE,
        edition: 5,
        recommended: Level::Required,
        later_languages: &[],
    }),
    kind: RuleKind::Pattern(&[LanguagePattern {
        language: Language::Java,
        yaml: include_str!("java.yml"),
        offending_code: OffendingCode::Matched,
    }]),
};
