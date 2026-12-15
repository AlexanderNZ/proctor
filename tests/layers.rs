//! Black-box tests of the layer map as configuration (docs/design/layers.md, "The layer map"
//! and the first table of "When the map is wrong"). `proctor check` reads the `[layers]` table
//! whenever it exists, and no rule uses it yet. The expected texts are written out by hand from
//! the design.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// A throwaway git repository whose `.proctor/config.toml` holds `config`.
fn repo_with(config: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    let output = Process::new("git")
        .args(["init", "--quiet"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "git init failed: {output:?}");
    dir.child(".proctor/config.toml").write_str(config).unwrap();
    dir
}

fn check_in(directory: &Path) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .arg("check")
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

/// Run `proctor check` on a repository with `config`: it must exit 2, and its message must
/// name the file and each of `fragments`. No message may tell the reader to switch a rule off.
fn assert_map_error(config: &str, fragments: &[&str]) {
    let repo = repo_with(config);

    let output = check_in(repo.path());

    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert_eq!(stdout(&output), "");
    assert!(message.contains(".proctor/config.toml"), "{message}");
    for fragment in fragments {
        assert!(message.contains(fragment), "{fragment:?} not in {message}");
    }
    // The text after the file path: the path of a temporary folder is random.
    let (_, text) = message.split_once("config.toml:").unwrap();
    for word in ["off", "disable", "turn", "switch", "[rules]"] {
        assert!(
            !text.contains(word),
            "the message must not mention {word:?}: {message}"
        );
    }
}

/// Two valid layers, `domain` and `web`, and then `extra` lines in the `domain` table.
fn two_layers_with_domain(extra: &str) -> String {
    format!(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n{extra}\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n"
    )
}

#[test]
fn a_valid_layer_map_with_every_form_of_may_import_and_an_except_exits_0() {
    let repo = repo_with(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nexcept = [\"src/domain/generated/**\"]\nmay-import = [\"shared\"]\n\n[layers.shared]\npaths = [\"src/shared/**\", \"src/shared.rs\"]\nmay-import = []\n\n[layers.root_2-a]\npaths = [\"src/*.rs\"]\nmay-import = \"any\"\n",
    );

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_layers_table_with_no_layer_is_not_an_error() {
    let repo = repo_with("[layers]\n");

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_layers_key_that_is_not_a_table_exits_2() {
    assert_map_error("layers = 1\n", &["`layers` must be a table"]);
}

#[test]
fn a_layer_that_is_not_a_table_exits_2_and_names_the_layer() {
    assert_map_error("[layers]\ndomain = 1\n", &["layers.domain"]);
}

#[test]
fn a_paths_glob_that_is_not_valid_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = [\"src/[\"]\nmay-import = []\n",
        &["layers.domain.paths", "src/["],
    );
}

#[test]
fn an_absolute_paths_glob_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = [\"/src/**\"]\nmay-import = []\n",
        &["layers.domain.paths", "/src/**"],
    );
}

#[test]
fn a_paths_glob_with_a_parent_folder_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = [\"src/../lib/**\"]\nmay-import = []\n",
        &["layers.domain.paths", "src/../lib/**"],
    );
}

#[test]
fn an_empty_paths_glob_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = [\"\"]\nmay-import = []\n",
        &["layers.domain.paths", "empty"],
    );
}

#[test]
fn an_except_glob_gets_the_same_checks_and_exits_2_naming_its_key() {
    for glob in ["src/[", "/src/**", "../x/**", ""] {
        assert_map_error(
            &format!(
                "[layers.domain]\npaths = [\"src/**\"]\nexcept = [{glob:?}]\nmay-import = []\n"
            ),
            &["layers.domain.except"],
        );
    }
}

#[test]
fn a_layer_with_no_paths_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\nmay-import = []\n",
        &["layers.domain.paths", "missing"],
    );
}

#[test]
fn a_layer_with_an_empty_paths_list_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = []\nmay-import = []\n",
        &["layers.domain.paths", "at least one glob"],
    );
}

#[test]
fn a_paths_value_that_is_not_a_list_of_text_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = \"src/**\"\nmay-import = []\n",
        &["layers.domain.paths", "list of globs"],
    );
    assert_map_error(
        "[layers.domain]\npaths = [1]\nmay-import = []\n",
        &["layers.domain.paths", "list of globs"],
    );
}

#[test]
fn a_layer_named_any_exits_2_and_names_the_layer() {
    assert_map_error(
        "[layers.any]\npaths = [\"src/**\"]\nmay-import = []\n",
        &["layers.any", "`any`"],
    );
}

#[test]
fn a_layer_name_with_a_character_besides_ascii_letters_digits_dash_and_underscore_exits_2() {
    for name in ["my layer", "web.api", "domaïn", "a/b", "a$b"] {
        assert_map_error(
            &format!("[layers.{name:?}]\npaths = [\"src/**\"]\nmay-import = []\n"),
            &[
                &format!("layers.{name}"),
                "ASCII letters, digits, `-` and `_`",
            ],
        );
    }
}

#[test]
fn an_empty_layer_name_exits_2() {
    assert_map_error(
        "[layers.\"\"]\npaths = [\"src/**\"]\nmay-import = []\n",
        &["ASCII letters, digits, `-` and `_`"],
    );
}

#[test]
fn a_may_import_entry_that_names_no_layer_exits_2_and_names_the_entry_and_the_layers() {
    assert_map_error(
        &two_layers_with_domain("").replace("[\"domain\"]", "[\"dmoain\"]"),
        &["layers.web.may-import", "`dmoain`", "domain, web"],
    );
}

#[test]
fn the_word_any_inside_a_may_import_list_exits_2_and_says_to_write_it_alone() {
    assert_map_error(
        &two_layers_with_domain("").replace("[\"domain\"]", "[\"any\"]"),
        &["layers.web.may-import", "`any`", "may-import = \"any\""],
    );
}

#[test]
fn a_layer_may_name_itself_in_its_may_import_list() {
    let repo = repo_with(&two_layers_with_domain("").replace("[\"domain\"]", "[\"web\"]"));

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_missing_may_import_exits_2_and_names_the_key() {
    assert_map_error(
        "[layers.domain]\npaths = [\"src/domain/**\"]\n",
        &["layers.domain.may-import", "missing"],
    );
}

#[test]
fn a_may_import_that_is_not_a_list_or_the_word_any_exits_2_and_names_the_key() {
    for value in ["\"domain\"", "1", "true", "[1]"] {
        assert_map_error(
            &format!("[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = {value}\n"),
            &["layers.domain.may-import", "\"any\""],
        );
    }
}

#[test]
fn an_unknown_key_in_a_layer_exits_2_and_names_it_and_the_keys_a_layer_holds() {
    assert_map_error(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nmay-imports = []\n",
        &[
            "layers.domain.may-imports",
            "unknown key",
            "`paths`, `except` and `may-import`",
        ],
    );
}

#[test]
fn banned_packages_is_an_unknown_key_until_the_rule_that_reads_it_exists() {
    assert_map_error(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nbanned-packages = [\"sqlx\"]\n",
        &["layers.domain.banned-packages", "unknown key"],
    );
}

#[test]
fn a_broken_layer_map_stops_check_even_when_no_rule_is_on_and_the_pack_is_not() {
    let config = format!(
        "[packs]\ncore = {{ level = \"report-only\", reviewed = 1 }}\n\n{}",
        "[layers.domain]\npaths = [\"src/domain/**\"]\n"
    );

    assert_map_error(&config, &["layers.domain.may-import"]);
}

#[test]
fn an_unknown_top_level_key_message_lists_the_layers_table_with_the_other_three() {
    let repo = repo_with("[surprise]\nkey = 1\n");

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains(
            "unknown top-level key `surprise`; the file holds `[[gate]]` tables and the `[rules]`, `[check]`, `[packs]` and `[layers]` tables"
        ),
        "{}",
        stderr(&output)
    );
}
