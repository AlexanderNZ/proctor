//! Black-box tests of `proctor packs` (docs/design/packs.md, "`proctor packs`"). The expected
//! text of each test is written out by hand from the design, not read from the code.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// The block of `core`, up to its `here` line. The `found` line and the closing line follow.
const CORE_HEAD: &str = "core (edition 2): any code in a supported language\n  needs: nothing\n";

/// The `found` line of `core`, the block of `layers` when it is off, and the closing line of the
/// output, as the designs give them (docs/design/layers.md, "The `layers` pack").
const CORE_TAIL: &str = "  found: nothing to set up\n\nlayers (edition 3): a repository that names its layers\n  needs: [layers]\n  here: off\n  found: not counted yet\n\nA maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.\n";

/// The whole output of `proctor packs` when the `here` line of `core` is `here`.
fn core_output(here: &str) -> String {
    format!("{CORE_HEAD}  here: {here}\n{CORE_TAIL}")
}

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
}

impl Repo {
    /// An empty repository with no `.proctor/`.
    fn new() -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        repo
    }

    /// A repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self::new();
        repo.dir
            .child(".proctor/config.toml")
            .write_str(config)
            .unwrap();
        repo
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn git(&self, args: &[&str]) {
        let output = Process::new("git")
            .args(args)
            .current_dir(self.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} failed: {output:?}");
    }

    fn packs_in(&self, directory: &str) -> Output {
        run_in(&self.path().join(directory), "packs")
    }

    fn packs(&self) -> Output {
        self.packs_in("")
    }

    fn check(&self) -> Output {
        run_in(self.path(), "check")
    }
}

/// Run `proctor <command>` in `directory`, with a state folder inside it that no run needs.
fn run_in(directory: &Path, command: &str) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .arg(command)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env_remove("CLICOLOR_FORCE")
        .env("XDG_STATE_HOME", directory.join("no-state-here"))
        .current_dir(directory)
        .output()
        .unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// The output of `proctor packs` in a repository with `config`: exit 0, nothing on stderr.
fn packs_with(config: &str) -> String {
    let output = Repo::with_config(config).packs();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    stdout(&output)
}

#[test]
fn core_is_off_in_a_repository_with_no_proctor_folder() {
    let repo = Repo::new();

    let output = repo.packs();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(stdout(&output), core_output("off"));
}

#[test]
fn core_is_off_with_a_proctor_folder_that_has_no_configuration_file() {
    let repo = Repo::new();
    fs::create_dir(repo.path().join(".proctor")).unwrap();

    let output = repo.packs();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), core_output("off"));
}

#[test]
fn the_output_is_exactly_the_text_of_the_design() {
    let expected = "\
core (edition 2): any code in a supported language
  needs: nothing
  here: on, level required, reviewed 1; on trial: no-catch-all
  found: nothing to set up

layers (edition 3): a repository that names its layers
  needs: [layers]
  here: off
  found: not counted yet

A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.
";

    assert_eq!(
        packs_with("[packs]\ncore = { level = \"required\", reviewed = 1 }\n"),
        expected
    );
}

#[test]
fn the_layers_block_comes_after_core_with_its_here_line_and_the_fixed_found_line() {
    let expected = "\
core (edition 2): any code in a supported language
  needs: nothing
  here: off
  found: nothing to set up

layers (edition 3): a repository that names its layers
  needs: [layers]
  here: on, level flagged, reviewed 1; on trial: no-layer-cycle, no-banned-package-import
  found: not counted yet

A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.
";

    assert_eq!(
        packs_with("[packs]\nlayers = { level = \"flagged\", reviewed = 1 }\n"),
        expected
    );
}

#[test]
fn here_gives_the_level_of_the_pack_at_each_level() {
    for level in ["required", "flagged", "report-only"] {
        let config = format!("[packs]\ncore = {{ level = \"{level}\", reviewed = 2 }}\n");

        assert_eq!(
            packs_with(&config),
            core_output(&format!("on, level {level}, reviewed 2")),
            "{level}"
        );
    }
}

#[test]
fn a_configuration_with_other_tables_and_no_packs_table_leaves_core_off() {
    let config = "[check]\nexclude = [\"vendor/**\"]\n";

    assert_eq!(packs_with(config), core_output("off"));
}

#[test]
fn a_rule_named_in_rules_follows_the_level_of_a_pack_that_is_on() {
    let config = "[packs]\ncore = { level = \"required\", reviewed = 2 }\n\n[rules]\nno-endless-loop = \"required\"\n";

    assert_eq!(
        packs_with(config),
        core_output("on, level required, reviewed 2; named in [rules]: no-endless-loop (required)")
    );
}

#[test]
fn rules_named_for_a_pack_that_is_off_are_listed_so_it_does_not_read_as_nothing() {
    let config = "[rules]\nno-swallowed-error = \"required\"\n";

    assert_eq!(
        packs_with(config),
        core_output("off; named in [rules]: no-swallowed-error (required)")
    );
}

#[test]
fn several_named_rules_are_in_the_order_of_the_registry_with_the_level_each_line_gives() {
    // The registry order is R1, F7, R7a, F2, R7b, not the order of the file or of the alphabet.
    let config = "[rules]\nno-call-without-timeout = \"flagged\"\nno-flag-argument = \"report-only\"\nno-sleep-to-wait = \"off\"\nno-swallowed-error = \"required\"\n";

    assert_eq!(
        packs_with(config),
        core_output(
            "off; named in [rules]: no-swallowed-error (required), no-sleep-to-wait (off), no-flag-argument (report-only), no-call-without-timeout (flagged)"
        )
    );
}

#[test]
fn a_reviewed_ahead_of_this_proctor_is_printed_as_the_file_has_it() {
    let config = "[packs]\ncore = { level = \"flagged\", reviewed = 7 }\n";

    let output = Repo::with_config(config).packs();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        core_output("on, level flagged, reviewed 7")
    );
    // The command has one output: the note of `check` about this goes to no stream here.
    assert_eq!(stderr(&output), "");
}

#[test]
fn the_output_is_the_same_in_a_subfolder() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 2 }\n");
    fs::create_dir_all(repo.path().join("src/deep")).unwrap();

    let output = repo.packs_in("src/deep");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        core_output("on, level required, reviewed 2")
    );
}

#[test]
fn the_output_is_the_same_with_and_without_a_proctor_folder_apart_from_here() {
    let without = stdout(&Repo::new().packs());
    let with = packs_with("[packs]\ncore = { level = \"required\", reviewed = 1 }\n");

    let lines_without_here = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("here:"))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(lines_without_here(&without), lines_without_here(&with));
    assert_ne!(without, with);
}

/// Every file under `root` with its bytes, sorted by path, and every folder as an empty entry.
fn snapshot(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    fn walk(directory: &Path, found: &mut Vec<(PathBuf, Option<Vec<u8>>)>) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|name| name == ".git") {
                continue;
            }
            if path.is_dir() {
                found.push((path.clone(), None));
                walk(&path, found);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.push((path, Some(bytes)));
            }
        }
    }
    let mut found = Vec::new();
    walk(root, &mut found);
    found.sort();
    found
}

#[test]
fn run_twice_it_prints_the_same_bytes_and_creates_or_changes_no_file() {
    for config in [
        None,
        Some(
            "[packs]\ncore = { level = \"required\", reviewed = 1 }\n[rules]\nno-endless-loop = \"flagged\"\n",
        ),
    ] {
        let repo = match config {
            Some(text) => Repo::with_config(text),
            None => Repo::new(),
        };
        let before = snapshot(repo.path());
        let had_folder = repo.path().join(".proctor").exists();

        let first = repo.packs();
        let second = repo.packs();

        assert_eq!(first.stdout, second.stdout);
        assert_eq!(first.status.code(), Some(0));
        assert_eq!(snapshot(repo.path()), before);
        assert_eq!(repo.path().join(".proctor").exists(), had_folder);
        // The state folder is not made either.
        assert!(!repo.path().join("no-state-here").exists());
    }
}

#[test]
fn outside_a_git_repository_it_exits_2_as_check_does() {
    let directory = TempDir::new().unwrap();

    let packs = run_in(directory.path(), "packs");
    let check = run_in(directory.path(), "check");

    assert_eq!(packs.status.code(), Some(2));
    assert_eq!(stdout(&packs), "");
    assert_eq!(stderr(&packs), stderr(&check));
    assert!(stderr(&packs).contains("git repository"));
}

/// The `[packs]` or `[rules]` table that `proctor check` refuses: `proctor packs` exits 2 with the
/// same error, and prints nothing on stdout.
fn assert_stops_with_the_error_of_check(config: &str) {
    let repo = Repo::with_config(config);

    let packs = repo.packs();
    let check = repo.check();

    assert_eq!(check.status.code(), Some(2), "{config}");
    assert_eq!(packs.status.code(), Some(2), "{config}: {}", stderr(&packs));
    assert_eq!(stdout(&packs), "");
    assert_eq!(stderr(&packs), stderr(&check), "{config}");
    assert!(stderr(&packs).contains("config.toml"), "{}", stderr(&packs));
}

#[test]
fn a_packs_table_that_check_refuses_stops_it_with_the_error_of_check() {
    for config in [
        "[packs]\nnope = { level = \"required\", reviewed = 1 }\n",
        "[packs]\ncore = { level = \"off\", reviewed = 1 }\n",
        "[packs]\ncore = { level = \"required\" }\n",
        "[packs]\ncore = { reviewed = 1 }\n",
        "[packs]\ncore = { level = \"required\", reviewed = 0 }\n",
        "[packs]\ncore = { level = \"required\", reviewed = 1, extra = 2 }\n",
        "[packs]\ncore = \"required\"\n",
        "packs = 3\n",
    ] {
        assert_stops_with_the_error_of_check(config);
    }
}

#[test]
fn a_rules_table_that_check_refuses_stops_it_with_the_error_of_check() {
    for config in [
        "[rules]\nno-such-rule = \"required\"\n",
        "[rules]\nno-endless-loop = \"loud\"\n",
        "rules = 3\n",
    ] {
        assert_stops_with_the_error_of_check(config);
    }
}

#[test]
fn a_file_that_is_not_toml_stops_it_with_the_error_of_check() {
    assert_stops_with_the_error_of_check("[packs\ncore = 1\n");
}

#[test]
fn a_configuration_file_that_cannot_be_read_stops_it() {
    let repo = Repo::new();
    // A folder in the place of the file cannot be read as text.
    fs::create_dir_all(repo.path().join(".proctor/config.toml")).unwrap();

    let output = repo.packs();

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("config.toml"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_unknown_top_level_key_does_not_stop_it_though_check_refuses_it() {
    let repo = Repo::with_config(
        "[surprise]\nkey = 1\n\n[packs]\ncore = { level = \"flagged\", reviewed = 2 }\n",
    );

    let packs = repo.packs();

    assert_eq!(repo.check().status.code(), Some(2));
    assert_eq!(packs.status.code(), Some(0), "{}", stderr(&packs));
    assert_eq!(stdout(&packs), core_output("on, level flagged, reviewed 2"));
}

#[test]
fn a_bad_check_table_does_not_stop_it_though_check_refuses_it() {
    let rules = "[rules]\nno-endless-loop = \"flagged\"\n";
    for config in [
        format!("{rules}\n[check]\nexlude = [\"x\"]\n"),
        format!("{rules}\n[check]\nexclude = \"not a list\"\n"),
        format!("{rules}\n[check]\nexclude = [\"[\"]\n"),
        format!("check = 3\n\n{rules}"),
    ] {
        let repo = Repo::with_config(&config);

        let packs = repo.packs();

        assert_eq!(repo.check().status.code(), Some(2), "{config}");
        assert_eq!(packs.status.code(), Some(0), "{config}: {}", stderr(&packs));
        assert_eq!(
            stdout(&packs),
            core_output("off; named in [rules]: no-endless-loop (flagged)"),
            "{config}"
        );
    }
}

#[test]
fn a_gate_table_does_not_stop_it() {
    let config = "[[gate]]\nid = \"x\"\n\n[packs]\ncore = { level = \"required\", reviewed = 2 }\n";

    assert_eq!(
        packs_with(config),
        core_output("on, level required, reviewed 2")
    );
}

#[test]
fn the_help_of_the_command_says_that_it_never_writes() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["packs", "--help"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains("never writes"),
        "{}",
        stdout(&output)
    );
}
