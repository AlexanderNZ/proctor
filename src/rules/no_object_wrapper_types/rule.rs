//! The name, words and pattern of C11 `no-object-wrapper-types`
//! (docs/design/language-rules.md, "TS1 `no-object-wrapper-types`": TS1 was its working name).
//! TypeScript and TSX only. C# and Rust have no wrapper types, and Java converts a boxed type and
//! its primitive both ways.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-object-wrapper-types",
    code: "C11",
    summary: "`String`, `Number` and the other wrapper types are object types, not the primitive types the code means",
    message: "this type is an object wrapper, not the primitive it looks like",
    fix: "write the lowercase primitive type, such as `string`",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this is a wrapper object type, not a primitive",
        fix: "use the lowercase type: `string`, `number`, `boolean`, `symbol` or `bigint`",
    },
    // The next free edition of `core`: edition 12.
    membership: Some(Membership {
        pack: CORE,
        edition: 12,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
