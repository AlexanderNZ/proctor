//! The name, words and pattern of C3 `no-unsafe-double-checked-locking`
//! (docs/design/language-rules.md, "J2 `no-unsafe-double-checked-locking`": J2 was its
//! working name). Java only: C#'s memory model and its `Lazy<T>` idiom differ, TypeScript has no
//! shared-memory threads, and safe Rust has no data race.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-unsafe-double-checked-locking",
    code: "C3",
    summary: "double-checked locking on a field that isn't `volatile` can hand out an object before it's built",
    message: "this double-checked lock reads a field that isn't `volatile`, so another thread can see an object before it's built",
    fix: "declare the field `volatile`, or use a holder class",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this double-checked lock is unsafe: the field isn't `volatile`",
        fix: "declare the field `volatile`, or replace the lazy field with a holder class",
    },
    // The next free edition of `core`: edition 4.
    membership: Some(Membership {
        pack: CORE,
        edition: 4,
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
