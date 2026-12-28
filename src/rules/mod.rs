//! The rules: [`REGISTRY`] is the one table of every rule
//! (docs/design/check-engine.md, "For the implementer").
//!
//! Each rule has one folder, `src/rules/<slug with `_`>/`, that holds its
//! words (`rule.rs`), its long explanation (`explain.md`), one YAML per
//! language and the examples that test each YAML
//! (docs/design/pattern-rules.md, "What a rule is made of"). The folder of a
//! boundary rule has no YAML: its `rule.rs` also holds the code that judges the
//! imports, and its examples are one example repository for each language
//! (docs/design/layers.md, "How boundary rules are tested"). The folder of a measure rule has
//! no YAML either: its `rule.rs` holds the node kinds that it counts in each language and the
//! code that counts, and its examples are a `bad` and a `good` file for each language, as a
//! pattern rule has them (docs/design/size-limits.md, "How a rule with a number is built").

use crate::finding::Level;
use crate::language::Language;
use crate::layers::Role;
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

pub mod no_catch_all {
    //! C1 `no-catch-all`.
    pub mod rule;
}

pub mod no_wait_outside_loop {
    //! C2 `no-wait-outside-loop`.
    pub mod rule;
}

pub mod no_unsafe_double_checked_locking {
    //! C3 `no-unsafe-double-checked-locking`.
    pub mod rule;
}

pub mod no_interrupt_swallow {
    //! C4 `no-interrupt-swallow`.
    pub mod rule;
}

pub mod no_lock_without_finally_unlock {
    //! C5 `no-lock-without-finally-unlock`.
    pub mod rule;
}

pub mod no_equals_without_hashcode {
    //! C6 `no-equals-without-hashcode`.
    pub mod rule;
}

pub mod no_async_void {
    //! C7 `no-async-void`.
    pub mod rule;
}

pub mod no_lock_on_public_object {
    //! C8 `no-lock-on-public-object`.
    pub mod rule;
}

pub mod no_throw_ex {
    //! C9 `no-throw-ex`.
    pub mod rule;
}

pub mod no_throw_in_dispose_or_finalizer {
    //! C10 `no-throw-in-dispose-or-finalizer`.
    pub mod rule;
}

pub mod no_object_wrapper_types {
    //! C11 `no-object-wrapper-types`.
    pub mod rule;
}

pub mod no_any_return_type {
    //! C12 `no-any-return-type`.
    pub mod rule;
}

pub mod no_object_literal_assertion {
    //! C13 `no-object-literal-assertion`.
    pub mod rule;
}

pub mod no_unsafe_without_safety_comment {
    //! C14 `no-unsafe-without-safety-comment`.
    pub mod rule;
}

pub mod no_hardcoded_secret {
    //! C15 `no-hardcoded-secret`.
    pub mod rule;
}

pub mod no_return_null_collection {
    //! C16 `no-return-null-collection`.
    pub mod rule;
}

pub mod no_float_literal_equality {
    //! C17 `no-float-literal-equality`.
    pub mod rule;
}

pub mod no_assertion_side_effects {
    //! C18 `no-assertion-side-effects`.
    pub mod rule;
}

pub mod no_undeclared_layer_import {
    //! L1 `no-undeclared-layer-import`.
    pub mod rule;
}

pub mod no_layer_cycle {
    //! L2 `no-layer-cycle`.
    pub mod rule;
}

pub mod no_banned_package_import {
    //! L3 `no-banned-package-import`.
    pub mod rule;
}

pub mod no_query_in_loop {
    //! D1 `no-query-in-loop`.
    pub mod rule;
}

pub mod no_sql_string_concatenation {
    //! D2 `no-sql-string-concatenation`.
    pub mod rule;
}

pub mod no_unbounded_variable_length_path {
    //! D3 `no-unbounded-variable-length-path`.
    pub mod rule;
}

pub mod no_stack_trace_in_response {
    //! H1 `no-stack-trace-in-response`.
    pub mod rule;
}

pub mod no_public_setter_on_value_equal_class {
    //! M1 `no-public-setter-on-value-equal-class`.
    pub mod rule;
}

pub mod no_long_parameter_list {
    //! X1 `no-long-parameter-list`.
    pub mod rule;
}

pub mod no_deep_nesting {
    //! X2 `no-deep-nesting`.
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
    /// The pack the rule is in, with its edition and recommended level. `None`
    /// for a rule that is in no pack and is always on: the rules about `allow`
    /// comments (docs/design/packs.md, "What a pack is").
    pub membership: Option<Membership>,
    /// True for a rule that does not run on a file under the test paths of the repository
    /// (`crate::paths::TestPaths`). Other rules still run there. A boundary rule reads imports
    /// across files and does not use it, so it never sets it: a test of the registry checks this
    /// (docs/design/values-and-secrets.md, "Test code").
    pub skips_test_code: bool,
    /// The role of the layers whose files the rule runs on, or `None` for a rule that runs on
    /// every checked file. A rule with a role runs only on the checked files of the layers that
    /// have that role (docs/design/layer-keyed-rules.md, "The `role` key").
    pub role: Option<Role>,
    /// How the rule finds its findings.
    pub kind: RuleKind,
}

impl RuleSpec {
    /// The languages of a pattern rule: the language of each of its patterns, once each, in
    /// the order of [`Language::ALL`]. The languages of a measure rule: the list of its
    /// [`Measure`]. `None` for a rule of another kind: the languages of a boundary rule are not
    /// a list in the registry, and its explanation names them (docs/design/language-rules.md,
    /// "The policy").
    #[must_use]
    pub fn languages(&self) -> Option<Vec<Language>> {
        let patterns = match self.kind {
            RuleKind::Pattern(patterns) => patterns,
            RuleKind::Measure(measure) => return Some(measure.languages.to_vec()),
            RuleKind::Boundary(_) | RuleKind::Allow => return None,
        };
        Some(
            Language::ALL
                .iter()
                .copied()
                .filter(|language| patterns.iter().any(|pattern| pattern.language == *language))
                .collect(),
        )
    }
}

/// The facts that a rule holds about its pack. The three belong together: a rule
/// that is in a pack has all of them, so none can be missing
/// (docs/design/packs.md, "What a pack is"). They never change for a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Membership {
    /// The name of the pack, for example `core`.
    pub pack: &'static str,
    /// The edition of the pack at which the rule joined it. The first rules of a
    /// pack are edition 1.
    pub edition: u32,
    /// The level that the rule's design argues for.
    pub recommended: Level,
    /// The languages that joined the rule after the rule joined the pack, each with the later
    /// edition of the pack at which it joined. Each other language of the rule joined with the
    /// rule (docs/design/java-imports.md, "The trial").
    pub later_languages: &'static [LanguageEdition],
}

/// A language that joined a rule after the rule joined its pack, and the edition of the pack
/// at which it joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageEdition {
    pub language: Language,
    pub edition: u32,
}

impl Membership {
    /// The one line that `proctor explain` prints above the explanation of a
    /// rule: the facts of the rule, in the words of docs/design/packs.md.
    #[must_use]
    pub fn line(self) -> String {
        format!(
            "pack: {} (edition {}); recommended level: {}",
            self.pack,
            self.edition,
            self.recommended.word()
        )
    }

    /// The languages of the rule that joined the pack after the edition `reviewed`, in the
    /// order of [`Membership::later_languages`]. In a repository that reviewed that edition,
    /// they run on trial.
    pub fn languages_after(self, reviewed: u32) -> impl Iterator<Item = Language> {
        self.later_languages
            .iter()
            .filter(move |joined| joined.edition > reviewed)
            .map(|joined| joined.language)
    }

    /// Each edition of the pack that this membership marks: the edition at which the rule
    /// joined, then the edition at which each later language joined.
    fn editions(self) -> impl Iterator<Item = u32> {
        std::iter::once(self.edition)
            .chain(self.later_languages.iter().map(|joined| joined.edition))
    }
}

/// The core pack: any code in a supported language, and it needs nothing from the
/// repository. The first rules of it are edition 1.
pub const CORE: &str = "core";

/// One pack: a name and what it is for. The rules that are in it say so in their own
/// [`Membership`], so no second list of them can drift.
#[derive(Debug)]
pub struct PackSpec {
    /// The name that `[packs]` and `proctor explain` use, for example `core`.
    pub name: &'static str,
    /// What the pack is for, in one line.
    pub purpose: &'static str,
    /// What the pack needs from the repository, in one line.
    pub needs: &'static str,
    /// The `found` line of `proctor packs`: what proctor sees in the repository that bears on
    /// the pack. A pack that needs nothing says `nothing to set up`; a pack that needs
    /// something, where proctor sees nothing, says `nothing found`
    /// (docs/design/packs.md, "`proctor packs`").
    pub found: Found,
}

/// Where the `found` line of a pack comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// The same words in every repository.
    Fixed(&'static str),
    /// The count of what `proctor layers draft` finds in the repository
    /// (docs/design/layers.md, "The `layers` pack").
    LayersDraft,
    /// The layers of the map that have a role: `the domain is layer domain`, or `nothing found`
    /// (docs/design/layer-keyed-rules.md, "M1's pack").
    LayersWithRole(Role),
}

impl PackSpec {
    /// The edition of the pack: the newest edition at which a rule of `registry`, or a later
    /// language of one, joined it.
    #[must_use]
    pub fn edition(&self, registry: &[RuleSpec]) -> u32 {
        registry
            .iter()
            .filter_map(|rule| rule.membership)
            .filter(|membership| membership.pack == self.name)
            .flat_map(Membership::editions)
            .max()
            .unwrap_or(0)
    }
}

/// The layers pack: a repository that names its layers (docs/design/layers.md, "The `layers`
/// pack").
pub const LAYERS: &str = "layers";

/// The database pack: code that reads or writes a SQL or graph database, and it needs nothing
/// from the repository (docs/design/data-access.md, "The `database` pack").
pub const DATABASE: &str = "database";

/// The http pack: code that serves HTTP responses, an API or pages, and it needs nothing from the
/// repository (docs/design/stack-trace-in-response.md, "The `http` pack").
pub const HTTP: &str = "http";

/// The domain-model pack: a repository that models its domain with value objects and entities.
/// It needs a layer map with a layer that is the domain (docs/design/layer-keyed-rules.md, "M1's
/// pack").
pub const DOMAIN_MODEL: &str = "domain-model";

/// The complexity pack: any code in a supported language, where a team wants a limit on how big
/// a function grows. It needs nothing from the repository (docs/design/size-limits.md, "The
/// `complexity` pack").
pub const COMPLEXITY: &str = "complexity";

/// Every pack, in the order that `proctor packs` prints them: `domain-model` follows `layers`,
/// because it needs the layer map (docs/design/layer-keyed-rules.md, "M1's pack").
pub static PACKS: &[PackSpec] = &[
    PackSpec {
        name: CORE,
        purpose: "any code in a supported language",
        needs: "nothing",
        found: Found::Fixed("nothing to set up"),
    },
    PackSpec {
        name: LAYERS,
        purpose: "a repository that names its layers",
        needs: "[layers]",
        found: Found::LayersDraft,
    },
    PackSpec {
        name: DOMAIN_MODEL,
        purpose: "a repository that models its domain with value objects and entities",
        needs: "[layers], with a layer that is the domain",
        found: Found::LayersWithRole(Role::Domain),
    },
    PackSpec {
        name: DATABASE,
        purpose: "code that reads or writes a SQL or graph database",
        needs: "nothing",
        found: Found::Fixed("nothing to set up"),
    },
    PackSpec {
        name: HTTP,
        purpose: "code that serves HTTP responses: an API or pages",
        needs: "nothing",
        found: Found::Fixed("nothing to set up"),
    },
    PackSpec {
        name: COMPLEXITY,
        purpose: "any code in a supported language, where a team wants a limit on how big a function grows",
        needs: "nothing",
        found: Found::Fixed("nothing to set up"),
    },
];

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

/// The words of one case of a rule, in place of the rule's own `message`, `fix` and `agent`
/// words: L1 says one thing of an import of another layer and another of an import of a file
/// in no layer. The case lives in the rule's `rule.rs`, beside the rule's own words.
#[derive(Debug, Clone, Copy)]
pub struct CaseWords {
    /// What is wrong at the place of the finding.
    pub message: &'static str,
    /// What to do about it.
    pub fix: &'static str,
    /// What the `agent` format says instead.
    pub agent: AgentWords,
}

/// What a boundary rule reads, which decides the rows of "A rule that would see nothing" that
/// apply to it (docs/design/layers.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reads {
    /// Each import of a Rust, TypeScript or Java file, followed to the file that it names (L1, L2).
    /// The rule needs a map of two layers, and imports that lead to files.
    Imports,
    /// The name that each import is written with, in all four languages, which is never
    /// followed to a file (L3). The rule needs a `banned-packages` list.
    PackageNames,
}

/// A boundary rule: what it reads, and the code that judges what it read.
#[derive(Debug, Clone, Copy)]
pub struct Boundary {
    pub reads: Reads,
    pub judge: crate::boundary::Judge,
}

/// The gap of a measure rule's words that the threshold fills: the most that passes
/// (docs/design/size-limits.md, "How a rule with a number is built").
pub const LIMIT_GAP: &str = "limit";

/// A measure rule: a count in the syntax tree, compared with a threshold. A pattern cannot hold
/// a number that a repository sets, so the count is Rust code in the rule's `rule.rs`
/// (docs/design/size-limits.md, "How a rule with a number is built").
#[derive(Debug, Clone, Copy)]
pub struct Measure {
    /// The largest count that passes when the repository sets no other. It is a fact of the
    /// rule, and it never changes (docs/design/size-limits.md, "A repository can set it").
    pub default_threshold: u32,
    /// What the threshold is, in the words that finish "must be a whole number from 1 to 14,":
    /// `the most parameters a function may take`. The message of a threshold out of its range
    /// says it.
    pub limit_is: &'static str,
    /// The gap of the rule's words that the count of a finding fills, such as `count`. The
    /// threshold fills [`LIMIT_GAP`].
    pub count_gap: &'static str,
    /// The languages that the rule counts in, in the order of [`Language::ALL`].
    pub languages: &'static [Language],
    /// The count: each place in a source of the language whose count is above the threshold.
    /// The engine sorts the findings of a run by file and line.
    pub find: fn(Language, &str, u32) -> Vec<Measured>,
}

impl Measure {
    /// The lowest threshold that a repository may set.
    pub const LOWEST_THRESHOLD: u32 = 1;

    /// The highest threshold that a repository may set: twice the default. This is the one place
    /// that says "twice": the check of `[thresholds]`, its error messages and `proctor explain`
    /// all read it, so a typo such as `70` for `7` never switches the rule off
    /// (docs/design/size-limits.md, "A repository can set it").
    #[must_use]
    pub const fn top_threshold(self) -> u32 {
        self.default_threshold.saturating_mul(2)
    }
}

/// One place whose count is above the threshold: where its finding starts, and the count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Measured {
    /// Where the finding starts, its offending code for the fingerprint, and the function
    /// around it.
    pub at: crate::pattern::Match,
    /// What the rule counted there.
    pub count: u32,
}

/// How a rule finds its findings. More kinds come with later designs.
#[derive(Debug)]
pub enum RuleKind {
    /// A shape in the syntax tree, with one pattern for each language.
    Pattern(&'static [LanguagePattern]),
    /// A rule about where code is: its code judges the imports of the checked files in a
    /// layer against the layer map (docs/design/layers.md, "The words this design uses"). It
    /// has no pattern.
    Boundary(Boundary),
    /// A rule with a number: its code counts in the syntax tree, and a count above the
    /// threshold is a finding (docs/design/size-limits.md, "How a rule with a number is
    /// built"). It has no pattern.
    Measure(Measure),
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
    no_catch_all::rule::RULE,
    no_wait_outside_loop::rule::RULE,
    no_unsafe_double_checked_locking::rule::RULE,
    no_interrupt_swallow::rule::RULE,
    no_lock_without_finally_unlock::rule::RULE,
    no_equals_without_hashcode::rule::RULE,
    no_async_void::rule::RULE,
    no_lock_on_public_object::rule::RULE,
    no_throw_ex::rule::RULE,
    no_throw_in_dispose_or_finalizer::rule::RULE,
    no_object_wrapper_types::rule::RULE,
    no_any_return_type::rule::RULE,
    no_object_literal_assertion::rule::RULE,
    no_unsafe_without_safety_comment::rule::RULE,
    no_hardcoded_secret::rule::RULE,
    no_return_null_collection::rule::RULE,
    no_float_literal_equality::rule::RULE,
    no_assertion_side_effects::rule::RULE,
    no_undeclared_layer_import::rule::RULE,
    no_layer_cycle::rule::RULE,
    no_banned_package_import::rule::RULE,
    no_query_in_loop::rule::RULE,
    no_sql_string_concatenation::rule::RULE,
    no_unbounded_variable_length_path::rule::RULE,
    no_stack_trace_in_response::rule::RULE,
    no_public_setter_on_value_equal_class::rule::RULE,
    no_long_parameter_list::rule::RULE,
    no_deep_nesting::rule::RULE,
];

/// Every rule that a finding can name: the rules a repository can turn on, then
/// the rules about `allow` comments. `proctor explain` and the `sarif` format
/// list these.
pub fn known() -> impl Iterator<Item = &'static RuleSpec> {
    REGISTRY.iter().chain(crate::allow::RULES.iter().copied())
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the check takes the registry as an argument, so a
    //! test can hand it a registry that no real rule gives (docs/design/packs.md, "How we'll
    //! know it works", test 7).

    use super::*;

    /// Why a registry breaks the rules of packs, or `Ok` when it keeps them: each rule has a
    /// pack, an edition of 1 or more and a recommended level; the
    /// editions of a pack run 1, 2, 3 with no gap, and each edition after the first holds one
    /// rule; no pack has the name of a rule.
    fn broken_by(registry: &[RuleSpec]) -> Result<(), String> {
        let mut packs: Vec<&str> = Vec::new();
        for rule in registry {
            let membership = rule
                .membership
                .ok_or_else(|| format!("{} is in no pack", rule.id))?;
            if membership.pack.is_empty() {
                return Err(format!("{} has an empty pack name", rule.id));
            }
            if membership.edition == 0 {
                return Err(format!("{} has edition 0; editions start at 1", rule.id));
            }
            for (index, joined) in membership.later_languages.iter().enumerate() {
                if joined.edition <= membership.edition {
                    return Err(format!(
                        "{} has {:?} at edition {}, not after the rule's edition {}",
                        rule.id, joined.language, joined.edition, membership.edition
                    ));
                }
                if membership.later_languages[..index]
                    .iter()
                    .any(|earlier| earlier.language == joined.language)
                {
                    return Err(format!("{} has {:?} twice", rule.id, joined.language));
                }
            }
            if !packs.contains(&membership.pack) {
                packs.push(membership.pack);
            }
        }
        for pack in packs {
            if let Some(clash) = registry
                .iter()
                .chain(crate::allow::RULES.iter().copied())
                .find(|rule| rule.id == pack)
            {
                return Err(format!("the pack {pack} has the slug of {}", clash.id));
            }
            let members: Vec<Membership> = registry
                .iter()
                .filter_map(|rule| rule.membership)
                .filter(|membership| membership.pack == pack)
                .collect();
            let editions: Vec<u32> = members
                .iter()
                .map(|membership| membership.edition)
                .collect();
            let language_editions: Vec<u32> = members
                .iter()
                .flat_map(|membership| membership.later_languages)
                .map(|joined| joined.edition)
                .collect();
            let newest = editions
                .iter()
                .chain(&language_editions)
                .copied()
                .max()
                .unwrap_or(0);
            for edition in 2..=newest {
                let holders = editions.iter().filter(|&&e| e == edition).count();
                let languages = language_editions.iter().filter(|&&e| e == edition).count();
                match (holders, languages) {
                    (1, 0) | (0, 1..) => {}
                    (_, 0) => {
                        return Err(format!(
                            "{pack} edition {edition} holds {holders} rules; each edition after the first holds one"
                        ));
                    }
                    _ => {
                        return Err(format!(
                            "{pack} edition {edition} holds {holders} rules and {languages} later languages; an edition after the first holds one rule, or only later languages"
                        ));
                    }
                }
            }
            if !editions.contains(&1) {
                return Err(format!("{pack} has no rule at edition 1"));
            }
        }
        Ok(())
    }

    /// Why a registry and a default list of test paths break the rules of test code, or `Ok`
    /// when they keep them: each glob of `defaults` compiles as a glob of `check.exclude` does,
    /// so a bad default is a defect in proctor, and no boundary rule sets `skips_test_code`, as a
    /// boundary rule reads imports across files and does not use it
    /// (docs/design/values-and-secrets.md, § The work, ticket 1).
    fn test_code_broken_by(registry: &[RuleSpec], defaults: &[&str]) -> Result<(), String> {
        let defaults: Vec<String> = defaults.iter().map(|glob| (*glob).to_owned()).collect();
        let _ = crate::paths::compile_globs("the default test paths", &defaults)?;
        match registry
            .iter()
            .find(|rule| rule.skips_test_code && matches!(rule.kind, RuleKind::Boundary(_)))
        {
            Some(rule) => Err(format!(
                "{} is a boundary rule and sets skips_test_code, which a boundary rule does not use",
                rule.id
            )),
            None => Ok(()),
        }
    }

    #[test]
    fn the_registry_and_the_default_test_paths_keep_the_rules_of_test_code() {
        assert_eq!(
            test_code_broken_by(REGISTRY, crate::paths::DEFAULT_TEST_PATHS),
            Ok(())
        );
    }

    #[test]
    fn a_boundary_rule_that_skips_test_code_breaks_the_check() {
        let rules = [
            no_swallowed_error::rule::RULE,
            RuleSpec {
                skips_test_code: true,
                ..no_layer_cycle::rule::RULE
            },
        ];

        assert_eq!(
            test_code_broken_by(&rules, &["**/test/**"]),
            Err(
                "no-layer-cycle is a boundary rule and sets skips_test_code, which a boundary rule does not use"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_pattern_rule_that_skips_test_code_keeps_the_check() {
        let rules = [RuleSpec {
            skips_test_code: true,
            ..no_swallowed_error::rule::RULE
        }];

        assert_eq!(test_code_broken_by(&rules, &["**/test/**"]), Ok(()));
    }

    #[test]
    fn a_default_test_path_that_does_not_compile_breaks_the_check() {
        for bad in ["**/[/**", "/tests/**", "../tests/**", ""] {
            assert!(
                test_code_broken_by(REGISTRY, &["**/test/**", bad])
                    .is_err_and(|error| error.contains("the default test paths")),
                "{bad:?}"
            );
        }
    }

    /// Why a registry breaks the rule of explanations, or `Ok` when it keeps it: for each
    /// supported language that a pattern rule has no pattern for, the explanation of the rule
    /// names the language (docs/design/language-rules.md, "The policy", and "How we'll know it
    /// works", test 5). TSX is the TypeScript grammar for JSX: when a rule has neither, an
    /// explanation that names TypeScript names both. The reason itself is prose, which a test
    /// cannot judge.
    fn unexplained_languages(registry: &[RuleSpec]) -> Result<(), String> {
        for rule in registry {
            let Some(languages) = rule.languages() else {
                continue;
            };
            for &language in Language::ALL {
                if languages.contains(&language) {
                    continue;
                }
                let name =
                    if language == Language::Tsx && !languages.contains(&Language::TypeScript) {
                        Language::TypeScript.title()
                    } else {
                        language.title()
                    };
                if !names(rule.explain, name) {
                    return Err(format!(
                        "{} has no {} pattern, and its explanation does not name {name}",
                        rule.id,
                        language.title()
                    ));
                }
            }
        }
        Ok(())
    }

    /// True when `text` holds `name` as a whole word: no letter or digit comes just before it
    /// or just after it, so `JavaScript` does not name Java.
    fn names(text: &str, name: &str) -> bool {
        text.match_indices(name).any(|(start, _)| {
            let before = text[..start].chars().next_back();
            let after = text[start + name.len()..].chars().next();
            !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
        })
    }

    /// A pattern in `language`. The test never compiles it, so its YAML is empty.
    const fn pattern(language: Language) -> LanguagePattern {
        LanguagePattern {
            language,
            yaml: "",
            offending_code: crate::pattern::OffendingCode::Matched,
            shared_utils: None,
        }
    }

    /// A pattern rule with the patterns `patterns` and the explanation `explain`.
    fn explained(patterns: &'static [LanguagePattern], explain: &'static str) -> RuleSpec {
        RuleSpec {
            id: "a",
            explain,
            kind: RuleKind::Pattern(patterns),
            ..no_swallowed_error::rule::RULE
        }
    }

    const NO_CSHARP: &[LanguagePattern] = &[
        pattern(Language::Rust),
        pattern(Language::Java),
        pattern(Language::TypeScript),
        pattern(Language::Tsx),
    ];

    const RUST_ONLY: &[LanguagePattern] = &[pattern(Language::Rust)];

    #[test]
    fn a_rule_with_no_csharp_pattern_whose_explanation_does_not_name_csharp_breaks_the_check() {
        let rules = [explained(
            NO_CSHARP,
            "# a\n\nIn Rust, Java, TypeScript and TSX, a call with no timeout.\n",
        )];

        assert_eq!(
            unexplained_languages(&rules),
            Err("a has no C# pattern, and its explanation does not name C#".to_owned())
        );
    }

    #[test]
    fn a_rule_with_no_csharp_pattern_whose_explanation_names_csharp_keeps_the_check() {
        let rules = [explained(
            NO_CSHARP,
            "# a\n\nIn C#, nothing is flagged: the client has a default timeout.\n",
        )];

        assert_eq!(unexplained_languages(&rules), Ok(()));
    }

    #[test]
    fn a_name_inside_a_longer_word_does_not_name_the_language() {
        let rules = [explained(
            RUST_ONLY,
            "No pattern in JavaScript, TypeScript or C#.\n",
        )];

        assert_eq!(
            unexplained_languages(&rules),
            Err("a has no Java pattern, and its explanation does not name Java".to_owned())
        );
    }

    #[test]
    fn a_rule_with_neither_typescript_nor_tsx_names_both_by_naming_typescript() {
        let rules = [explained(
            RUST_ONLY,
            "Java, TypeScript and C# have no such call.\n",
        )];

        assert_eq!(unexplained_languages(&rules), Ok(()));
    }

    #[test]
    fn a_rule_with_typescript_and_no_tsx_must_name_tsx() {
        const NO_TSX: &[LanguagePattern] = &[
            pattern(Language::Rust),
            pattern(Language::Java),
            pattern(Language::TypeScript),
            pattern(Language::CSharp),
        ];
        let rules = [explained(NO_TSX, "In TypeScript, a call.\n")];

        assert_eq!(
            unexplained_languages(&rules),
            Err("a has no TSX pattern, and its explanation does not name TSX".to_owned())
        );
    }

    #[test]
    fn a_boundary_rule_is_not_held_to_the_check_because_its_languages_are_no_list() {
        let rules = [RuleSpec {
            explain: "",
            ..no_layer_cycle::rule::RULE
        }];

        assert_eq!(unexplained_languages(&rules), Ok(()));
    }

    #[test]
    fn the_explanation_of_every_rule_of_the_registry_names_each_language_it_has_no_pattern_for() {
        assert_eq!(unexplained_languages(REGISTRY), Ok(()));
    }

    #[test]
    fn the_languages_of_a_pattern_rule_are_those_of_its_patterns_once_each_in_the_order_of_all() {
        const OUT_OF_ORDER: &[LanguagePattern] = &[
            pattern(Language::CSharp),
            pattern(Language::Rust),
            pattern(Language::CSharp),
        ];

        assert_eq!(
            explained(OUT_OF_ORDER, "").languages(),
            Some(vec![Language::Rust, Language::CSharp])
        );
        assert_eq!(no_layer_cycle::rule::RULE.languages(), None);
    }

    /// A rule with the slug `id`, in `pack` at `edition`, with the level `recommended`.
    fn rule_in(id: &'static str, pack: &'static str, edition: u32, recommended: Level) -> RuleSpec {
        RuleSpec {
            id,
            membership: Some(Membership {
                pack,
                edition,
                recommended,
                later_languages: &[],
            }),
            ..no_swallowed_error::rule::RULE
        }
    }

    /// `rule` with the later languages `later_languages`.
    fn with_languages(rule: RuleSpec, later_languages: &'static [LanguageEdition]) -> RuleSpec {
        let membership = rule.membership.expect("the rule is in a pack");
        RuleSpec {
            membership: Some(Membership {
                later_languages,
                ..membership
            }),
            ..rule
        }
    }

    const JAVA_AT_3: &[LanguageEdition] = &[LanguageEdition {
        language: Language::Java,
        edition: 3,
    }];

    #[test]
    fn an_edition_that_only_later_languages_join_keeps_the_check() {
        let rules = [
            with_languages(rule_in("a", "core", 1, Level::Required), JAVA_AT_3),
            with_languages(rule_in("b", "core", 2, Level::Required), JAVA_AT_3),
        ];

        assert_eq!(broken_by(&rules), Ok(()));
    }

    #[test]
    fn a_language_edition_after_a_gap_breaks_the_check() {
        let rules = [with_languages(
            rule_in("a", "core", 1, Level::Required),
            JAVA_AT_3,
        )];

        assert_eq!(
            broken_by(&rules),
            Err("core edition 2 holds 0 rules; each edition after the first holds one".to_owned())
        );
    }

    #[test]
    fn an_edition_that_holds_a_rule_and_a_later_language_breaks_the_check() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 2, Level::Required),
            rule_in("c", "core", 3, Level::Required),
            with_languages(rule_in("d", "core", 1, Level::Required), JAVA_AT_3),
        ];

        assert_eq!(
            broken_by(&rules),
            Err("core edition 3 holds 1 rules and 1 later languages; an edition after the first holds one rule, or only later languages".to_owned())
        );
    }

    #[test]
    fn a_language_that_joins_at_or_before_its_rule_breaks_the_check() {
        const JAVA_AT_1: &[LanguageEdition] = &[LanguageEdition {
            language: Language::Java,
            edition: 1,
        }];
        let rules = [with_languages(
            rule_in("a", "core", 1, Level::Required),
            JAVA_AT_1,
        )];

        assert_eq!(
            broken_by(&rules),
            Err("a has Java at edition 1, not after the rule's edition 1".to_owned())
        );
    }

    #[test]
    fn a_language_that_joins_one_rule_twice_breaks_the_check() {
        const TWICE: &[LanguageEdition] = &[
            LanguageEdition {
                language: Language::Java,
                edition: 2,
            },
            LanguageEdition {
                language: Language::Java,
                edition: 2,
            },
        ];
        let rules = [with_languages(
            rule_in("a", "core", 1, Level::Required),
            TWICE,
        )];

        assert_eq!(broken_by(&rules), Err("a has Java twice".to_owned()));
    }

    #[test]
    fn every_rule_of_the_registry_has_a_pack_an_edition_and_a_recommended_level() {
        assert_eq!(broken_by(REGISTRY), Ok(()));
    }

    #[test]
    fn every_pack_of_a_rule_is_a_pack_that_proctor_lists_and_each_listed_pack_has_a_rule() {
        for rule in REGISTRY {
            let pack = rule.membership.map(|membership| membership.pack);
            assert!(
                PACKS.iter().any(|spec| Some(spec.name) == pack),
                "{} is in the pack {pack:?}, which PACKS does not list",
                rule.id
            );
        }
        for spec in PACKS {
            assert!(spec.edition(REGISTRY) >= 1, "{} holds no rule", spec.name);
        }
    }

    #[test]
    fn the_edition_of_a_pack_is_the_newest_edition_of_its_rules() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 2, Level::Required),
            rule_in("c", "other", 5, Level::Required),
        ];
        let pack = |name| PackSpec {
            name,
            purpose: "",
            needs: "",
            found: Found::Fixed(""),
        };

        assert_eq!(pack("core").edition(&rules), 2);
        assert_eq!(pack("other").edition(&rules), 5);
        assert_eq!(pack("none").edition(&rules), 0);
    }

    #[test]
    fn the_registry_holds_the_rules_of_core_layers_database_http_domain_model_and_complexity_at_the_editions_and_levels_of_their_designs()
     {
        let facts: Vec<(&str, &str, u32, &str)> = REGISTRY
            .iter()
            .map(|rule| {
                let membership = rule.membership.expect("a registry rule is in a pack");
                (
                    rule.id,
                    membership.pack,
                    membership.edition,
                    membership.recommended.word(),
                )
            })
            .collect();

        assert_eq!(
            facts,
            [
                ("no-swallowed-error", "core", 1, "required"),
                ("no-sleep-to-wait", "core", 1, "flagged"),
                ("no-endless-loop", "core", 1, "flagged"),
                ("no-flag-argument", "core", 1, "flagged"),
                ("no-call-without-timeout", "core", 1, "required"),
                ("no-catch-all", "core", 2, "report-only"),
                ("no-wait-outside-loop", "core", 3, "required"),
                ("no-unsafe-double-checked-locking", "core", 4, "required"),
                ("no-interrupt-swallow", "core", 5, "required"),
                ("no-lock-without-finally-unlock", "core", 6, "required"),
                ("no-equals-without-hashcode", "core", 7, "required"),
                ("no-async-void", "core", 8, "required"),
                ("no-lock-on-public-object", "core", 9, "required"),
                ("no-throw-ex", "core", 10, "required"),
                ("no-throw-in-dispose-or-finalizer", "core", 11, "required"),
                ("no-object-wrapper-types", "core", 12, "required"),
                ("no-any-return-type", "core", 13, "required"),
                ("no-object-literal-assertion", "core", 14, "report-only"),
                ("no-unsafe-without-safety-comment", "core", 15, "required"),
                ("no-hardcoded-secret", "core", 16, "required"),
                ("no-return-null-collection", "core", 17, "required"),
                ("no-float-literal-equality", "core", 18, "flagged"),
                ("no-assertion-side-effects", "core", 19, "required"),
                ("no-undeclared-layer-import", "layers", 1, "required"),
                ("no-layer-cycle", "layers", 2, "required"),
                ("no-banned-package-import", "layers", 3, "required"),
                ("no-query-in-loop", "database", 1, "flagged"),
                ("no-sql-string-concatenation", "database", 2, "flagged"),
                (
                    "no-unbounded-variable-length-path",
                    "database",
                    3,
                    "flagged"
                ),
                ("no-stack-trace-in-response", "http", 1, "required"),
                (
                    "no-public-setter-on-value-equal-class",
                    "domain-model",
                    1,
                    "flagged"
                ),
                ("no-long-parameter-list", "complexity", 1, "flagged"),
                ("no-deep-nesting", "complexity", 2, "flagged"),
            ]
        );
    }

    #[test]
    fn a_rule_in_no_pack_breaks_the_check() {
        let rules = [RuleSpec {
            membership: None,
            ..no_swallowed_error::rule::RULE
        }];

        assert!(broken_by(&rules).is_err());
    }

    #[test]
    fn edition_0_breaks_the_check() {
        let rules = [rule_in("a", "core", 0, Level::Required)];

        assert!(broken_by(&rules).is_err());
    }

    #[test]
    fn a_recommended_level_of_report_only_keeps_the_check() {
        // C1 recommends `report-only` (docs/design/catch-all.md).
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 2, Level::ReportOnly),
        ];

        assert_eq!(broken_by(&rules), Ok(()));
    }

    #[test]
    fn a_gap_in_the_editions_of_a_pack_breaks_the_check() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 3, Level::Required),
        ];

        assert_eq!(
            broken_by(&rules),
            Err("core edition 2 holds 0 rules; each edition after the first holds one".to_owned())
        );
    }

    #[test]
    fn two_rules_in_one_edition_after_the_first_break_the_check() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 2, Level::Required),
            rule_in("c", "core", 2, Level::Flagged),
        ];

        assert_eq!(
            broken_by(&rules),
            Err("core edition 2 holds 2 rules; each edition after the first holds one".to_owned())
        );
    }

    #[test]
    fn editions_that_run_1_2_3_with_one_rule_each_after_the_first_keep_the_check() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "core", 1, Level::Flagged),
            rule_in("c", "core", 2, Level::Required),
            rule_in("d", "core", 3, Level::Flagged),
            rule_in("e", "layers", 1, Level::Flagged),
        ];

        assert_eq!(broken_by(&rules), Ok(()));
    }

    #[test]
    fn a_pack_named_like_a_rule_breaks_the_check() {
        let rules = [
            rule_in("a", "core", 1, Level::Required),
            rule_in("b", "a", 1, Level::Required),
        ];

        assert!(broken_by(&rules).is_err());
    }
}
