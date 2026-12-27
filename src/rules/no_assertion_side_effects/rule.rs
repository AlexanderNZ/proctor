//! The name, words and patterns of C18 `no-assertion-side-effects`
//! (docs/design/values-and-secrets.md, "V3 `no-assertion-side-effects`": V3 was its working name).
//! Java and C#: an assertion that some builds remove holds an assignment or an increment.
//! TypeScript and Rust have no pattern: `explain.md` gives the reason for each.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-assertion-side-effects",
    code: "C18",
    summary: "an assertion changes state, so the program does something different when assertions are off",
    message: "this assertion changes state, and some builds remove assertions",
    fix: "do the work on its own line, and assert on the result",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this assertion changes state, so the code does something else when assertions are off, as they are in production",
        fix: "do the assignment or the increment in its own statement, keep the result in a variable, and assert on the variable",
    },
    // The next free edition of `core`: edition 19.
    membership: Some(Membership {
        pack: CORE,
        edition: 19,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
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
