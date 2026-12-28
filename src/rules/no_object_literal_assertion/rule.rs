//! The name, words and patterns of C13 `no-object-literal-assertion`
//! (docs/design/language-rules.md, "TS3 `no-object-literal-assertion`": TS3 was its working name).
//! TypeScript and TSX only. Java, C# and Rust have no assertion that switches off the check of a
//! literal.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-object-literal-assertion",
    code: "C13",
    summary: "a type assertion on a literal stops the type checker from checking it",
    message: "this assertion stops the type checker from checking the literal",
    fix: "declare the variable's type, or use `satisfies`",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "`as` on this literal hides missing and extra fields from the type checker",
        fix: "give the variable a type annotation, or write `satisfies T`; if a test needs a partial object on purpose, say so in your report",
    },
    // The next free edition of `core`: edition 14. It recommends `report-only`, because most of
    // what it finds in a real repository is a partial object in a test.
    membership: Some(Membership {
        pack: CORE,
        edition: 14,
        recommended: Level::ReportOnly,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("tsx.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
