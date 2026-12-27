//! The name, words and patterns of M1 `no-public-setter-on-value-equal-class`
//! (docs/design/layer-keyed-rules.md, "M1 `no-public-setter-on-value-equal-class`"). The rule
//! runs only on the files of the layers that have the role `domain`. Rust has no pattern: the
//! problem does not exist there, and the explanation says why.

use crate::finding::Level;
use crate::language::Language;
use crate::layers::Role;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, DOMAIN_MODEL, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-public-setter-on-value-equal-class",
    code: "M1",
    summary: "a domain class that compares by value can be changed by other code, so a copy that someone holds, or a key in a hash map, changes under them",
    message: "this class compares by value, and this setter or field lets other code change it",
    fix: "set every field in the constructor, and return a new value instead of changing this one",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this domain class compares by value, but code outside it can change it",
        fix: "make it immutable: set its fields in the constructor, and return a new instance from any change; if it's an entity compared by its identity, or it must change for speed, say so in your report",
    },
    membership: Some(Membership {
        pack: DOMAIN_MODEL,
        edition: 1,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: Some(Role::Domain),
    // A finding starts at the setter, the field, the property or the annotation, and its
    // fingerprint holds the matched text.
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        // TypeScript and TSX share one YAML: the two grammars give the same node kinds for what
        // the rule reads.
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
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
