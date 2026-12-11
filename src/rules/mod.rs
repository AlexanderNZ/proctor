//! The rules: [`REGISTRY`] is the one table of every rule
//! (docs/design/check-engine.md, "For the implementer").
//!
//! Each rule has one folder, `src/rules/<slug with `_`>/`, that holds its
//! words (`rule.rs`), its long explanation (`explain.md`), one YAML per
//! language and the examples that test each YAML
//! (docs/design/pattern-rules.md, "What a rule is made of").

use crate::pattern::LanguagePattern;

pub mod no_swallowed_error {
    //! R1 `no-swallowed-error`.
    pub mod rule;
}

/// One rule: its permanent slug, its display code, its words and its check.
#[derive(Debug)]
pub struct RuleSpec {
    /// The permanent name, for example `no-swallowed-error`. Waivers and
    /// fingerprints use it.
    pub id: &'static str,
    /// The short display code, for example `R1`. It can change.
    pub code: &'static str,
    /// One line that says what the rule catches.
    pub summary: &'static str,
    /// What a finding says is wrong at its place.
    pub message: &'static str,
    /// What a finding says to do about it.
    pub fix: &'static str,
    /// The long explanation that `proctor explain` prints.
    pub explain: &'static str,
    /// How the rule finds its findings.
    pub kind: RuleKind,
}

/// How a rule finds its findings. More kinds come with later designs.
#[derive(Debug)]
pub enum RuleKind {
    /// A shape in the syntax tree, with one pattern for each language.
    Pattern(&'static [LanguagePattern]),
    /// A rule about the `allow` comments themselves (`crate::allow`). The engine
    /// reads the comments, so it has no pattern. A repository cannot turn it on
    /// or off, so [`REGISTRY`] never holds one.
    Allow,
}

/// Every rule, in the order of its code.
pub static REGISTRY: &[RuleSpec] = &[no_swallowed_error::rule::RULE];
