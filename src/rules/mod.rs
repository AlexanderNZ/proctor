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

pub mod no_sleep_to_wait {
    //! F7 `no-sleep-to-wait`.
    pub mod rule;
}

pub mod no_endless_loop {
    //! R7a `no-endless-loop`.
    pub mod rule;
}

pub mod no_flag_argument {
    //! F2 `no-flag-argument`.
    pub mod rule;
}

pub mod no_call_without_timeout {
    //! R7b `no-call-without-timeout`.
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
    /// What the `agent` format says instead of `message` and `fix`.
    pub agent: AgentWords,
    /// How the rule finds its findings.
    pub kind: RuleKind,
}

/// The words of a finding for a coding agent (the `agent` format). They give the
/// fact and the fix, and never say how to switch a rule off or allow a finding:
/// choosing an exception is a person's call (docs/design/pattern-rules.md).
#[derive(Debug, Clone, Copy)]
pub struct AgentWords {
    /// What is wrong at the place of the finding.
    pub message: &'static str,
    /// What to do about it.
    pub fix: &'static str,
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
pub static REGISTRY: &[RuleSpec] = &[
    no_swallowed_error::rule::RULE,
    no_sleep_to_wait::rule::RULE,
    no_endless_loop::rule::RULE,
    no_flag_argument::rule::RULE,
    no_call_without_timeout::rule::RULE,
];

/// Every rule that a finding can name: the rules a repository can turn on, then
/// the rules about `allow` comments. `proctor explain` and the `sarif` format
/// list these.
pub fn known() -> impl Iterator<Item = &'static RuleSpec> {
    REGISTRY.iter().chain(crate::allow::RULES.iter().copied())
}
