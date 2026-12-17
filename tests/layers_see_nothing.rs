//! Black-box tests of the rows of "A rule that would see nothing" that L1 meets, and of the
//! lines on stderr from "What proctor can't see" (docs/design/layers.md, "When the map is
//! wrong" and "The pack's own behaviour", tests 4 and 5). The expected texts are written out
//! by hand from the design.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// The `layers` pack, on at `required` with its one edition reviewed.
const PACK: &str = "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n";

/// Two layers, `domain` and `web`, in `src/`: `domain` imports nothing, and `web` may import
/// `domain`.
const SRC_LAYERS: &str = "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n";

/// The same two layers, in `app/`.
const APP_LAYERS: &str = "\n[layers.domain]\npaths = [\"app/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"app/web/**\"]\nmay-import = [\"domain\"]\n";

/// The same two layers, in `src/` and in `app/`.
const BOTH_LAYERS: &str = "\n[layers.domain]\npaths = [\"src/domain/**\", \"app/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\", \"app/web/**\"]\nmay-import = [\"domain\"]\n";

const RUST_COUNT_LINE_WORDS: &str = "imports:";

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

fn write(repo: &TempDir, path: &str, text: &str) {
    repo.child(path).write_str(text).unwrap();
}

fn check_in(directory: &Path, args: &[&str]) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .arg("check")
        .args(args)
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

/// The text of a configuration error after the path of the configuration file.
fn error_text(output: &Output) -> String {
    let message = stderr(output);
    let (_, text) = message.split_once("config.toml:").unwrap();
    text.to_owned()
}

/// `proctor check` must exit 2 with nothing on stdout, and its message must name the
/// configuration file and each of `fragments`. No message may tell the reader to switch a rule
/// off.
fn assert_stops(output: &Output, fragments: &[&str]) {
    let message = stderr(output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert_eq!(stdout(output), "");
    let config_file = Path::new(".proctor").join("config.toml");
    assert!(
        message.contains(&config_file.display().to_string()),
        "{message}"
    );
    for fragment in fragments {
        assert!(message.contains(fragment), "{fragment:?} not in {message}");
    }
    let text = error_text(output);
    for word in ["off", "disable", "turn", "switch", "[rules]"] {
        assert!(
            !text.contains(word),
            "the message must not mention {word:?}: {message}"
        );
    }
}

/// A Rust repository in which one import leads to a file: `src/web/w.rs` imports
/// `src/domain/a.rs`, which `web` may do.
fn rust_repo(config: &str) -> TempDir {
    let repo = repo_with(config);
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "use crate::domain::a::A;\n");
    repo
}

// Row: `[layers]` is missing or has fewer than two layers.

#[test]
fn l1_with_no_layers_table_exits_2_and_names_the_file_and_the_key() {
    let repo = repo_with(PACK);
    write(&repo, "src/a.rs", "pub struct A;\n");

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: missing", "no-undeclared-layer-import"]);
}

#[test]
fn l1_with_one_layer_exits_2_and_names_the_file_and_the_key() {
    let repo = repo_with(&format!(
        "{PACK}\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\n"
    ));
    write(&repo, "src/a.rs", "use crate::b::B;\n");
    write(&repo, "src/b.rs", "pub struct B;\n");

    let output = check_in(repo.path(), &[]);

    // The `;` closes the count: "holds 1 layers" would be wrong.
    assert_stops(&output, &["layers: holds 1 layer;", "at least two"]);
}

#[test]
fn l1_with_an_empty_layers_table_exits_2_and_names_the_key() {
    let repo = repo_with(&format!("{PACK}\n[layers]\n"));

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: holds 0 layers", "at least two"]);
}

#[test]
fn l1_named_in_rules_at_report_only_still_needs_two_layers() {
    let repo = repo_with("[rules]\nno-undeclared-layer-import = \"report-only\"\n");

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: missing"]);
}

#[test]
fn two_layers_pass_the_row_that_counts_layers() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

// Row: not one import leads to a file.

#[test]
fn l1_where_no_import_leads_to_a_file_exits_2_and_names_the_file_and_the_key() {
    let repo = repo_with(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "use crate::Error;\n");

    let output = check_in(repo.path(), &[]);

    assert_stops(
        &output,
        &["layers: across all the layers, no import of a Rust or TypeScript file leads to a file"],
    );
}

#[test]
fn l1_in_a_repository_of_java_and_csharp_files_exits_2() {
    let repo = repo_with(&format!(
        "{PACK}\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n"
    ));
    write(&repo, "src/domain/A.java", "import java.util.List;\n");
    write(&repo, "src/web/B.cs", "using System;\n");

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: across all the layers"]);
}

#[test]
fn l1_where_every_typescript_import_is_a_library_exits_2() {
    let repo = repo_with(&format!(
        "{PACK}\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n"
    ));
    write(&repo, "src/domain/a.ts", "import { x } from \"lodash\";\n");
    write(
        &repo,
        "src/web/b.ts",
        "import { y } from \"@app/domain/a\";\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: across all the layers"]);
}

#[test]
fn one_import_inside_one_layer_is_an_import_that_leads_to_a_file() {
    let repo = repo_with(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/domain/a.rs", "use crate::domain::b::B;\n");
    write(&repo, "src/domain/b.rs", "pub struct B;\n");
    write(&repo, "src/web/w.rs", "use crate::Error;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn one_import_to_a_file_in_no_layer_is_an_import_that_leads_to_a_file() {
    let repo = repo_with(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "use crate::bridge::X;\n");
    write(&repo, "src/bridge.rs", "pub struct X;\n");

    let output = check_in(repo.path(), &[]);

    // The import is a finding, and not the error of a rule that sees nothing.
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
}

#[test]
fn a_file_in_no_layer_adds_no_import_to_the_count() {
    let repo = repo_with(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "pub struct W;\n");
    write(&repo, "src/other/o.rs", "use crate::domain::a::A;\n");

    let output = check_in(repo.path(), &[]);

    assert_stops(&output, &["layers: across all the layers"]);
}

// Rows of docs/design/ts-aliases.md, "When proctor can't read it": a `tsconfig*.json` that
// proctor needs and cannot read.

/// Two layers of TypeScript files that import each other by relative paths, so the only error
/// that these tests can meet is a `tsconfig` row.
fn typescript_repo() -> TempDir {
    let repo = repo_with(&format!("{PACK}{APP_LAYERS}"));
    write(&repo, "app/domain/a.ts", "export const a = 1;\n");
    write(
        &repo,
        "app/web/b.ts",
        "import { a } from \"../domain/a\";\n",
    );
    repo
}

/// `proctor check` must exit 2 with nothing on stdout, and its message must name each of
/// `fragments`. The message is about a build file, so it names no configuration file. No
/// message may tell the reader to switch a rule off.
fn assert_stops_on_tsconfig(output: &Output, fragments: &[&str]) {
    let message = stderr(output);
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert_eq!(stdout(output), "");
    assert!(message.starts_with("proctor: error: "), "{message}");
    for fragment in fragments {
        assert!(message.contains(fragment), "{fragment:?} not in {message}");
    }
    for word in ["off", "disable", "turn", "switch", "[rules]"] {
        assert!(
            !message.contains(word),
            "the message must not mention {word:?}: {message}"
        );
    }
}

#[test]
fn a_governing_tsconfig_with_paths_does_not_stop_the_run() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/web/tsconfig.json",
        "{\n  \"compilerOptions\": { \"paths\": { \"@x/*\": [\"./x/*\"] } }\n}\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_that_is_not_json_exits_2_and_names_the_file_and_what_is_wrong() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "// \"paths\" is not set\n{ \"compilerOptions\": {} }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &["app/tsconfig.json", "not valid JSON", "strict JSON"],
    );
}

#[test]
fn a_base_that_is_not_json_is_named_and_not_the_file_that_extends_it() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"extends\": \"./tsconfig.base.json\" }\n",
    );
    write(&repo, "app/tsconfig.base.json", "{ \"compilerOptions\": ");

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(&output, &["app/tsconfig.base.json", "not valid JSON"]);
    assert!(
        !stderr(&output).contains("app/tsconfig.json"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_relative_extends_that_names_no_committed_file_exits_2_and_names_both_files() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"extends\": \"../config/base.json\" }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &["app/tsconfig.json", "../config/base.json", "not a file"],
    );
}

#[test]
fn an_extends_that_goes_round_in_a_circle_exits_2_and_names_the_files() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"extends\": \"./tsconfig.base.json\" }\n",
    );
    write(
        &repo,
        "app/tsconfig.base.json",
        "{ \"extends\": \"./tsconfig.json\" }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &[
            "circle",
            "app/tsconfig.json -> app/tsconfig.base.json -> app/tsconfig.json",
        ],
    );
}

#[test]
fn a_paths_key_of_the_wrong_kind_exits_2_and_names_the_file_and_the_key() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"compilerOptions\": { \"paths\": [\"src/*\"] } }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(&output, &["app/tsconfig.json", "compilerOptions.paths"]);
}

#[test]
fn a_tsconfig_with_paths_that_the_nearest_tsconfig_does_not_extend_exits_2_and_names_both() {
    let repo = typescript_repo();
    write(&repo, "app/tsconfig.json", "{}\n");
    write(&repo, "app/tsconfig.app.json", "{ \"paths\": {} }\n");

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &[
            "app/tsconfig.app.json",
            "\"paths\"",
            "app/tsconfig.json",
            "app/domain/a.ts",
        ],
    );
}

#[test]
fn a_tsconfig_with_paths_above_the_nearest_tsconfig_exits_2_when_that_one_does_not_extend_it() {
    let repo = typescript_repo();
    write(
        &repo,
        "tsconfig.json",
        "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"app/*\"] } } }\n",
    );
    write(&repo, "app/tsconfig.json", "{}\n");

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &["tsconfig.json", "\"paths\"", "app/tsconfig.json"],
    );
}

#[test]
fn a_tsconfig_with_paths_that_no_tsconfig_json_governs_exits_2_and_says_so() {
    let repo = typescript_repo();
    write(
        &repo,
        "tsconfig.base.json",
        "{ \"compilerOptions\": { \"paths\": {} } }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(
        &output,
        &["tsconfig.base.json", "\"paths\"", "no tsconfig.json"],
    );
}

#[test]
fn a_tsx_file_in_a_layer_meets_the_same_row() {
    let repo = repo_with(&format!("{PACK}{APP_LAYERS}"));
    write(&repo, "app/domain/a.tsx", "export const a = 1;\n");
    write(
        &repo,
        "app/web/b.tsx",
        "import { a } from \"../domain/a\";\n",
    );
    write(&repo, "app/tsconfig.app.json", "{ \"paths\": {} }\n");

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(&output, &["app/tsconfig.app.json", "\"paths\""]);
}

#[test]
fn a_tsconfig_with_paths_that_the_nearest_tsconfig_extends_does_not_stop_the_run() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.app.json",
        "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"./*\"] } } }\n",
    );
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"extends\": \"./tsconfig.app.json\" }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_that_check_exclude_skips_is_still_read() {
    let repo = repo_with(&format!(
        "{PACK}{APP_LAYERS}\n[check]\nexclude = [\"**/tsconfig*.json\"]\n"
    ));
    write(&repo, "app/domain/a.ts", "export const a = 1;\n");
    write(
        &repo,
        "app/web/b.ts",
        "import { a } from \"../domain/a\";\n",
    );
    write(&repo, "app/tsconfig.json", "{ \"compilerOptions\": \n");

    let output = check_in(repo.path(), &[]);

    assert_stops_on_tsconfig(&output, &["app/tsconfig.json", "not valid JSON"]);
}

#[test]
fn a_tsconfig_without_paths_exits_0() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/tsconfig.json",
        "{ \"compilerOptions\": { \"baseUrl\": \".\" } }\n",
    );

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_with_paths_in_a_folder_that_holds_no_layer_file_exits_0() {
    let repo = typescript_repo();
    write(&repo, "tools/tsconfig.json", "{ \"paths\": {} }\n");
    write(&repo, "tools/run.ts", "export const run = 1;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_with_paths_beside_a_typescript_file_in_no_layer_exits_0() {
    let repo = typescript_repo();
    write(&repo, "scripts/tsconfig.json", "{ \"paths\": {} }\n");
    write(&repo, "scripts/run.ts", "export const run = 1;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_with_paths_above_only_a_rust_file_in_a_layer_exits_0() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "tsconfig.json", "{ \"paths\": {} }\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_tsconfig_with_paths_above_only_a_typescript_file_that_check_exclude_skips_exits_0() {
    let repo = repo_with(&format!(
        "{PACK}{BOTH_LAYERS}\n[check]\nexclude = [\"app/web/**\"]\n"
    ));
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "use crate::domain::a::A;\n");
    write(&repo, "app/domain/a.ts", "export const a = 1;\n");
    write(
        &repo,
        "app/web/b.ts",
        "import { a } from \"../domain/a\";\n",
    );
    write(&repo, "app/web/tsconfig.json", "{ \"paths\": {} }\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_file_that_is_not_a_tsconfig_with_paths_in_its_text_exits_0() {
    let repo = typescript_repo();
    write(&repo, "app/web/notes.json", "{ \"paths\": {} }\n");
    write(&repo, "app/web/mytsconfig.json", "{ \"paths\": {} }\n");
    write(&repo, "app/web/tsconfig.txt", "\"paths\"\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

// Test 4 of "The pack's own behaviour": a pack that is on with every rule `off` needs no
// `[layers]` table, and none of the rows is checked.

#[test]
fn with_l1_off_in_rules_no_row_is_checked_and_no_layers_table_is_needed() {
    let repo = repo_with(&format!(
        "{PACK}\n[rules]\nno-undeclared-layer-import = \"off\"\n"
    ));
    write(&repo, "src/a.rs", "pub struct A;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn with_l1_off_in_rules_a_tsconfig_that_proctor_cannot_read_exits_0_and_no_line_is_printed() {
    let repo = typescript_repo();
    // L2 is on trial in this pack: it does not run on a `tsconfig` that stops a rule, and it
    // says nothing.
    write(&repo, "app/tsconfig.json", "{ \"compilerOptions\": \n");
    write(&repo, "app/domain/B.java", "class B {}\n");
    let config = format!("{PACK}{APP_LAYERS}\n[rules]\nno-undeclared-layer-import = \"off\"\n");
    write(&repo, ".proctor/config.toml", &config);

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // No boundary rule runs, so none of the three lines is printed either.
    assert!(!stderr(&output).contains(RUST_COUNT_LINE_WORDS));
    assert!(!stderr(&output).contains("Java and C#"));
}

/// A `tsconfig.json` over a layer file, with a mode that lets no one read it, or `None` when
/// the user of the test can read it anyway (the user `root`).
#[cfg(unix)]
fn unreadable_tsconfig_repo(rules: &str) -> Option<TempDir> {
    use std::os::unix::fs::PermissionsExt;

    let repo = typescript_repo();
    write(
        &repo,
        ".proctor/config.toml",
        &format!("{PACK}{APP_LAYERS}{rules}"),
    );
    write(&repo, "app/tsconfig.json", "{}\n");
    let path = repo.path().join("app/tsconfig.json");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
    std::fs::read(&path).is_err().then_some(repo)
}

#[cfg(unix)]
#[test]
fn an_unreadable_tsconfig_over_a_layer_file_exits_2_when_l1_runs() {
    let Some(repo) = unreadable_tsconfig_repo("") else {
        return;
    };

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("app/tsconfig.json: cannot read the file"),
        "{}",
        stderr(&output)
    );
}

#[cfg(unix)]
#[test]
fn with_l1_off_in_rules_no_tsconfig_is_read() {
    let Some(repo) = unreadable_tsconfig_repo("\n[rules]\nno-undeclared-layer-import = \"off\"\n")
    else {
        return;
    };

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn with_l1_off_in_rules_a_map_where_no_import_leads_to_a_file_exits_0() {
    let repo = repo_with(&format!(
        "{PACK}{SRC_LAYERS}\n[rules]\nno-undeclared-layer-import = \"off\"\n"
    ));
    write(&repo, "src/domain/A.java", "import java.util.List;\n");
    write(&repo, "src/web/B.java", "import java.util.Set;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn with_l1_off_in_rules_one_layer_exits_0() {
    let repo = repo_with(
        "[rules]\nno-undeclared-layer-import = \"off\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\n",
    );
    write(&repo, "src/a.rs", "pub struct A;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

// The import count line.

#[test]
fn the_import_count_line_gives_the_four_counts_in_the_words_of_the_design() {
    let repo = repo_with(&format!("{PACK}{SRC_LAYERS}"));
    // Inside one layer: 1. Not followed: 1 (`crate::Error`, with no first file of the crate).
    write(
        &repo,
        "src/domain/a.rs",
        "use crate::domain::b::B;\nuse crate::Error;\n",
    );
    write(&repo, "src/domain/b.rs", "pub struct B;\n");
    // To another layer: 2, so that a swap of the two counts shows. To no layer: 2, both of them
    // on the same file.
    write(
        &repo,
        "src/web/w.rs",
        "use crate::domain::a::A;\nuse crate::domain::b::B;\nuse crate::bridge::X;\nuse crate::bridge::Y;\n",
    );
    write(&repo, "src/bridge.rs", "pub struct X;\npub struct Y;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let lines: Vec<String> = stderr(&output).lines().map(str::to_owned).collect();
    assert_eq!(
        lines
            .iter()
            .filter(|line| line.contains(RUST_COUNT_LINE_WORDS))
            .collect::<Vec<_>>(),
        [
            "proctor: 6 imports: 2 to another layer, 1 inside one layer, 2 to no layer, 1 not followed"
        ]
    );
    // The count comes before the summary, the last line.
    let count = lines
        .iter()
        .position(|line| line.contains(RUST_COUNT_LINE_WORDS))
        .unwrap();
    assert_eq!(count + 2, lines.len(), "{lines:?}");
}

#[test]
fn the_import_count_line_counts_typescript_imports_by_where_they_lead() {
    let repo = typescript_repo();
    write(
        &repo,
        "app/web/b.ts",
        "import { a } from \"../domain/a\";\nimport { l } from \"lodash\";\nimport \"./c\";\n",
    );
    write(&repo, "app/web/c.ts", "export const c = 1;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "proctor: 3 imports: 1 to another layer, 1 inside one layer, 0 to no layer, 1 not followed\n"
        ),
        "{}",
        stderr(&output)
    );
}

// The Java and C# line.

/// A repository with two layers whose files lead to one another, and with `java` Java files and
/// `csharp` C# files in the `domain` layer.
fn mixed_repo(java: usize, csharp: usize) -> TempDir {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    for number in 0..java {
        write(&repo, &format!("src/domain/J{number}.java"), "class J {}\n");
    }
    for number in 0..csharp {
        write(&repo, &format!("src/web/C{number}.cs"), "class C {}\n");
    }
    repo
}

#[test]
fn the_java_and_csharp_line_counts_the_files_of_both_languages_in_layers() {
    let repo = mixed_repo(2, 1);

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "proctor: 3 Java and C# files are in layers; L1 and L2 don't follow their imports yet\n"
        ),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_java_and_csharp_line_does_not_count_a_file_in_no_layer_or_a_file_that_check_exclude_skips() {
    let repo = repo_with(&format!(
        "{PACK}{SRC_LAYERS}\n[check]\nexclude = [\"src/domain/Skipped.java\"]\n"
    ));
    write(&repo, "src/domain/a.rs", "pub struct A;\n");
    write(&repo, "src/web/w.rs", "use crate::domain::a::A;\n");
    write(&repo, "src/domain/Skipped.java", "class S {}\n");
    write(&repo, "src/other/Free.java", "class F {}\n");
    write(&repo, "src/web/Counted.cs", "class C {}\n");

    let output = check_in(repo.path(), &[]);

    assert!(
        stderr(&output).contains("proctor: 1 Java and C# files are in layers;"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn no_java_and_csharp_line_without_a_java_or_csharp_file_in_a_layer() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/other/Free.java", "class F {}\n");

    let output = check_in(repo.path(), &[]);

    assert!(
        !stderr(&output).contains("Java and C#"),
        "{}",
        stderr(&output)
    );
}

// The Rust crates line.

#[test]
fn the_rust_crates_line_counts_the_src_folders_of_the_rust_files_in_layers() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "crates/one/src/domain/b.rs", "pub struct B;\n");
    write(&repo, "crates/two/src/web/c.rs", "pub struct C;\n");
    let config =
        format!("{PACK}{SRC_LAYERS}\n[layers.extra]\npaths = [\"crates/**\"]\nmay-import = []\n");
    write(&repo, ".proctor/config.toml", &config);

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stderr(&output).contains(
            "proctor: the Rust files in layers sit under 3 src/ folders; an import from one crate to another isn't followed yet\n"
        ),
        "{}",
        stderr(&output)
    );
}

#[test]
fn no_rust_crates_line_when_the_rust_files_in_layers_sit_under_one_src_folder() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/web/deep/more/d.rs", "pub struct D;\n");

    let output = check_in(repo.path(), &[]);

    assert!(
        !stderr(&output).contains("src/ folders"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_file_in_src_bin_is_not_counted_by_the_rust_crates_line() {
    let repo = rust_repo(&format!(
        "{PACK}{SRC_LAYERS}\n[layers.tools]\npaths = [\"tools/**\"]\nmay-import = []\n"
    ));
    // Under `tools/src/`, but in `src/bin/`: a crate of its own, and not counted.
    write(&repo, "tools/src/bin/run.rs", "fn main() {}\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !stderr(&output).contains("src/ folders"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_rust_file_with_no_src_folder_above_it_is_not_counted_by_the_rust_crates_line() {
    let repo = rust_repo(&format!("{PACK}{BOTH_LAYERS}"));
    write(&repo, "app/web/w.rs", "pub struct W;\n");
    write(&repo, "app/domain/d.rs", "pub struct D;\n");

    let output = check_in(repo.path(), &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !stderr(&output).contains("src/ folders"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_nearest_src_folder_above_a_file_is_its_src_folder() {
    let repo = rust_repo(&format!("{PACK}{SRC_LAYERS}"));
    write(&repo, "src/web/src/inner.rs", "pub struct I;\n");

    let output = check_in(repo.path(), &[]);

    assert!(
        stderr(&output).contains("sit under 2 src/ folders;"),
        "{}",
        stderr(&output)
    );
}

// Test 5: none of the three lines is printed with `--format agent`.

#[test]
fn with_the_agent_format_none_of_the_three_lines_is_printed() {
    let repo = mixed_repo(1, 1);
    let config =
        format!("{PACK}{SRC_LAYERS}\n[layers.crates]\npaths = [\"crates/**\"]\nmay-import = []\n");
    write(&repo, ".proctor/config.toml", &config);
    write(&repo, "crates/one/src/domain/b.rs", "pub struct B;\n");
    write(&repo, "src/web/leak.rs", "use crate::bridge::X;\n");
    write(&repo, "src/bridge.rs", "pub struct X;\n");

    let human = check_in(repo.path(), &["--format", "concise"]);
    let agent = check_in(repo.path(), &["--format", "agent"]);

    // The same repository prints all three lines to a person, and a finding to both.
    let human_text = stderr(&human);
    assert!(human_text.contains(" imports: "), "{human_text}");
    assert!(human_text.contains("Java and C# files"), "{human_text}");
    assert!(human_text.contains("src/ folders"), "{human_text}");
    assert_eq!(agent.status.code(), Some(1), "{}", stderr(&agent));
    assert!(
        stdout(&agent).contains("src/web/leak.rs"),
        "{}",
        stdout(&agent)
    );
    let agent_text = stderr(&agent);
    for words in [" imports: ", "Java and C#", "src/ folders"] {
        assert!(!agent_text.contains(words), "{words:?} in {agent_text}");
    }
}
