//! `proctor packs`: what the repository could switch on, and what it has switched on
//! (docs/design/packs.md, "`proctor packs`"). The command reads and never writes. It has one
//! wording, for a person and for an agent.

use std::path::Path;

use crate::check::{self, Report};
use crate::config::{self, PackStanding, Trial};
use crate::draft::{self, Summary};
use crate::finding::Level;
use crate::language::Language;
use crate::layers::Role;
use crate::rules::Found;

/// The last line of the output: who switches a pack on.
const CLOSING_LINE: &str = "A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.";

/// Run the command for the repository that holds `cwd`. It prints the same text for the same
/// repository, and exits 2 outside a git repository, over a `[packs]` or `[rules]` table that
/// `proctor check` refuses, and over what stops `proctor layers draft`: the `found` line of
/// `layers` counts checked files, so a bad `[check]` table stops it too. The `here` lines need
/// the checked files as well: a rule on trial whose languages have no checked file is not on
/// trial (docs/design/language-rules.md, "The policy").
#[must_use]
pub fn run(cwd: &Path) -> Report {
    let Some(top_level) = config::top_level(cwd) else {
        return Report::failed(&config::NOT_A_REPOSITORY);
    };
    let repository_file = config::repository_file(&top_level);
    let lines = match config::pack_lines(&repository_file) {
        Ok(lines) => lines,
        Err(error) => return Report::failed(&error),
    };
    let checked = match checked_languages(&top_level, &repository_file) {
        Ok(checked) => checked,
        Err(error) => return Report::failed(&error),
    };
    let standings = lines.standings(&checked);
    // The draft is counted once, and only when a pack counts it.
    let drafted = if counts_a_draft(&standings) {
        match draft::summary(&top_level) {
            Ok(summary) => summary,
            Err(error) => return Report::failed(&error),
        }
    } else {
        None
    };
    Report {
        stdout: render(&standings, drafted, &lines.roles),
        stderr: String::new(),
        exit_code: 0,
    }
}

/// The languages of the checked files of the repository at `top_level`, as `proctor check`
/// finds them: the files that git would commit, less those that `check.exclude` in
/// `repository_file` names.
fn checked_languages(top_level: &Path, repository_file: &Path) -> Result<Vec<Language>, String> {
    let exclude = config::check_exclude(repository_file).map_err(|error| error.to_string())?;
    let files = check::committable_files(top_level).map_err(|error| error.to_string())?;
    Ok(check::languages_of(
        check::checked_files(&files, &exclude).map(|(_, language)| language),
    ))
}

/// True when a pack's `found` line counts what a draft finds.
fn counts_a_draft(standings: &[PackStanding]) -> bool {
    standings
        .iter()
        .any(|standing| standing.pack.found == Found::LayersDraft)
}

/// The text of the command: one block for each pack, a blank line after each, then the closing
/// line. `drafted` is what a draft finds, for a pack whose `found` line counts it, and `roles`
/// are the layers that have a role, for a pack whose `found` line names them.
fn render(
    standings: &[PackStanding],
    drafted: Option<Summary>,
    roles: &[(String, Role)],
) -> String {
    let mut text = String::new();
    for standing in standings {
        text.push_str(&block(standing, drafted, roles));
        text.push('\n');
    }
    text.push_str(CLOSING_LINE);
    text.push('\n');
    text
}

/// The four lines of one pack.
fn block(standing: &PackStanding, drafted: Option<Summary>, roles: &[(String, Role)]) -> String {
    let pack = standing.pack;
    format!(
        "{} (edition {}): {}\n  needs: {}\n  here: {}\n  found: {}\n",
        pack.name,
        standing.edition,
        pack.purpose,
        pack.needs,
        here(standing),
        found(pack.found, drafted, roles)
    )
}

/// The `found` line of a pack, after `found: `.
fn found(found: Found, drafted: Option<Summary>, roles: &[(String, Role)]) -> String {
    match (found, drafted) {
        (Found::Fixed(text), _) => text.to_owned(),
        (Found::LayersWithRole(role), _) => layers_with_role(role, roles),
        (Found::LayersDraft, None) => "nothing found".to_owned(),
        (Found::LayersDraft, Some(summary)) => format!(
            "{} Rust, TypeScript and Java {}; a draft has {} {}; {} {} on a cycle today. See `proctor layers draft`",
            summary.files,
            if summary.files == 1 { "file" } else { "files" },
            summary.layers,
            if summary.layers == 1 {
                "layer"
            } else {
                "layers"
            },
            summary.arrows_on_a_cycle,
            if summary.arrows_on_a_cycle == 1 {
                "arrow"
            } else {
                "arrows"
            },
        ),
    }
}

/// The `found` line of a pack that names the layers that have `role`, in the order of `roles`,
/// which [`crate::layers::roles`] gives in the order of their names: `the domain is layer
/// domain`, `the domain is layers billing-domain, orders-domain`, or `nothing found`
/// (docs/design/layer-keyed-rules.md, "M1's pack").
fn layers_with_role(role: Role, roles: &[(String, Role)]) -> String {
    let names: Vec<&str> = roles
        .iter()
        .filter(|(_, layer_role)| *layer_role == role)
        .map(|(name, _)| name.as_str())
        .collect();
    match names.as_slice() {
        [] => "nothing found".to_owned(),
        [one] => format!("the {} is layer {one}", role.word()),
        many => format!("the {} is layers {}", role.word(), many.join(", ")),
    }
}

/// One entry of the trial part of a `here` line: the slug, with the language in brackets when
/// only one language of the rule is on trial (docs/design/java-imports.md, "The trial").
fn trial_text(trial: &Trial) -> String {
    match trial.language {
        None => trial.rule.to_owned(),
        Some(language) => format!("{} ({})", trial.rule, language.title()),
    }
}

/// The `here` line of a pack: `off`, or the level and `reviewed` of its `[packs]` line, then
/// the rules on trial, then the rules that `[rules]` names. `reviewed` is the number that
/// the file has, also when it is ahead of the edition of this proctor.
fn here(standing: &PackStanding) -> String {
    let mut line = match standing.switch {
        None => config::OFF.to_owned(),
        Some((level, reviewed)) => format!("on, level {}, reviewed {reviewed}", level.word()),
    };
    if !standing.on_trial.is_empty() {
        let on_trial: Vec<String> = standing.on_trial.iter().map(trial_text).collect();
        line.push_str("; on trial: ");
        line.push_str(&on_trial.join(", "));
    }
    if !standing.named.is_empty() {
        let named: Vec<String> = standing
            .named
            .iter()
            .map(|(slug, level)| format!("{slug} ({})", level.map_or(config::OFF, Level::word)))
            .collect();
        line.push_str("; named in [rules]: ");
        line.push_str(&named.join(", "));
    }
    line
}

#[cfg(test)]
mod tests {
    //! Unit tests of pure functions: no real pack has a rule on trial yet, so these hand the
    //! text a standing that the binary cannot produce (docs/design/packs.md, "How we'll know it
    //! works", test 9).

    use super::*;
    use crate::config::PackSwitch;
    use crate::rules::{LanguageEdition, Membership, PackSpec, RuleSpec};

    static PACK: PackSpec = PackSpec {
        name: "demo",
        purpose: "a demo pack",
        needs: "a table",
        found: Found::Fixed("nothing found"),
    };

    fn standing(
        switch: Option<(Level, u32)>,
        on_trial: &[&'static str],
        named: &[(&'static str, Option<Level>)],
    ) -> PackStanding {
        PackStanding {
            pack: &PACK,
            edition: 2,
            switch,
            on_trial: on_trial
                .iter()
                .map(|&rule| Trial {
                    rule,
                    language: None,
                })
                .collect(),
            named: named.to_vec(),
        }
    }

    #[test]
    fn here_lists_the_rules_on_trial_after_the_line_and_before_the_named_rules() {
        let line = here(&standing(
            Some((Level::Required, 1)),
            &["alpha", "beta"],
            &[("gamma", Some(Level::Flagged)), ("delta", None)],
        ));

        assert_eq!(
            line,
            "on, level required, reviewed 1; on trial: alpha, beta; named in [rules]: gamma (flagged), delta (off)"
        );
    }

    #[test]
    fn here_has_no_trial_part_when_no_rule_is_on_trial() {
        assert_eq!(
            here(&standing(Some((Level::ReportOnly, 2)), &[], &[])),
            "on, level report-only, reviewed 2"
        );
        assert_eq!(here(&standing(None, &[], &[])), "off");
    }

    #[test]
    fn the_layers_found_line_counts_with_the_singular_for_one_and_the_plural_for_the_rest() {
        let found = |files, layers, arrows_on_a_cycle| {
            found(
                Found::LayersDraft,
                Some(Summary {
                    files,
                    layers,
                    arrows_on_a_cycle,
                }),
                &[],
            )
        };

        assert_eq!(
            found(1, 1, 1),
            "1 Rust, TypeScript and Java file; a draft has 1 layer; 1 arrow on a cycle today. See `proctor layers draft`"
        );
        assert_eq!(
            found(143, 5, 0),
            "143 Rust, TypeScript and Java files; a draft has 5 layers; 0 arrows on a cycle today. See `proctor layers draft`"
        );
        assert_eq!(
            found(2, 2, 2),
            "2 Rust, TypeScript and Java files; a draft has 2 layers; 2 arrows on a cycle today. See `proctor layers draft`"
        );
        assert_eq!(super::found(Found::LayersDraft, None, &[]), "nothing found");
        assert_eq!(super::found(Found::Fixed("fixed"), None, &[]), "fixed");
    }

    #[test]
    fn each_pack_has_its_four_lines_and_the_found_line_comes_from_the_pack() {
        assert_eq!(
            block(&standing(None, &[], &[]), None, &[]),
            "demo (edition 2): a demo pack\n  needs: a table\n  here: off\n  found: nothing found\n"
        );
    }

    #[test]
    fn the_packs_are_separated_by_a_blank_line_and_the_closing_line_comes_last() {
        let text = render(
            &[standing(None, &[], &[]), standing(None, &[], &[])],
            None,
            &[],
        );

        assert_eq!(
            text,
            format!(
                "{block}\n{block}\n{CLOSING_LINE}\n",
                block = "demo (edition 2): a demo pack\n  needs: a table\n  here: off\n  found: nothing found\n"
            )
        );
    }

    /// The standing of `pack`, off, with nothing on trial or named.
    fn standing_of(pack: &'static PackSpec) -> PackStanding {
        PackStanding {
            pack,
            edition: 1,
            switch: None,
            on_trial: Vec::new(),
            named: Vec::new(),
        }
    }

    static DRAFT_PACK: PackSpec = PackSpec {
        name: "drafting",
        purpose: "a demo pack that counts a draft",
        needs: "a table",
        found: Found::LayersDraft,
    };

    // Every registry today holds a pack that counts a draft, so the binary cannot show a run
    // with none (the CI mutants job of PR #69 found `==` to `!=` alive here).
    #[test]
    fn a_draft_is_counted_only_when_a_pack_counts_one() {
        assert!(!counts_a_draft(&[standing_of(&PACK)]));
        assert!(counts_a_draft(&[
            standing_of(&PACK),
            standing_of(&DRAFT_PACK)
        ]));
        assert!(!counts_a_draft(&[]));
    }

    /// A registry as docs/design/java-imports.md, "The trial" has it: `layers` has L1 at
    /// edition 1, L2 at 2 and L3 at 3, and Java joins L1 and L2 at edition 4.
    fn java_registry() -> Vec<RuleSpec> {
        static JAVA_AT_4: &[LanguageEdition] = &[LanguageEdition {
            language: Language::Java,
            edition: 4,
        }];
        let rule = |id, edition, later_languages| RuleSpec {
            id,
            membership: Some(Membership {
                pack: "layers",
                edition,
                recommended: Level::Required,
                later_languages,
            }),
            ..crate::rules::no_swallowed_error::rule::RULE
        };
        vec![
            rule("no-undeclared-layer-import", 1, JAVA_AT_4),
            rule("no-layer-cycle", 2, JAVA_AT_4),
            rule("no-banned-package-import", 3, &[]),
        ]
    }

    static LAYERS_PACKS: &[PackSpec] = &[PackSpec {
        name: "layers",
        purpose: "a demo pack",
        needs: "a table",
        found: Found::Fixed("nothing found"),
    }];

    #[test]
    fn here_names_the_language_on_trial_in_brackets_after_each_rule() {
        let switches = [PackSwitch {
            pack: &LAYERS_PACKS[0],
            level: Level::Required,
            reviewed: 3,
        }];

        let standings = config::standings(
            LAYERS_PACKS,
            &java_registry(),
            &[],
            &switches,
            Language::ALL,
        );

        assert_eq!(
            here(&standings[0]),
            "on, level required, reviewed 3; on trial: no-undeclared-layer-import (Java), no-layer-cycle (Java)"
        );
    }
}
