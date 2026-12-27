//! Black-box tests of the layer map as configuration (docs/design/layers.md, "The layer map"
//! and the two tables of "When the map is wrong" that the map itself needs). `proctor check` reads
//! the `[layers]` table whenever it exists, also when no rule uses it. The expected texts are
//! written out by hand from the design.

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

/// Write each file of `paths` in `repo`, empty. A file that git does not ignore is one that git
/// would commit, with no `git add`.
fn write_files(repo: &TempDir, paths: &[&str]) {
    for path in paths {
        repo.child(path).write_str("").unwrap();
    }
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
    assert_map_error_with_files(config, &[], fragments);
}

/// [`assert_map_error`] in a repository that holds the empty files `files`.
fn assert_map_error_with_files(config: &str, files: &[&str], fragments: &[&str]) {
    let repo = repo_with(config);
    write_files(&repo, files);

    let output = check_in(repo.path());

    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert_eq!(stdout(&output), "");
    // proctor prints the native path of the file: `\` between folders on Windows.
    let config_file = Path::new(".proctor").join("config.toml");
    assert!(
        message.contains(&config_file.display().to_string()),
        "{message}"
    );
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
        "[layers.domain]\npaths = [\"src/domain/**\"]\nexcept = [\"src/domain/generated/**\"]\nmay-import = [\"shared\"]\n\n[layers.shared]\npaths = [\"src/shared/**\", \"src/shared.rs\"]\nmay-import = []\n\n[layers.root_2-a]\npaths = [\"src/main.rs\"]\nmay-import = \"any\"\n",
    );
    write_files(
        &repo,
        &[
            "src/domain/a.rs",
            "src/domain/generated/g.rs",
            "src/shared/s.rs",
            "src/shared.rs",
            "src/main.rs",
        ],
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
    write_files(&repo, &["src/domain/a.rs", "src/web/w.rs"]);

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
            "`paths`, `except`, `may-import`, `banned-packages` and `role`",
        ],
    );
}

#[test]
fn a_layer_with_the_role_domain_is_a_valid_map_and_exits_0_when_no_rule_reads_it() {
    let repo = repo_with(
        "[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"model\"]\n",
    );
    write_files(&repo, &["src/model/a.rs", "src/web/b.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_role_that_is_not_a_word_proctor_knows_exits_2_and_names_the_key_and_the_roles() {
    for value in ["domian", "", "web"] {
        assert_map_error(
            &two_layers_with_domain(&format!("role = {value:?}\n")),
            &[
                "layers.domain.role",
                &format!("{value:?} is not a role"),
                "the roles are \"domain\"",
            ],
        );
    }
}

#[test]
fn a_role_that_is_not_text_exits_2_and_names_the_key_and_the_roles() {
    for value in ["1", "true", "[\"domain\"]", "{ name = \"domain\" }"] {
        assert_map_error(
            &two_layers_with_domain(&format!("role = {value}\n")),
            &[
                "layers.domain.role",
                "must be text",
                "the roles are \"domain\"",
            ],
        );
    }
}

#[test]
fn a_layer_with_a_banned_packages_list_is_a_valid_map_and_exits_0_when_no_rule_reads_it() {
    let repo = repo_with(&two_layers_with_domain(
        "banned-packages = [\"sqlx\", \"org.springframework\"]\n",
    ));
    write_files(&repo, &["src/domain/a.rs", "src/web/b.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_banned_packages_value_that_is_not_a_list_of_text_exits_2_and_names_the_key() {
    for value in ["\"sqlx\"", "[1, 2]", "[\"sqlx\", 3]", "{ a = 1 }"] {
        assert_map_error(
            &two_layers_with_domain(&format!("banned-packages = {value}\n")),
            &[
                "layers.domain.banned-packages",
                "must be a list of package names, each one text",
            ],
        );
    }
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

// The rows of "The map itself" that need the list of files git would commit.

/// A layer `domain` over `paths`, with no other key but `may-import`.
fn domain_over(paths: &str) -> String {
    format!("[layers.domain]\npaths = [{paths}]\nmay-import = []\n")
}

/// Two layers, `a` and `b`, each over its own folder and then over `shared` as well.
fn two_layers_over(a: &str, b: &str) -> String {
    format!(
        "[layers.a]\npaths = [{a}]\nmay-import = \"any\"\n\n[layers.b]\npaths = [{b}]\nmay-import = \"any\"\n"
    )
}

#[test]
fn a_paths_glob_that_matches_no_file_exits_2_and_names_the_glob_and_the_key() {
    assert_map_error_with_files(
        &domain_over("\"src/damain/**\""),
        &["src/domain/a.rs"],
        &[
            "layers.domain.paths",
            "src/damain/**",
            "matches no source file",
        ],
    );
}

#[test]
fn one_dead_glob_among_live_ones_exits_2_and_names_the_dead_glob() {
    assert_map_error_with_files(
        &domain_over("\"src/domain/**\", \"src/http/**\""),
        &["src/domain/a.rs"],
        &["layers.domain.paths", "src/http/**"],
    );
}

#[test]
fn a_layer_of_only_markdown_exits_2() {
    assert_map_error_with_files(
        &domain_over("\"docs/**\""),
        &["docs/guide.md", "docs/notes.txt", "docs/data.json"],
        &["layers.domain.paths", "docs/**", "matches no source file"],
    );
}

#[test]
fn a_source_file_is_one_in_a_supported_language_or_in_javascript() {
    for extension in [
        "rs", "java", "ts", "mts", "cts", "tsx", "cs", "js", "jsx", "mjs", "cjs",
    ] {
        let repo = repo_with(&domain_over("\"src/**\""));
        write_files(&repo, &[&format!("src/a.{extension}")]);

        let output = check_in(repo.path());

        assert_eq!(
            output.status.code(),
            Some(0),
            ".{extension}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_file_of_another_kind_is_not_a_source_file() {
    for name in ["a.md", "a.json", "a.txt", "a.py", "rs", "Makefile"] {
        let repo = repo_with(&domain_over("\"src/**\""));
        write_files(&repo, &[&format!("src/{name}")]);

        let output = check_in(repo.path());

        assert_eq!(output.status.code(), Some(2), "{name}: {}", stderr(&output));
    }
}

#[test]
fn a_layer_for_a_folder_that_check_exclude_skips_passes() {
    let repo = repo_with(&format!(
        "[check]\nexclude = [\"src/generated/**\"]\n\n{}",
        domain_over("\"src/generated/**\"")
    ));
    write_files(&repo, &["src/generated/g.rs", "src/generated/g.ts"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_file_that_gitignore_hides_is_not_a_file_git_would_commit() {
    let repo = repo_with(&domain_over("\"src/domain/**\""));
    repo.child(".gitignore").write_str("src/domain/\n").unwrap();
    write_files(&repo, &["src/domain/a.rs"]);

    let output = check_in(repo.path());

    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("layers.domain.paths"), "{message}");
}

#[test]
fn a_file_that_is_added_and_then_deleted_is_not_a_file_git_would_commit() {
    let repo = repo_with(&domain_over("\"src/domain/**\""));
    write_files(&repo, &["src/domain/a.rs"]);
    let output = Process::new("git")
        .args(["add", "src/domain/a.rs"])
        .current_dir(repo.path())
        .output()
        .unwrap();
    assert!(output.status.success(), "git add failed: {output:?}");
    std::fs::remove_file(repo.path().join("src/domain/a.rs")).unwrap();

    let output = check_in(repo.path());

    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("layers.domain.paths"), "{message}");
}

#[test]
fn an_except_glob_that_takes_no_file_out_exits_2_and_names_the_glob_and_the_key() {
    // The typo `domian` matches nothing at all.
    assert_map_error_with_files(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nexcept = [\"src/domian/gen/**\"]\nmay-import = []\n",
        &["src/domain/a.rs"],
        &["layers.domain.except", "src/domian/gen/**"],
    );
}

#[test]
fn an_except_glob_that_matches_only_files_outside_its_layer_exits_2() {
    assert_map_error_with_files(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nexcept = [\"src/web/**\"]\nmay-import = []\n",
        &["src/domain/a.rs", "src/web/w.rs"],
        &["layers.domain.except", "src/web/**"],
    );
}

#[test]
fn an_except_glob_may_take_out_a_file_that_proctor_does_not_read() {
    let repo = repo_with(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nexcept = [\"src/domain/*.md\"]\nmay-import = []\n",
    );
    write_files(&repo, &["src/domain/a.rs", "src/domain/notes.md"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_file_in_two_layers_exits_2_and_names_the_file_and_both_layers() {
    assert_map_error_with_files(
        &two_layers_over(
            "\"src/a/**\", \"src/shared.rs\"",
            "\"src/b/**\", \"src/*.rs\"",
        ),
        &["src/a/x.rs", "src/b/y.rs", "src/shared.rs"],
        &["src/shared.rs", "`a`", "`b`", "two layers"],
    );
}

#[test]
fn a_file_in_two_layers_is_named_first_by_path_whatever_the_order_of_the_layers() {
    let config = two_layers_over("\"src/**\"", "\"src/**\"");
    let repo = repo_with(&config);
    write_files(&repo, &["src/z.rs", "src/m.rs", "src/q.rs"]);

    let output = check_in(repo.path());

    let message = stderr(&output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert!(message.contains("src/m.rs"), "{message}");
    assert!(!message.contains("src/z.rs"), "{message}");
}

#[test]
fn a_markdown_file_in_two_layers_exits_2() {
    assert_map_error_with_files(
        &two_layers_over("\"src/a/**\", \"docs/**\"", "\"src/b/**\", \"docs/**\""),
        // The Rust file sorts after the Markdown file, so the message names the Markdown file.
        &["src/a/x.rs", "src/b/y.rs", "docs/guide.md", "docs/zz.rs"],
        &["docs/guide.md", "`a`", "`b`"],
    );
}

#[test]
fn except_carves_one_layer_out_of_another() {
    let repo = repo_with(
        "[layers.a]\npaths = [\"src/**\"]\nexcept = [\"src/b/**\"]\nmay-import = \"any\"\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = \"any\"\n",
    );
    write_files(&repo, &["src/x.rs", "src/b/y.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_rust_modules_first_file_in_no_layer_beside_a_layer_folder_exits_2_and_names_the_file() {
    assert_map_error_with_files(
        &domain_over("\"src/web/**\""),
        &["src/web.rs", "src/web/handler.rs"],
        &["src/web.rs", "layers.domain.paths"],
    );
}

#[test]
fn a_rust_modules_first_file_is_found_beside_a_folder_that_holds_a_layer_file_at_any_depth() {
    assert_map_error_with_files(
        &domain_over("\"src/web/inner/**\""),
        &["src/web.rs", "src/web/inner/deep.rs"],
        &["src/web.rs"],
    );
}

#[test]
fn a_rust_modules_first_file_in_the_layer_passes() {
    let repo = repo_with(&domain_over("\"src/web.rs\", \"src/web/**\""));
    write_files(&repo, &["src/web.rs", "src/web/handler.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_rust_modules_first_file_in_another_layer_passes() {
    let repo = repo_with(&two_layers_over("\"src/web/**\"", "\"src/web.rs\""));
    write_files(&repo, &["src/web.rs", "src/web/handler.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_rust_file_beside_a_folder_that_holds_no_layer_file_passes() {
    let repo = repo_with(&domain_over("\"src/domain/**\""));
    write_files(
        &repo,
        &["src/domain/a.rs", "src/other.rs", "src/other/b.rs"],
    );

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_file_of_another_language_beside_a_layer_folder_passes() {
    let repo = repo_with(&domain_over("\"src/web/**\""));
    write_files(&repo, &["src/web.ts", "src/web/handler.ts"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_rust_file_with_a_sibling_folder_of_a_longer_name_passes() {
    let repo = repo_with(&domain_over("\"src/webs/**\""));
    write_files(&repo, &["src/web.rs", "src/webs/handler.rs"]);

    let output = check_in(repo.path());

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}
