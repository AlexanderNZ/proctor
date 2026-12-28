//! The name, words and patterns of R7b `no-call-without-timeout`
//! (docs/design/limits-flags-and-sleeps.md). C# has no pattern: its
//! `HttpClient` has a default timeout of 100 seconds, so the problem that the
//! rule checks for does not exist there.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-call-without-timeout",
    code: "R7b",
    summary: "an HTTP client or call has no timeout, and its library waits for a reply forever",
    message: "this HTTP client or call has no time limit",
    fix: "give it a timeout",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this HTTP client or call can wait forever for a reply",
        fix: "give it a timeout",
    },
    membership: Some(Membership {
        pack: CORE,
        edition: 1,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        // TypeScript and TSX share one YAML: their grammars give the same node
        // kinds for what the rule matches, and each has its own examples.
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
