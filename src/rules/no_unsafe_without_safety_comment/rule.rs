//! The name, words and pattern of C14 `no-unsafe-without-safety-comment`
//! (docs/design/language-rules.md, "RS1 `no-unsafe-without-safety-comment`": RS1 was its working
//! name). Rust only: Java and TypeScript have no `unsafe` block, and no source backs a rule yet
//! for the `unsafe` block of C#.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-unsafe-without-safety-comment",
    code: "C14",
    summary: "an `unsafe` block or `unsafe impl` with no comment that says why it is sound",
    message: "this `unsafe` has no `SAFETY:` comment that says why it is sound",
    fix: "write a `// SAFETY:` comment above it that names the invariant it relies on",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this `unsafe` has no `// SAFETY:` comment",
        fix: "write a `// SAFETY:` comment that says which invariant makes it sound; if you can't name one, say so in your report",
    },
    // The next free edition of `core`: edition 15.
    membership: Some(Membership {
        pack: CORE,
        edition: 15,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[LanguagePattern {
        language: Language::Rust,
        yaml: include_str!("rust.yml"),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }]),
};
