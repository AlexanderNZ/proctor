//! The name, words and pattern of C9 `no-throw-ex`
//! (docs/design/language-rules.md, "CS3 `no-throw-ex`": CS3 was its working name).
//! C# only. In Java and TypeScript a caught exception that is thrown again by name keeps its
//! stack trace, and Rust has no `throw`.

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode};
use crate::rules::{AgentWords, CORE, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-throw-ex",
    code: "C9",
    summary: "rethrowing a caught exception by name replaces its stack trace with this line",
    message: "this `throw` starts the stack trace again here, so the place the error began is lost",
    fix: "rethrow with `throw;`",
    explain: include_str!("explain.md"),
    // The agent words say "error", not "exception": "exception" is one of the words that offer a
    // way out (`tests/agent_and_sarif.rs`).
    agent: AgentWords {
        message: "rethrowing the caught error by name drops its original stack trace",
        fix: "rethrow with `throw;`, or wrap it in a new error that takes this one as its inner error",
    },
    // The next free edition of `core`: edition 10.
    membership: Some(Membership {
        pack: CORE,
        edition: 10,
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
