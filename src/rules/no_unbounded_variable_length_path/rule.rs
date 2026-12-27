//! The name, words and patterns of D3 `no-unbounded-variable-length-path`
//! (docs/design/data-access.md, "D3 `no-unbounded-variable-length-path`").

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{LanguagePattern, OffendingCode, SharedUtils};
use crate::rules::{AgentWords, DATABASE, Membership, RuleKind, RuleSpec};

/// The shape of the path and the exception for `shortestPath(..)`, which the YAML of each language
/// uses with `matches`. The entries name no node kind, so one file serves all five languages, and
/// the rule has its shape in one place.
const PATH: SharedUtils = SharedUtils {
    path: "src/rules/no_unbounded_variable_length_path/path.yml",
    yaml: include_str!("path.yml"),
};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-unbounded-variable-length-path",
    code: "D3",
    summary: "a variable-length path with no upper bound can walk the whole graph",
    message: "this graph path has no upper bound on its length",
    fix: "give the variable-length path an upper bound, such as `*1..4`",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this Cypher path can follow relationships to any depth, so one query can walk the whole graph",
        fix: "give the path the smallest upper bound the query needs, such as `*1..4`; if the graph's shape ends every path, such as a tree, say so in your report",
    },
    membership: Some(Membership {
        pack: DATABASE,
        edition: 3,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    // A finding starts at the literal, and its fingerprint holds the literal.
    kind: RuleKind::Pattern(&[
        LanguagePattern {
            language: Language::Java,
            yaml: include_str!("java.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(PATH),
        },
        // TypeScript and TSX share one YAML: their grammars give the same node kinds for what
        // the rule matches, and each has its own examples.
        LanguagePattern {
            language: Language::TypeScript,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(PATH),
        },
        LanguagePattern {
            language: Language::Tsx,
            yaml: include_str!("typescript.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(PATH),
        },
        LanguagePattern {
            language: Language::CSharp,
            yaml: include_str!("csharp.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(PATH),
        },
        LanguagePattern {
            language: Language::Rust,
            yaml: include_str!("rust.yml"),
            offending_code: OffendingCode::Matched,
            shared_utils: Some(PATH),
        },
    ]),
};
