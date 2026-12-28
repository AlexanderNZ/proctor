//! `proctor explain <rule or pack>`: the long explanation of one rule, or the facts of one
//! pack (docs/design/check-engine.md, "Explaining a rule"; docs/design/packs.md).

use std::fmt::Write;

use crate::draft::{INNER_FOLDERS, OUTER_FOLDERS};
use crate::language::Language;
use crate::paths::{DEFAULT_TEST_PATHS, DROP_TEST_PATHS_KEY, TEST_PATHS_KEY};
use crate::rules::{LAYERS, Measure, PACKS, PackSpec, REGISTRY, RuleKind, RuleSpec, known};
use crate::thresholds::THRESHOLDS_KEY;

/// The words of a rule that is in no pack, as the line above its explanation.
const NO_PACK_LINE: &str = "always on, in no pack";

/// What `proctor explain` prints for `rule`: one line of the facts that the
/// registry holds (its pack, edition and recommended level, and the languages of a pattern
/// or a measure rule), for a measure rule a line with its default threshold, for a rule that
/// skips test code a line that says so and gives the default test paths, a blank line, and the
/// explanation. The explanation does not state those facts
/// itself. The `sarif` format uses this text as the help of the rule.
#[must_use]
pub fn text(rule: &RuleSpec) -> String {
    let line = rule.membership.map_or_else(
        || NO_PACK_LINE.to_owned(),
        |membership| format!("{}{}", membership.line(), languages_part(rule)),
    );
    let threshold = match rule.kind {
        RuleKind::Measure(measure) => format!("\n{}", threshold_line(rule, measure)),
        RuleKind::Pattern(_) | RuleKind::Boundary(_) | RuleKind::Allow => String::new(),
    };
    let test_code = if rule.skips_test_code {
        format!("\n{}", skips_test_code_line())
    } else {
        String::new()
    };
    format!("{line}{threshold}{test_code}\n\n{}", rule.explain)
}

/// The line of a measure rule under its facts line: its default threshold and the range of a
/// repository's own, from the registry, and the key that sets it (docs/design/size-limits.md,
/// "The `complexity` pack"). The explanation does not state the default in its prose.
fn threshold_line(rule: &RuleSpec, measure: Measure) -> String {
    format!(
        "threshold: {} by default, from {} to {}; a repository sets it with {THRESHOLDS_KEY}.{}",
        measure.default_threshold,
        Measure::LOWEST_THRESHOLD,
        measure.top_threshold(),
        rule.id
    )
}

/// The line of a rule that skips test code: where the test paths come from, and the default
/// list (docs/design/values-and-secrets.md, "Test code"). The explanation of the rule does not
/// copy the list.
fn skips_test_code_line() -> String {
    format!(
        "skips test code: the default test paths, with check.{TEST_PATHS_KEY} added and check.{DROP_TEST_PATHS_KEY} taken away; by default {}",
        DEFAULT_TEST_PATHS.join(", ")
    )
}

/// The part that ends the facts line of a pattern or a measure rule, in `proctor explain <rule>`
/// and in `proctor explain <pack>`: `; languages: ` and the languages of its patterns or its
/// count, with `, ` between them. It is empty for a rule of another kind, whose languages are
/// not a list in the registry (docs/design/language-rules.md, "The policy").
fn languages_part(rule: &RuleSpec) -> String {
    rule.languages().map_or_else(String::new, |languages| {
        let titles: Vec<&str> = languages.into_iter().map(Language::title).collect();
        format!("; languages: {}", titles.join(", "))
    })
}

/// What `proctor explain` prints for a pack: what it is for, what it needs and its
/// edition, then each of its rules with its code, slug, recommended level and
/// edition, and the languages of a pattern or a measure rule, in the order of the registry (docs/design/packs.md, "What a pack is"). The pack
/// `layers` ends with the folder names behind the naming mark of `proctor layers draft`
/// (docs/design/layers.md, "Two marks on an entry, and only two").
#[must_use]
pub fn pack_text(pack: &PackSpec) -> String {
    let mut text = format!(
        "{} (edition {}): {}\n  needs: {}\n\nrules:\n",
        pack.name,
        pack.edition(REGISTRY),
        pack.purpose,
        pack.needs
    );
    let members = REGISTRY.iter().filter_map(|rule| {
        let membership = rule.membership?;
        (membership.pack == pack.name).then_some((rule, membership))
    });
    for (rule, membership) in members {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            text,
            "  {} {}: recommended level {}, edition {}{}",
            rule.code,
            rule.id,
            membership.recommended.word(),
            membership.edition,
            languages_part(rule)
        );
    }
    if pack.name == LAYERS {
        text.push_str(&naming_mark_text());
    }
    text
}

/// The paragraph of `proctor explain layers` about the naming mark of `proctor layers draft`: the
/// fixed list of folder names, and how a name matches.
fn naming_mark_text() -> String {
    format!(
        "\nnaming mark of `proctor layers draft`:\n  \
         An entry of a may-import list gets the mark \"a layer named `X` doesn't usually import one named `Y`\" \
         when the folder of the importing layer is named one of:\n    {}\n  \
         and the folder of the imported layer is named one of:\n    {}\n  \
         A folder name must match a whole name, in any letter case. The mark asks a question: \
         the arrow stays in the list.\n",
        INNER_FOLDERS.join(", "),
        OUTER_FOLDERS.join(", ")
    )
}

/// The text of the rule or the pack that `name` names. Pack names and rule slugs
/// never clash (a test of the registry checks it).
///
/// # Errors
///
/// The message to print when `name` is neither a rule slug nor a pack name: it
/// names it and lists the known rules and the known packs.
pub fn explanation(name: &str) -> Result<String, String> {
    if let Some(rule) = known().find(|rule| rule.id == name) {
        return Ok(text(rule));
    }
    if let Some(pack) = PACKS.iter().find(|pack| pack.name == name) {
        return Ok(pack_text(pack));
    }
    let slugs: Vec<&str> = known().map(|rule| rule.id).collect();
    let packs: Vec<&str> = PACKS.iter().map(|pack| pack.name).collect();
    Err(format!(
        "no rule or pack is named `{name}`; the known rules are: {}; the known packs are: {}",
        slugs.join(", "),
        packs.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: no rule of the registry skips test code yet, so the line
    //! is proved with a rule that does (docs/design/values-and-secrets.md, § The work, ticket 1).

    use super::*;
    use crate::rules::no_swallowed_error;

    /// The line of a rule that skips test code, with the default list as the design gives it.
    const SKIPS_TEST_CODE_LINE: &str = "skips test code: the default test paths, with check.test-paths added and check.drop-test-paths taken away; by default **/test/**, **/tests/**, **/Test/**, **/Tests/**, **/__tests__/**, **/__mocks__/**, **/mocks/**, **/e2e/**, **/fixtures/**, **/__fixtures__/**, **/testdata/**, **/test-utils/**, **/*.test.*, **/*.spec.*, **/*.mock.*, **/*.fixture.*, **/testFixtures/**, **/integrationTest/**, **/src/it/**, **/*.*Tests/**, **/*.*Test/**, **/tests.rs, **/test.rs, **/*_test.rs, **/*_tests.rs, **/*.stories.*";

    #[test]
    fn a_rule_that_skips_test_code_prints_the_line_of_the_test_paths_under_the_pack_line() {
        let rule = RuleSpec {
            skips_test_code: true,
            ..no_swallowed_error::rule::RULE
        };

        let explained = text(&rule);

        let lines: Vec<&str> = explained.lines().take(3).collect();
        assert_eq!(
            lines,
            [
                "pack: core (edition 1); recommended level: required; languages: Rust, Java, TypeScript, TSX, C#",
                SKIPS_TEST_CODE_LINE,
                "",
            ]
        );
        assert!(explained.ends_with(rule.explain));
    }

    #[test]
    fn a_rule_that_reads_test_code_prints_no_line_of_the_test_paths() {
        let explained = text(&no_swallowed_error::rule::RULE);

        assert!(!explained.contains("skips test code"), "{explained}");
        assert_eq!(explained.lines().nth(1), Some(""));
    }
}
