//! The name, words and patterns of H1 `no-stack-trace-in-response`
//! (docs/design/stack-trace-in-response.md, "H1 `no-stack-trace-in-response`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, HTTP, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-stack-trace-in-response",
    code: "H1",
    summary: "a response carries an error's stack trace or full text, which tells the caller how the server is built",
    message: "this response sends an error's stack trace or full text to the caller",
    fix: "send a fixed message and an error code, and write the stack trace to the log",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this response sends an error's stack trace or full text to the caller, who can read the server's internals from it",
        fix: "send a fixed message, an error code and a correlation id, and write the stack trace to the log; if this response only runs in development, say so in your report",
    },
    membership: Some(Membership {
        pack: HTTP,
        edition: 1,
        recommended: Level::Required,
        later_languages: &[],
    }),
    skips_test_code: false,
    // A finding starts at the stack form, and its fingerprint holds the text of the stack form.
    kind: RuleKind::Pattern(&[LanguagePattern {
        language: Language::Java,
        yaml: include_str!("java.yml"),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }]),
};
