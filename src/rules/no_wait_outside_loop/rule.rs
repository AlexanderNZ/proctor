//! The name, words and pattern of C2 `no-wait-outside-loop` (docs/design/language-rules.md,
//! "J1 `no-wait-outside-loop`": J1 was its working name). Java only: C# (`Monitor.Wait`) and
//! Rust (`Condvar::wait`) have the same trap, and no source backs a rule there yet, so each is
//! a candidate for a later language edition. TypeScript has no condition wait.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-wait-outside-loop",
    code: "C2",
    summary: "a `wait` outside a loop can return before the condition it waits for holds",
    message: "this `wait` isn't in a loop, so it can return before its condition holds",
    fix: "call `wait` inside a `while` loop that tests the condition",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `wait` can return before its condition is true",
        fix: "call `wait` in a `while` loop that tests the condition each time it wakes",
    },
    // The next free edition of `core`: edition 3.
    membership: Some(Membership {
        pack: CORE,
        edition: 3,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[LanguagePattern {
        language: Language::Java,
        yaml: include_str!("java.yml"),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }]),
};
