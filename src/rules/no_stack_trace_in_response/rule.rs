//! The name, words and patterns of H1 `no-stack-trace-in-response`
//! (docs/design/stack-trace-in-response.md, "H1 `no-stack-trace-in-response`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode, SharedUtils};
use crate::rules::{AgentWords, HTTP, Membership, RuleKind, RuleSpec};

/// The utils of TypeScript and TSX: everything but the angle-bracket cast, which only TypeScript can
/// read. The entries name node kinds that the two grammars share.
const TYPESCRIPT_SHARED: SharedUtils = SharedUtils {
    path: "src/rules/no_stack_trace_in_response/typescript-shared.yml",
    yaml: include_str!("typescript-shared.yml"),
};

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
    role: None,
    // A finding starts at the stack form, and its fingerprint holds the text of the stack form.
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        // TypeScript and TSX share the utils of one file. Only the TypeScript pattern reads the
        // angle-bracket cast.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(TYPESCRIPT_SHARED),
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("tsx.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(TYPESCRIPT_SHARED),
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        },
    ]),
};
