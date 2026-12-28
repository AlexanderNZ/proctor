//! The name, words and pattern of C8 `no-lock-on-public-object`
//! (docs/design/language-rules.md, "CS2 `no-lock-on-public-object`": CS2 was its working name).
//! C# only. Java's `synchronized (this)` takes the same lock, but Java's idiom differs and no
//! source backs a rule there, so Java is not a candidate. TypeScript has no lock, and a Rust
//! `Mutex` owns its data, so nothing else can lock it.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-lock-on-public-object",
    code: "C8",
    summary: "a `lock` on an object that other code can reach can deadlock with code you don't control",
    message: "this `lock` uses an object that code outside the class can lock too",
    fix: "lock a private `readonly` field that holds a new object",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `lock` uses an object that other code can also lock",
        fix: "add a `private readonly object` field and lock that",
    },
    // The next free edition of `core`: edition 9.
    membership: Some(Membership {
        pack: CORE,
        edition: 9,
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
