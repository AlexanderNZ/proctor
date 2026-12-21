//! Black-box tests of L3 `no-banned-package-import` (docs/design/layers.md, "L3
//! `no-banned-package-import`", "A rule that would see nothing", "How boundary rules are tested"
//! and "The pack's own behaviour", tests 3 and 5).
//!
//! The example repositories under `src/rules/no_banned_package_import/examples/` are the rule's
//! tests: each one is copied into a throwaway git repository, with its `config.toml` as
//! `.proctor/config.toml`, and `proctor check` must flag exactly the lines that end with
//! `// proctor: expect`. The expected texts are written out by hand from the design.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;
use serde_json::{Value, json};

/// The comment that ends each line the rule must flag.
const EXPECT: &str = "// proctor: expect";

const SLUG: &str = "no-banned-package-import";

/// The words of a finding for the import `name` that the entry `entry` bans, in layer `layer`.
fn words(layer: &str, name: &str, entry: &str) -> String {
    format!(
        "layer `{layer}` imports `{name}`, and its `banned-packages` list names `{entry}`; fix: keep `{entry}` out of this layer, and use it from a layer that may"
    )
}

/// One line of the `concise` format for a required L3 finding.
fn concise(place: &str, words: &str) -> String {
    format!("{place}: required L3[{SLUG}] {words}\n")
}

/// The folder of the example repository of `language`.
fn example_dir(language: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/rules/no_banned_package_import/examples")
        .join(language)
}

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
    /// The state folder that each `check` run gets, so no test writes to the real one.
    state: TempDir,
}

impl Repo {
    /// An empty repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        let output = Process::new("git")
            .args(["init", "--quiet"])
            .current_dir(repo.dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git init failed: {output:?}");
        repo.write(".proctor/config.toml", config);
        repo
    }

    /// A copy of the example repository of `language`, with its `config.toml` as
    /// `.proctor/config.toml`.
    fn example(language: &str) -> Self {
        let source = example_dir(language);
        let config = fs::read_to_string(source.join("config.toml")).unwrap();
        let repo = Self::with_config(&config);
        repo.dir.copy_from(&source, &["**/*"]).unwrap();
        fs::remove_file(repo.dir.child("config.toml").path()).unwrap();
        repo
    }

    fn write(&self, file: &str, text: &str) {
        self.dir.child(file).write_str(text).unwrap();
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.dir.child(file).path()).unwrap()
    }

    fn check(&self, args: &[&str]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .args(args)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .output()
            .unwrap()
    }

    /// The lines of the findings log, or none when no log exists.
    fn log_lines(&self) -> Vec<String> {
        let findings = self.state.path().join("proctor").join("findings");
        if !findings.exists() {
            return Vec::new();
        }
        let mut lines = Vec::new();
        for folder in fs::read_dir(findings).unwrap() {
            for file in fs::read_dir(folder.unwrap().path()).unwrap() {
                let text = fs::read_to_string(file.unwrap().path()).unwrap();
                lines.extend(text.lines().map(str::to_owned));
            }
        }
        lines
    }

    /// Every file of the repository but `.proctor/` and `.git/`, from the top, with `/`.
    fn files(&self) -> Vec<String> {
        let mut files = Vec::new();
        let mut folders = vec![self.dir.path().to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                let relative = path
                    .strip_prefix(self.dir.path())
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/");
                if relative == ".git" || relative == ".proctor" {
                    continue;
                }
                if path.is_dir() {
                    folders.push(path);
                } else {
                    files.push(relative);
                }
            }
        }
        files.sort();
        files
    }

    /// The place (file and line) of each line that ends with the expect marker.
    fn marked(&self) -> BTreeSet<(String, usize)> {
        let mut marked = BTreeSet::new();
        for file in self.files() {
            for (index, line) in self.read(&file).lines().enumerate() {
                if line.trim_end().ends_with(EXPECT) {
                    let _ = marked.insert((file.clone(), index + 1));
                }
            }
        }
        marked
    }

    /// Delete each line that ends with the expect marker, whole.
    fn delete_marked_lines(&self) {
        for file in self.files() {
            let text = self.read(&file);
            if !text.contains(EXPECT) {
                continue;
            }
            let mut kept = String::new();
            for line in text
                .lines()
                .filter(|line| !line.trim_end().ends_with(EXPECT))
            {
                kept.push_str(line);
                kept.push('\n');
            }
            self.write(&file, &kept);
        }
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// The lines of stderr that name the rule.
fn lines_naming_the_rule(output: &Output) -> Vec<String> {
    stderr(output)
        .lines()
        .filter(|line| line.contains(SLUG))
        .map(str::to_owned)
        .collect()
}

/// The findings of a `jsonl` output.
fn findings(output: &Output) -> Vec<Value> {
    stdout(output)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|finding| finding["rule"] == SLUG)
        .collect()
}

/// The place (file and line) of each L3 finding of a `jsonl` output.
fn flagged(output: &Output) -> BTreeSet<(String, usize)> {
    findings(output)
        .iter()
        .map(|finding| {
            (
                finding["path"].as_str().unwrap().to_owned(),
                usize::try_from(finding["line"].as_u64().unwrap()).unwrap(),
            )
        })
        .collect()
}

/// The `message` of the finding at `file` and `line` of a `jsonl` output, with the `fix` cut off.
fn message_at(output: &Output, file: &str, line: usize) -> String {
    let found: Vec<Value> = findings(output)
        .into_iter()
        .filter(|finding| finding["path"] == file && finding["line"] == line)
        .collect();
    assert_eq!(found.len(), 1, "{file}:{line}: {found:?}");
    found[0]["message"].as_str().unwrap().to_owned()
}

/// The example test: the lines that `proctor check` flags are exactly the marked lines.
fn assert_flags_exactly_the_marked_lines(language: &str, marks: usize) {
    let repo = Repo::example(language);
    let marked = repo.marked();
    assert_eq!(marked.len(), marks, "{marked:?}");

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let flagged = flagged(&output);
    let not_flagged: Vec<_> = marked.difference(&flagged).collect();
    let not_marked: Vec<_> = flagged.difference(&marked).collect();
    assert!(
        not_flagged.is_empty() && not_marked.is_empty(),
        "marked but not flagged: {not_flagged:?}; flagged but not marked: {not_marked:?}"
    );
}

#[test]
fn the_rust_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("rust", 13);
}

#[test]
fn the_typescript_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("typescript", 14);
}

#[test]
fn the_java_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("java", 8);
}

#[test]
fn the_csharp_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("csharp", 7);
}

#[test]
fn a_copy_of_the_rust_example_reports_the_marked_lines_of_a_file_with_the_layer_the_name_and_the_entry()
 {
    let output = Repo::example("rust").check(&["--format", "concise", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let mut order = String::new();
    for line in stdout(&output)
        .lines()
        .filter(|line| line.starts_with("src/domain/order.rs:"))
    {
        order.push_str(line);
        order.push('\n');
    }
    assert_eq!(
        order,
        [
            concise("src/domain/order.rs:4:5", &words("domain", "sqlx", "sqlx")),
            concise(
                "src/domain/order.rs:5:5",
                &words("domain", "sqlx::postgres::PgPool", "sqlx")
            ),
            concise(
                "src/domain/order.rs:9:5",
                &words("domain", "sqlx::Row", "sqlx")
            ),
            concise(
                "src/domain/order.rs:16:16",
                &words("domain", "sqlx::query", "sqlx")
            ),
            concise(
                "src/domain/order.rs:17:14",
                &words("domain", "sqlx::query_scalar", "sqlx")
            ),
            concise(
                "src/domain/order.rs:18:5",
                &words("domain", "sqlx::query", "sqlx")
            ),
        ]
        .concat()
    );
}

#[test]
fn a_copy_of_each_example_reports_every_marked_line_with_its_layer_named_and_exits_1() {
    for language in ["rust", "typescript", "java", "csharp"] {
        let repo = Repo::example(language);
        let marks = repo.marked().len();

        let output = repo.check(&["--format", "concise", "--no-color"]);

        assert_eq!(output.status.code(), Some(1), "{language}");
        let lines: Vec<String> = stdout(&output).lines().map(str::to_owned).collect();
        assert_eq!(lines.len(), marks, "{language}: {lines:?}");
        for line in &lines {
            assert!(
                line.contains(&format!(": required L3[{SLUG}] layer `"))
                    && line.contains("` imports `")
                    && line.contains("`, and its `banned-packages` list names `"),
                "{language}: {line}"
            );
        }
    }
}

#[test]
fn with_each_marked_statement_deleted_the_examples_report_nothing_and_exit_0() {
    // Each entry stays alive: a file in no layer, or in a layer that does not ban it, still
    // imports it.
    for language in ["rust", "typescript", "java", "csharp"] {
        let repo = Repo::example(language);
        repo.delete_marked_lines();

        let output = repo.check(&["--format", "concise"]);

        assert_eq!(
            output.status.code(),
            Some(0),
            "{language}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{language}");
    }
}

// The entry that bans an import: the longer of two.

#[test]
fn an_import_under_two_entries_is_named_by_the_longer_in_each_language() {
    let rust = Repo::example("rust").check(&["--format", "jsonl"]);
    assert_eq!(
        message_at(&rust, "src/domain/random.rs", 1),
        "layer `domain` imports `rand::Rng`, and its `banned-packages` list names `rand`"
    );
    assert_eq!(
        message_at(&rust, "src/domain/random.rs", 2),
        "layer `domain` imports `rand::rngs::OsRng`, and its `banned-packages` list names `rand::rngs`"
    );

    let typescript = Repo::example("typescript").check(&["--format", "jsonl"]);
    assert_eq!(
        message_at(&typescript, "src/domain/order.ts", 11),
        "layer `domain` imports `lodash/fp`, and its `banned-packages` list names `lodash/fp`"
    );
    assert_eq!(
        message_at(&typescript, "src/domain/order.ts", 9),
        "layer `domain` imports `lodash`, and its `banned-packages` list names `lodash`"
    );

    let java = Repo::example("java").check(&["--format", "jsonl"]);
    let order = "src/main/java/com/example/orders/domain/Order.java";
    assert_eq!(
        message_at(&java, order, 7),
        "layer `domain` imports `org.springframework.web.bind.annotation.GetMapping`, and its `banned-packages` list names `org.springframework.web`"
    );
    assert_eq!(
        message_at(&java, order, 6),
        "layer `domain` imports `org.springframework.stereotype.Service`, and its `banned-packages` list names `org.springframework`"
    );

    let csharp = Repo::example("csharp").check(&["--format", "jsonl"]);
    let order = "src/Orders/Domain/Order.cs";
    assert_eq!(
        message_at(&csharp, order, 9),
        "layer `domain` imports `Microsoft.AspNetCore.Mvc`, and its `banned-packages` list names `Microsoft.AspNetCore.Mvc`"
    );
    assert_eq!(
        message_at(&csharp, order, 8),
        "layer `domain` imports `Microsoft.AspNetCore.Http`, and its `banned-packages` list names `Microsoft.AspNetCore`"
    );
}

// The two rows of "A rule that would see nothing" for L3.

/// A Rust repository with the layers `domain` and `web`, where the list of `domain` is
/// `domain_list` (a TOML array) and L3 is `required`. One file of `domain` and one file in no
/// layer import `sqlx::Pool`.
fn rust_repo(domain_list: Option<&str>) -> Repo {
    let list = domain_list.map_or_else(String::new, |list| format!("banned-packages = {list}\n"));
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n{list}\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n"
    ));
    repo.write("src/domain/order.rs", "use sqlx::Pool;\n");
    repo.write("src/web/page.rs", "use axum::Router;\n");
    repo.write("src/main.rs", "use tokio::runtime::Runtime;\n");
    repo
}

/// The path of the configuration file as proctor prints it: the native path, with `\` between
/// the folders on Windows.
fn config_path() -> String {
    Path::new(".proctor")
        .join("config.toml")
        .display()
        .to_string()
}

/// The text of an exit-2 run, to check what it names.
fn assert_stops(output: &Output, fragments: &[&str]) {
    assert_eq!(output.status.code(), Some(2), "{}", stderr(output));
    assert_eq!(stdout(output), "");
    let text = stderr(output);
    for fragment in fragments {
        assert!(text.contains(fragment), "{fragment:?} not in: {text}");
    }
    for words in ["turn it off", "switch it off", "disable", "= \"off\""] {
        assert!(!text.contains(words), "{words:?} in: {text}");
    }
}

#[test]
fn l3_where_no_layer_has_a_list_exits_2_and_names_the_file_and_the_key() {
    let output = rust_repo(None).check(&[]);

    assert_stops(
        &output,
        &[
            &config_path(),
            "layers",
            "no layer has a `banned-packages` list",
            SLUG,
        ],
    );
}

#[test]
fn l3_with_an_empty_list_in_each_layer_has_no_list_to_check_and_exits_2() {
    let output = rust_repo(Some("[]")).check(&[]);

    assert_stops(&output, &["no layer has a `banned-packages` list"]);
}

#[test]
fn l3_with_no_layers_table_exits_2_and_names_the_key() {
    let repo = Repo::with_config(&format!("[rules]\n{SLUG} = \"required\"\n"));
    repo.write("src/main.rs", "use sqlx::Pool;\n");

    let output = repo.check(&[]);

    assert_stops(
        &output,
        &[&config_path(), "no layer has a `banned-packages` list"],
    );
}

#[test]
fn l3_named_in_rules_at_report_only_still_needs_a_list() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"report-only\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n"
    ));
    repo.write("src/domain/order.rs", "use sqlx::Pool;\n");

    let output = repo.check(&[]);

    assert_stops(&output, &["no layer has a `banned-packages` list"]);
}

#[test]
fn l3_needs_one_layer_and_no_import_that_leads_to_a_file() {
    // The rows of L1 and L2 (two layers; an import that leads to a file) are not rows of L3: the
    // rule reads names and follows nothing.
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nbanned-packages = [\"sqlx\"]\n"
    ));
    repo.write("src/domain/order.rs", "use sqlx::Pool;\n");

    let output = repo.check(&["--format", "concise", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        concise(
            "src/domain/order.rs:1:5",
            &words("domain", "sqlx::Pool", "sqlx")
        )
    );
}

#[test]
fn l3_prints_neither_the_import_count_line_nor_the_java_and_csharp_line_nor_the_crates_line() {
    let output = Repo::example("rust").check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stderr(&output);
    assert!(!text.contains("imports:"), "{text}");
    assert!(!text.contains("Java and C#"), "{text}");
    assert!(!text.contains("src/ folders"), "{text}");
}

#[test]
fn an_entry_that_matches_no_import_in_any_checked_file_exits_2_and_names_the_layer_the_entry_and_the_key()
 {
    let output = rust_repo(Some("[\"sqlx\", \"sqlxx\"]")).check(&[]);

    assert_stops(
        &output,
        &[
            &config_path(),
            "layers.domain.banned-packages",
            "\"sqlxx\"",
            "matches no import in any checked file",
        ],
    );
}

#[test]
fn an_entry_that_only_a_file_of_another_layer_imports_is_alive() {
    // `axum` is imported by `src/web/page.rs`, which is not in `domain`.
    let output = rust_repo(Some("[\"sqlx\", \"axum\"]")).check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
}

#[test]
fn an_entry_that_only_a_file_in_no_layer_imports_is_alive() {
    // `tokio` is imported by `src/main.rs`, which is in no layer.
    let output = rust_repo(Some("[\"sqlx\", \"tokio\"]")).check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
}

#[test]
fn an_entry_that_only_a_file_under_check_exclude_imports_is_not_alive() {
    let repo = rust_repo(Some("[\"sqlx\", \"rand\"]"));
    repo.write("src/domain/generated.rs", "use rand::Rng;\n");
    let config = repo.read(".proctor/config.toml");
    repo.write(
        ".proctor/config.toml",
        &format!("[check]\nexclude = [\"src/domain/generated.rs\"]\n\n{config}"),
    );

    let output = repo.check(&[]);

    assert_stops(&output, &["layers.domain.banned-packages", "\"rand\""]);
}

#[test]
fn an_entry_is_written_the_way_the_language_writes_it_so_a_name_with_another_separator_is_not_alive()
 {
    // A Rust file imports `sqlx::Pool`. The entry `sqlx.Pool` is a Java spelling: it bans
    // nothing in Rust, so it matches no import.
    let output = rust_repo(Some("[\"sqlx\", \"sqlx.Pool\"]")).check(&[]);

    assert_stops(&output, &["\"sqlx.Pool\"", "matches no import"]);
}

#[test]
fn the_first_dead_entry_is_named_by_layer_then_list_order() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nbanned-packages = [\"sqlx\", \"dead-two\"]\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\nbanned-packages = [\"dead-one\"]\n"
    ));
    repo.write("src/domain/order.rs", "use sqlx::Pool;\n");
    repo.write("src/web/page.rs", "use axum::Router;\n");

    let output = repo.check(&[]);

    assert_stops(&output, &["layers.domain.banned-packages", "\"dead-two\""]);
}

#[test]
fn with_l3_off_in_rules_no_row_is_checked_and_no_layers_table_is_needed() {
    let repo = Repo::with_config(&format!("[rules]\n{SLUG} = \"off\"\n"));
    repo.write("src/main.rs", "use sqlx::Pool;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines_naming_the_rule(&output), Vec::<String>::new());
}

#[test]
fn with_l3_off_in_rules_a_dead_entry_exits_0() {
    let repo = rust_repo(Some("[\"sqlx\", \"dead\"]"));
    let config = repo.read(".proctor/config.toml");
    repo.write(
        ".proctor/config.toml",
        &config.replace(
            &format!("{SLUG} = \"required\""),
            &format!("{SLUG} = \"off\""),
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

// What L3 flags: a layer's own list, a file's own layer, and each language's separator.

#[test]
fn the_entry_of_one_layer_does_not_ban_an_import_in_another_layer() {
    let output = Repo::example("rust").check(&["--format", "jsonl"]);

    let flagged = flagged(&output);
    // `axum` is banned in `web` only, and `src/domain/net.rs` imports it in line 1.
    assert!(!flagged.contains(&("src/domain/net.rs".to_owned(), 1)));
    // `sqlx` is banned in `domain` only, and `src/web/mod.rs` imports it in line 2.
    assert!(!flagged.contains(&("src/web/mod.rs".to_owned(), 2)));
    assert!(flagged.contains(&("src/web/mod.rs".to_owned(), 1)));
}

#[test]
fn an_entry_bans_its_own_name_and_what_is_under_it_and_not_a_name_that_only_starts_with_it() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"org.spring\"]\n"
    ));
    repo.write("src/A.java", "import org.spring;\nimport org.spring.Foo;\nimport org.springx.Foo;\nimport org.spring2;\nimport org.sprin;\n");

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        flagged(&output),
        BTreeSet::from([("src/A.java".to_owned(), 1), ("src/A.java".to_owned(), 2)])
    );
}

#[test]
fn the_entry_of_a_layer_reads_each_file_in_the_separator_of_its_own_language() {
    // One list, three languages: `x` bans `x`, `x.` in Java, `x/` in TypeScript, `x::` in Rust.
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"x\"]\n"
    ));
    repo.write("src/a.rs", "use x::y;\nuse xy::z;\n");
    repo.write(
        "src/b.ts",
        "import a from \"x/y\";\nimport b from \"x.y\";\nimport c from \"x::y\";\nimport d from \"xy/z\";\n",
    );
    repo.write("src/C.java", "import x.y;\nimport xy.z;\n");

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        flagged(&output),
        BTreeSet::from([
            ("src/a.rs".to_owned(), 1),
            ("src/b.ts".to_owned(), 1),
            ("src/C.java".to_owned(), 1),
        ])
    );
}

#[test]
fn a_banned_name_in_the_path_of_a_file_in_a_layer_is_not_an_import() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"sqlx\"]\n"
    ));
    repo.write("src/sqlx/mod.rs", "use sqlx::Pool;\n");
    repo.write("src/other.rs", "pub fn f() {}\n");

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        flagged(&output),
        BTreeSet::from([("src/sqlx/mod.rs".to_owned(), 1)])
    );
}

// The fingerprint: the rule, the file, the function around the import and the name.

fn fingerprints(output: &Output) -> Vec<String> {
    findings(output)
        .iter()
        .map(|finding| finding["fingerprint"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_fingerprint_is_made_from_the_rule_the_file_the_function_and_the_name() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"sqlx\"]\n"
    ));
    repo.write(
        "src/a.rs",
        "use sqlx::Pool;\n\nfn load() {\n    sqlx::query(\"x\");\n}\n\nfn save() {\n    sqlx::query(\"x\");\n}\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        fingerprints(&output),
        [
            // printf 'no-banned-package-import\0src/a.rs\0\0sqlx::Pool' | shasum -a 256
            "a6102548ca7842ad994608a4904bd479d5260d73c9907121d9026efb4e3d9f8a",
            // printf 'no-banned-package-import\0src/a.rs\0load\0sqlx::query' | shasum -a 256
            "f8dc78009789baca9a08bf47120452877d64acec604b69729275e7e97f0da09d",
            // printf 'no-banned-package-import\0src/a.rs\0save\0sqlx::query' | shasum -a 256
            "67c7223dcdcbcfdfd52b2f2c80707cbdf4293779b90b1959a782045fdbc93825",
        ]
    );
}

#[test]
fn the_fingerprint_of_a_typescript_import_holds_the_function_around_it() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"lodash\"]\n"
    ));
    repo.write(
        "src/a.ts",
        "function load() {\n  return require(\"lodash\");\n}\n\nfunction save() {\n  return require(\"lodash\");\n}\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        fingerprints(&output),
        [
            // printf 'no-banned-package-import\0src/a.ts\0load\0lodash' | shasum -a 256
            "4fd032f21a1f83a9a27ca83ff56ce08f4b8a13c62f3f98f3a5a9436f7dcba1fc",
            // printf 'no-banned-package-import\0src/a.ts\0save\0lodash' | shasum -a 256
            "e360881de8e79c734631d67b7655145c2a6dfd238198cab2bfea946087cdf38b",
        ]
    );
}

// The part of the line that a finding underlines: the name, and nothing around it.

#[test]
fn the_full_format_underlines_the_name_of_a_rust_path_in_a_group_and_a_typescript_string() {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = [\"tokio\", \"lodash\"]\n"
    ));
    repo.write("src/a.rs", "use tokio::{io, sync::mpsc};\n");
    repo.write("src/b.ts", "import fp from \"lodash/fp\";\n");

    let output = repo.check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    // The item `sync::mpsc` of the group starts at column 17 and is 10 characters wide, and the
    // string `lodash/fp` starts at column 17 and is 9 wide.
    let underline = |carets: usize| format!("  | {}{}\n", " ".repeat(16), "^".repeat(carets));
    assert!(
        text.contains(&format!(
            "1 | use tokio::{{io, sync::mpsc}};\n{}",
            underline(10)
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!(
            "1 | import fp from \"lodash/fp\";\n{}",
            underline(9)
        )),
        "{text}"
    );
}

// An `allow` comment.

#[test]
fn an_allow_with_a_reason_suppresses_one_finding_and_the_summary_counts_it() {
    let repo = Repo::example("rust");
    repo.write(
        "src/domain/random.rs",
        "// proctor: allow no-banned-package-import: the seed comes from the OS, and moves in the next ticket\nuse rand::Rng;\nuse rand::rngs::OsRng;\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let random: Vec<(u64, bool)> = findings(&output)
        .iter()
        .filter(|finding| finding["path"] == "src/domain/random.rs")
        .map(|finding| {
            (
                finding["line"].as_u64().unwrap(),
                finding["allowed"] == true,
            )
        })
        .collect();
    assert_eq!(random, [(2, true), (3, false)]);
    assert!(
        stderr(&output).contains(", 1 allowed, "),
        "{}",
        stderr(&output)
    );
}

// One L3 finding in each output format.

/// A repository with one layer that bans `jakarta.persistence`, and a Java file that imports it
/// in line 3, column 8.
fn finding_repo() -> Repo {
    let repo = Repo::with_config(&format!(
        "[rules]\n{SLUG} = \"required\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nbanned-packages = [\"jakarta.persistence\"]\n"
    ));
    repo.write(
        "src/domain/Order.java",
        "package orders;\n\nimport jakarta.persistence.Entity;\n\nclass Order {}\n",
    );
    repo
}

#[test]
fn the_concise_format_of_a_banned_package_import() {
    let output = finding_repo().check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "src/domain/Order.java:3:8: required L3[no-banned-package-import] layer `domain` imports `jakarta.persistence.Entity`, and its `banned-packages` list names `jakarta.persistence`; fix: keep `jakarta.persistence` out of this layer, and use it from a layer that may\n"
    );
}

#[test]
fn the_full_format_of_a_banned_package_import() {
    let output = finding_repo().check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
error[L3]: layer `domain` imports `jakarta.persistence.Entity`, and its `banned-packages` list names `jakarta.persistence`
 --> src/domain/Order.java:3:8
  |
3 | import jakarta.persistence.Entity;
  |        ^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: keep `jakarta.persistence` out of this layer, and use it from a layer that may
see: proctor explain no-banned-package-import

"
    );
}

#[test]
fn the_jsonl_format_of_a_banned_package_import() {
    let output = finding_repo().check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let lines: Vec<Value> = stdout(&output)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines,
        [json!({
            "schema": "proctor.finding/1",
            "rule": "no-banned-package-import",
            "code": "L3",
            "level": "required",
            "path": "src/domain/Order.java",
            "line": 3,
            "column": 8,
            "message": "layer `domain` imports `jakarta.persistence.Entity`, and its `banned-packages` list names `jakarta.persistence`",
            "fix": "keep `jakarta.persistence` out of this layer, and use it from a layer that may",
            // printf 'no-banned-package-import\0src/domain/Order.java\0\0jakarta.persistence.Entity' | shasum -a 256
            "fingerprint": "c706c89abf69649ac63e6241776ab48670da81ce91eb39c14e79488b67bdb0c0",
        })]
    );
}

#[test]
fn the_agent_format_of_a_banned_package_import_names_no_allow_and_no_proctor_folder() {
    let output = finding_repo().check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        "\
L3 no-banned-package-import (required) at src/domain/Order.java:3:8
fact: this file is in layer `domain`, which must not use `jakarta.persistence`
code: import jakarta.persistence.Entity;
fix: take the framework out of this file: keep plain types here, and put the code that needs the framework in a layer that may use it; if the task can't be done without it, say so in your report
"
    );
    assert!(!text.contains("allow"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

#[test]
fn the_sarif_format_of_a_banned_package_import() {
    let output = finding_repo().check(&["--format", "sarif"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let log: Value = serde_json::from_str(&stdout(&output)).unwrap();
    let run = &log["runs"][0];
    assert_eq!(
        run["results"],
        json!([{
            "ruleId": "no-banned-package-import",
            "level": "error",
            "message": {
                "text": "layer `domain` imports `jakarta.persistence.Entity`, and its `banned-packages` list names `jakarta.persistence`; fix: keep `jakarta.persistence` out of this layer, and use it from a layer that may"
            },
            "locations": [{
                "physicalLocation": {
                    "artifactLocation": { "uri": "src/domain/Order.java", "uriBaseId": "%SRCROOT%" },
                    "region": { "startLine": 3, "startColumn": 8, "endLine": 3, "endColumn": 34 }
                }
            }],
            "partialFingerprints": { "proctorFingerprint/v1": "c706c89abf69649ac63e6241776ab48670da81ce91eb39c14e79488b67bdb0c0" }
        }])
    );
    let rule = run["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == SLUG)
        .unwrap();
    let explain = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", SLUG])
        .output()
        .unwrap();
    assert_eq!(rule["help"]["text"], stdout(&explain));
}

// The facts of the rule and the pack.

fn explain(name: &str) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap()
}

#[test]
fn explain_prints_the_pack_edition_and_recommended_level_of_the_rule() {
    let output = explain(SLUG);

    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    assert!(
        text.starts_with(
            "pack: layers (edition 3); recommended level: required\n\n# no-banned-package-import (L3)\n"
        ),
        "{text}"
    );
}

// The map: the key `banned-packages`.

#[test]
fn a_wrong_banned_packages_key_stops_the_run_at_every_level_whether_or_not_l3_runs() {
    // The map is checked whenever `[layers]` exists, as the other keys of a layer are.
    let repo = Repo::with_config(
        "[layers.domain]\npaths = [\"src/**\"]\nmay-import = []\nbanned-packages = \"sqlx\"\n",
    );
    repo.write("src/a.rs", "pub fn f() {}\n");

    let output = repo.check(&[]);

    assert_stops(&output, &["layers.domain.banned-packages"]);
}

// The trial, and the "waiting" line (test 3 and, for the line, test 5).

/// The pack `layers` at `reviewed`, with `[layers]` of two layers of Rust files, where `domain`
/// imports `shared` (so L1 and L2 see an import that leads to a file) and, when `banned` is
/// given, bans it.
fn pack_repo(reviewed: u32, banned: Option<&str>) -> Repo {
    let list = banned.map_or_else(String::new, |list| format!("banned-packages = {list}\n"));
    let repo = Repo::with_config(&format!(
        "[packs]\nlayers = {{ level = \"required\", reviewed = {reviewed} }}\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = [\"shared\"]\n{list}\n[layers.shared]\npaths = [\"src/shared/**\"]\nmay-import = []\n"
    ));
    repo.write(
        "src/domain/order.rs",
        "use crate::shared::money::Money;\nuse sqlx::Pool;\n",
    );
    repo.write("src/shared/money.rs", "pub struct Money;\n");
    repo.write("src/shared/mod.rs", "pub mod money;\n");
    repo.write("src/lib.rs", "pub mod domain;\npub mod shared;\n");
    repo
}

const WAITING_LINE: &str = "proctor: layers: no-banned-package-import is on trial and isn't running yet; it needs banned-packages in at least one layer";

#[test]
fn with_layers_reviewed_at_2_and_no_banned_packages_l3_does_not_run_the_run_is_not_an_error_and_a_line_says_what_it_needs()
 {
    let repo = pack_repo(2, None);
    repo.write("src/lib.rs", "pub mod domain;\npub mod shared;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let waiting: Vec<String> = stderr(&output)
        .lines()
        .filter(|line| line.contains("isn't running yet"))
        .map(str::to_owned)
        .collect();
    assert_eq!(waiting, [WAITING_LINE]);
    assert_eq!(repo.log_lines(), Vec::<String>::new());
}

#[test]
fn the_waiting_line_comes_after_the_note_of_the_trial() {
    let output = pack_repo(2, None).check(&[]);

    let text = stderr(&output);
    let lines: Vec<&str> = text.lines().collect();
    let note = lines
        .iter()
        .position(|line| {
            line.starts_with("proctor: layers is at edition 4 and you reviewed edition 2.")
        })
        .unwrap();
    let waiting = lines.iter().position(|line| *line == WAITING_LINE).unwrap();
    assert!(note < waiting, "{text}");
}

#[test]
fn with_the_agent_format_the_waiting_line_is_not_printed() {
    let output = pack_repo(2, None).check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !stderr(&output).contains("isn't running yet"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("On trial"), "{}", stderr(&output));
}

#[test]
fn with_layers_reviewed_at_1_both_l2_and_l3_are_on_trial_and_l3_waits_for_its_list() {
    let output = pack_repo(1, None).check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stderr(&output);
    assert!(
        text.contains("On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle, no-banned-package-import."),
        "{text}"
    );
    assert!(text.contains(WAITING_LINE), "{text}");
}

#[test]
fn with_layers_reviewed_at_2_and_a_list_l3_runs_on_trial_its_findings_are_in_the_log_and_not_printed()
 {
    let repo = pack_repo(2, Some("[\"sqlx\"]"));

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        !stderr(&output).contains("isn't running yet"),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle for Java, no-banned-package-import. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"),
        "{}",
        stderr(&output)
    );
    let log = repo.log_lines();
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(
        log[0].contains("\"rule\":\"no-banned-package-import\""),
        "{log:?}"
    );
    assert!(log[0].contains("\"level\":\"report-only\""), "{log:?}");
}

#[test]
fn include_report_only_prints_the_findings_of_l3_on_trial_and_the_exit_is_still_0() {
    let output =
        pack_repo(2, Some("[\"sqlx\"]")).check(&["--format", "concise", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "src/domain/order.rs:2:5: report-only L3[no-banned-package-import] layer `domain` imports `sqlx::Pool`, and its `banned-packages` list names `sqlx`; fix: keep `sqlx` out of this layer, and use it from a layer that may\n"
    );
}

#[test]
fn moving_reviewed_to_3_makes_l3_run_at_its_level_and_the_trial_note_goes() {
    let output = pack_repo(3, Some("[\"sqlx\"]")).check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(": required L3[no-banned-package-import] "),
        "{}",
        stdout(&output)
    );
    // L3 left the trial; only Java in L1 and L2 is still on it, until `reviewed` is 4.
    assert!(
        stderr(&output).contains(
            "On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle for Java. See its findings"
        ),
        "{}",
        stderr(&output)
    );
}

#[test]
fn with_reviewed_at_3_and_no_list_l3_is_asked_for_and_the_row_stops_the_run() {
    let output = pack_repo(3, None).check(&[]);

    assert_stops(&output, &["no layer has a `banned-packages` list"]);
}

#[test]
fn on_trial_with_a_dead_entry_l3_does_not_run_and_the_run_goes_on_with_no_line_about_it() {
    // A rule on trial never stops the run, and its waiting is a need of its own.
    let output = pack_repo(2, Some("[\"sqlx\", \"dead\"]")).check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        !stderr(&output).contains("isn't running yet"),
        "{}",
        stderr(&output)
    );
    assert!(
        !stderr(&output).contains("matches no import"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_rules_line_with_report_only_is_not_a_trial_so_the_missing_list_stops_the_run() {
    let repo = pack_repo(2, None);
    let config = repo.read(".proctor/config.toml");
    repo.write(
        ".proctor/config.toml",
        &format!("[rules]\n{SLUG} = \"report-only\"\n\n{config}"),
    );

    let output = repo.check(&[]);

    assert_stops(&output, &["no layer has a `banned-packages` list"]);
}

#[test]
fn a_rules_line_with_off_beats_the_pack_so_l3_runs_nothing_and_no_line_names_it() {
    let repo = pack_repo(2, None);
    let config = repo.read(".proctor/config.toml");
    repo.write(
        ".proctor/config.toml",
        &format!("[rules]\n{SLUG} = \"off\"\n\n{config}"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        lines_naming_the_rule(&output).is_empty(),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_rules_line_with_required_makes_l3_run_even_when_the_pack_is_reviewed_at_2() {
    let repo = pack_repo(2, Some("[\"sqlx\"]"));
    let config = repo.read(".proctor/config.toml");
    repo.write(
        ".proctor/config.toml",
        &format!("[rules]\n{SLUG} = \"required\"\n\n{config}"),
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(": required L3[no-banned-package-import] "),
        "{}",
        stdout(&output)
    );
}

#[test]
fn l1_and_l3_run_together_and_the_count_line_is_printed_for_l1() {
    let repo = pack_repo(3, Some("[\"sqlx\"]"));

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("proctor: 1 imports: 1 to another layer, 0 inside one layer, 0 to no layer, 0 not followed"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn the_pack_in_proctor_packs_lists_l3_on_trial_for_a_repository_that_reviewed_2() {
    let repo = pack_repo(2, None);

    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("packs")
        .env("XDG_STATE_HOME", repo.state.path())
        .current_dir(repo.dir.path())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).contains("layers (edition 4): a repository that names its layers"),
        "{}",
        stdout(&output)
    );
    assert!(
        stdout(&output)
            .contains("on trial: no-undeclared-layer-import (Java), no-layer-cycle (Java), no-banned-package-import"),
        "{}",
        stdout(&output)
    );
}
