//! `proctor packs`: what the repository could switch on, and what it has switched on
//! (docs/design/packs.md, "`proctor packs`"). The command reads and never writes. It has one
//! wording, for a person and for an agent.

use std::path::Path;

use crate::check::Report;
use crate::config::{self, PackStanding};
use crate::finding::Level;

/// The last line of the output: who switches a pack on.
const CLOSING_LINE: &str = "A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.";

/// Run the command for the repository that holds `cwd`. It prints the same text for the same
/// repository, and exits 2 outside a git repository and over a `[packs]` or `[rules]` table
/// that `proctor check` refuses.
#[must_use]
pub fn run(cwd: &Path) -> Report {
    let Some(top_level) = config::top_level(cwd) else {
        return Report::failed(&config::NOT_A_REPOSITORY);
    };
    match config::pack_standings(&config::repository_file(&top_level)) {
        Ok(standings) => Report {
            stdout: render(&standings),
            stderr: String::new(),
            exit_code: 0,
        },
        Err(error) => Report::failed(&error),
    }
}

/// The text of the command: one block for each pack, a blank line after each, then the closing
/// line.
fn render(standings: &[PackStanding]) -> String {
    let mut text = String::new();
    for standing in standings {
        text.push_str(&block(standing));
        text.push('\n');
    }
    text.push_str(CLOSING_LINE);
    text.push('\n');
    text
}

/// The four lines of one pack.
fn block(standing: &PackStanding) -> String {
    let pack = standing.pack;
    format!(
        "{} (edition {}): {}\n  needs: {}\n  here: {}\n  found: {}\n",
        pack.name,
        standing.edition,
        pack.purpose,
        pack.needs,
        here(standing),
        pack.found
    )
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
        line.push_str("; on trial: ");
        line.push_str(&standing.on_trial.join(", "));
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
    use crate::rules::PackSpec;

    static PACK: PackSpec = PackSpec {
        name: "demo",
        purpose: "a demo pack",
        needs: "a table",
        found: "nothing found",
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
            on_trial: on_trial.to_vec(),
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
    fn each_pack_has_its_four_lines_and_the_found_line_comes_from_the_pack() {
        assert_eq!(
            block(&standing(None, &[], &[])),
            "demo (edition 2): a demo pack\n  needs: a table\n  here: off\n  found: nothing found\n"
        );
    }

    #[test]
    fn the_packs_are_separated_by_a_blank_line_and_the_closing_line_comes_last() {
        let text = render(&[standing(None, &[], &[]), standing(None, &[], &[])]);

        assert_eq!(
            text,
            format!(
                "{block}\n{block}\n{CLOSING_LINE}\n",
                block = "demo (edition 2): a demo pack\n  needs: a table\n  here: off\n  found: nothing found\n"
            )
        );
    }
}
