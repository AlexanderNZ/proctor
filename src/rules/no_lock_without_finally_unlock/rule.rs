//! The name, words and pattern of C5 `no-lock-without-finally-unlock`
//! (docs/design/language-rules.md, "J4 `no-lock-without-finally-unlock`": J4 was its working
//! name). Java only: C#'s `Monitor.Enter` without a `finally` is the same trap, but no source
//! backs a rule there yet, so it is a candidate for a later language edition. TypeScript has no
//! lock, and a Rust guard releases its lock when it is dropped.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-lock-without-finally-unlock",
    code: "C5",
    summary: "a lock released outside a `finally` stays held when the code it guards throws",
    message: "this lock isn't released in a `finally`, so an exception leaves it held",
    fix: "follow `lock()` with `try {{ … }} finally {{ unlock(); }}`",
    explain: include_str!("explain.md"),
    // The agent text may not hold a word that offers a way out, and `exception` is one of them
    // (tests/agent_and_sarif.rs), so the message says "a throw".
    agent: AgentWords {
        message: "a throw between `lock()` and `unlock()` leaves this lock held for good",
        fix: "put the guarded code in a `try` right after `lock()`, and call `unlock()` in its `finally`; if another method releases this lock on purpose, say so in your report",
    },
    // The next free edition of `core`: edition 6.
    membership: Some(Membership {
        pack: CORE,
        edition: 6,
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
