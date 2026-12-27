//! The name, words and pattern of C6 `no-equals-without-hashcode`
//! (docs/design/language-rules.md, "J5 `no-equals-without-hashcode`": J5 was its working name).
//! Java only: C# warns about `Equals` without `GetHashCode` by default (CS0659), TypeScript has
//! no hash protocol, and Rust's `PartialEq` without `Hash` is legal.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-equals-without-hashcode",
    code: "C6",
    summary: "a class that overrides `equals` without `hashCode` breaks every hash-based collection",
    message: "this type overrides `equals` but not `hashCode`, so equal objects can have different hash codes",
    fix: "override `hashCode` from the same fields that `equals` compares",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this type overrides `equals` without `hashCode`",
        fix: "add a `hashCode` that uses the same fields as `equals`",
    },
    // The next free edition of `core`: edition 7.
    membership: Some(Membership {
        pack: CORE,
        edition: 7,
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
