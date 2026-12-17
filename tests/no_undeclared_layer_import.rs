//! Black-box tests of L1 `no-undeclared-layer-import` (docs/design/layers.md, "L1
//! `no-undeclared-layer-import`" and "How boundary rules are tested").
//!
//! The example repositories under `src/rules/no_undeclared_layer_import/examples/` are the rule's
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

const SLUG: &str = "no-undeclared-layer-import";

/// The words of a finding whose target is in another layer, for the layers `from` and `to`.
fn another_layer(from: &str, to: &str) -> String {
    format!(
        "layer `{from}` imports layer `{to}`, which isn't in its `may-import` list; fix: remove the dependency, or have `{to}` call `{from}`"
    )
}

/// The words of a finding whose target is the file `file`, in no layer.
fn no_layer(from: &str, file: &str) -> String {
    format!(
        "layer `{from}` imports `{file}`, which is in no layer; fix: import from a layer that `{from}` may use, or put that file in a layer"
    )
}

/// One line of the `concise` format for a required L1 finding.
fn concise(place: &str, words: &str) -> String {
    format!("{place}: required L1[{SLUG}] {words}\n")
}

/// The folder of the example repository of `language`.
fn example_dir(language: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/rules/no_undeclared_layer_import/examples")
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

/// The place (file and line) of each L1 finding of a `jsonl` output.
fn flagged(output: &Output) -> BTreeSet<(String, usize)> {
    stdout(output)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|finding| finding["rule"] == SLUG)
        .map(|finding| {
            (
                finding["path"].as_str().unwrap().to_owned(),
                usize::try_from(finding["line"].as_u64().unwrap()).unwrap(),
            )
        })
        .collect()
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
    assert_flags_exactly_the_marked_lines("rust", 12);
}

#[test]
fn the_typescript_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("typescript", 17);
}

/// What `--format concise` prints for the Rust example repository. Each line was read against
/// its marked line: the column where the path starts, and the layer or file that the path names.
fn rust_example_concise() -> String {
    [
        concise("src/domain/order.rs:14:5", &another_layer("domain", "web")),
        concise("src/domain/order.rs:19:5", &another_layer("domain", "web")),
        concise(
            "src/domain/order.rs:24:5",
            &no_layer("domain", "src/bridge.rs"),
        ),
        concise(
            "src/domain/order.rs:25:5",
            &no_layer("domain", "src/generated/schema.rs"),
        ),
        concise(
            "src/domain/order.rs:27:5",
            &no_layer("domain", "src/domain/legacy/mod.rs"),
        ),
        concise("src/domain/order.rs:30:17", &another_layer("domain", "web")),
        concise("src/domain/order.rs:33:5", &another_layer("domain", "web")),
        concise("src/lib.rs:11:9", &another_layer("root", "web")),
        concise("src/lib.rs:12:5", &another_layer("root", "web")),
        concise("src/main.rs:2:5", &no_layer("wiring", "src/bridge.rs")),
        concise("src/web/handlers.rs:5:5", &no_layer("web", "src/bridge.rs")),
        concise(
            "tools/src/report.rs:2:5",
            &no_layer("tools", "tools/src/lib.rs"),
        ),
    ]
    .concat()
}

/// What `--format concise` prints for the TypeScript example repository. The column of a
/// finding is the first character of the string, after its opening quote.
fn typescript_example_concise() -> String {
    let web = another_layer("domain", "web");
    [
        // The alias `@/*` of `site/tsconfig.json` leads to the `src/` folder of another package.
        concise("site/page.ts:7:23", &another_layer("site", "web")),
        concise(
            "src/app/main.ts:2:25",
            &no_layer("app", "src/bridge/session.ts"),
        ),
        // The alias `@/*` of the top `tsconfig.json` is `src/*`.
        concise("src/domain/aliased.ts:9:26", &web),
        concise(
            "src/domain/aliased.ts:10:25",
            &no_layer("domain", "src/bridge/session.ts"),
        ),
        concise("src/domain/order.ts:13:26", &web),
        concise("src/domain/order.ts:14:9", &web),
        concise("src/domain/order.ts:15:23", &web),
        concise("src/domain/order.ts:16:28", &web),
        concise("src/domain/order.ts:17:26", &web),
        concise("src/domain/order.ts:18:22", &web),
        concise("src/domain/order.ts:19:22", &web),
        concise("src/domain/order.ts:21:23", &web),
        concise(
            "src/domain/order.ts:24:25",
            &no_layer("domain", "src/bridge/session.ts"),
        ),
        concise(
            "src/domain/order.ts:25:22",
            &no_layer("domain", "src/generated/schema.ts"),
        ),
        concise(
            "src/domain/order.ts:27:23",
            &no_layer("domain", "src/vendor/tool.js"),
        ),
        concise(
            "src/domain/order.ts:29:25",
            &no_layer("domain", "src/domain/legacy/ledger.ts"),
        ),
        concise("src/domain/widget.tsx:3:26", &web),
    ]
    .concat()
}

#[test]
fn a_copy_of_the_rust_example_reports_every_marked_line_with_its_layers_and_exits_1() {
    let repo = Repo::example("rust");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), rust_example_concise());
}

#[test]
fn a_copy_of_the_typescript_example_reports_every_marked_line_with_its_layers_and_exits_1() {
    let repo = Repo::example("typescript");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), typescript_example_concise());
}

#[test]
fn with_each_marked_statement_deleted_the_examples_report_nothing_and_exit_0() {
    for language in ["rust", "typescript"] {
        let repo = Repo::example(language);
        repo.delete_marked_lines();
        assert!(repo.marked().is_empty());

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

#[test]
fn an_allow_with_a_reason_on_a_marked_line_suppresses_that_finding_and_the_summary_counts_it() {
    let repo = Repo::example("rust");
    let order = repo.read("src/domain/order.rs");
    // One comment on the line before a `use` line, and one on the line before the bad path
    // of a multi-line `use` group.
    let order = order
        .replacen(
            "use crate::web::Session; // proctor: expect",
            "// proctor: allow no-undeclared-layer-import: the session moves to domain next\nuse crate::web::Session;",
            1,
        )
        .replacen(
            "    web::handlers::Handler, // proctor: expect",
            "    // proctor: allow no-undeclared-layer-import: the handler moves next\n    web::handlers::Handler,",
            1,
        );
    repo.write("src/domain/order.rs", &order);

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    // An allowed finding is still written to `jsonl`, so every line that was marked is there.
    let mut was_marked = repo.marked();
    let _ = was_marked.insert(("src/domain/order.rs".to_owned(), 15));
    let _ = was_marked.insert(("src/domain/order.rs".to_owned(), 21));
    assert_eq!(flagged(&output), was_marked);
    let allowed: Vec<(u64, String)> = stdout(&output)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|finding| finding["allowed"] == true)
        .map(|finding| {
            (
                finding["line"].as_u64().unwrap(),
                finding["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        allowed,
        [
            (15, "the session moves to domain next".to_owned()),
            (21, "the handler moves next".to_owned())
        ]
    );
    assert!(
        stderr(&output).contains(", 2 allowed, "),
        "{}",
        stderr(&output)
    );

    let concise = repo.check(&["--format", "concise"]);
    assert!(
        !stdout(&concise).contains("order.rs:15:"),
        "{}",
        stdout(&concise)
    );
    assert!(
        !stdout(&concise).contains("order.rs:21:"),
        "{}",
        stdout(&concise)
    );
}

/// Two layers, `domain` (`src/domain/**`), which may import nothing, and `web` (`src/web.rs`),
/// which may import `domain`, with the layers pack on, then `extra`.
fn two_layers(extra: &str) -> String {
    format!(
        "[packs]\nlayers = {{ level = \"required\", reviewed = 1 }}\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web.rs\"]\nmay-import = [\"domain\"]\n{extra}"
    )
}

/// A repository of two layers whose one finding is `use crate::web::Session;` on line 3 of
/// `src/domain/order.rs`.
fn one_finding_repo() -> Repo {
    let repo = Repo::with_config(&two_layers(""));
    repo.write("src/lib.rs", "mod domain;\nmod web;\n");
    repo.write("src/domain/mod.rs", "pub mod order;\n");
    repo.write(
        "src/domain/order.rs",
        "//! Orders.\n\nuse crate::web::Session;\n\npub struct Order;\n",
    );
    repo.write(
        "src/web.rs",
        "use crate::domain::order::Order;\npub struct Session;\n",
    );
    repo
}

#[test]
fn a_file_that_check_exclude_skips_is_never_the_source_of_a_finding_and_an_import_of_it_is_judged_by_its_path()
 {
    let repo = Repo::with_config(&two_layers("\n[check]\nexclude = [\"src/web.rs\"]\n"));
    repo.write("src/lib.rs", "mod domain;\nmod web;\n");
    repo.write("src/domain/mod.rs", "use crate::web::Session;\n");
    // `src/web.rs` is in `web`, which may not import `src/lib.rs`, a file in no layer.
    repo.write("src/web.rs", "use crate::Error;\npub struct Session;\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        concise("src/domain/mod.rs:1:5", &another_layer("domain", "web"))
    );
}

#[test]
fn an_import_of_a_javascript_file_is_judged_by_the_layer_of_its_path() {
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n",
    );
    repo.write(
        "src/domain/order.ts",
        "import { a } from \"../web/a.js\";\nimport { b } from \"./b.js\";\n",
    );
    repo.write("src/domain/b.js", "export const b = 1;\n");
    repo.write("src/web/a.js", "export const a = 1;\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        concise("src/domain/order.ts:1:20", &another_layer("domain", "web"))
    );
}

#[test]
fn with_the_layers_pack_off_no_layer_import_is_flagged() {
    let repo = one_finding_repo();
    let config = two_layers("").replace(
        "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n",
        "",
    );
    repo.write(".proctor/config.toml", &config);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_rules_line_turns_the_rule_on_at_its_level_without_the_pack() {
    let repo = one_finding_repo();
    let config = two_layers("\n[rules]\nno-undeclared-layer-import = \"flagged\"\n").replace(
        "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n",
        "",
    );
    repo.write(".proctor/config.toml", &config);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "src/domain/order.rs:3:5: flagged L1[{SLUG}] {}\n",
            another_layer("domain", "web")
        )
    );
}

// Test 4: one L1 finding in each output format.

#[test]
fn the_concise_format_of_one_finding() {
    let output = one_finding_repo().check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "src/domain/order.rs:3:5: required L1[no-undeclared-layer-import] layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`\n"
    );
}

#[test]
fn the_full_format_of_one_finding() {
    let output = one_finding_repo().check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
error[L1]: layer `domain` imports layer `web`, which isn't in its `may-import` list
 --> src/domain/order.rs:3:5
  |
3 | use crate::web::Session;
  |     ^^^^^^^^^^^^^^^^^^^
  |
help: remove the dependency, or have `web` call `domain`
see: proctor explain no-undeclared-layer-import

"
    );
}

#[test]
fn the_jsonl_format_of_one_finding() {
    let output = one_finding_repo().check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let line: Value = serde_json::from_str(stdout(&output).trim_end()).unwrap();
    assert_eq!(
        line,
        json!({
            "schema": "proctor.finding/1",
            "rule": "no-undeclared-layer-import",
            "code": "L1",
            "level": "required",
            "path": "src/domain/order.rs",
            "line": 3,
            "column": 5,
            "message": "layer `domain` imports layer `web`, which isn't in its `may-import` list",
            "fix": "remove the dependency, or have `web` call `domain`",
            // printf 'no-undeclared-layer-import\0src/domain/order.rs\0\0crate::web::Session' | shasum -a 256
            "fingerprint": "0062cdbe4910f4820653d10dc02de8fc04a47b58b7cf52314adebb8497ac52cb",
        })
    );
}

#[test]
fn the_agent_format_of_one_finding_names_no_allow_and_no_proctor_folder() {
    let output = one_finding_repo().check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        "\
L1 no-undeclared-layer-import (required) at src/domain/order.rs:3:5
fact: this file is in layer `domain`, which must not depend on layer `web`
code: use crate::web::Session;
fix: remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report
"
    );
    assert!(!text.contains("allow"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

#[test]
fn the_agent_format_of_a_finding_whose_target_is_in_no_layer_names_no_allow_and_no_proctor_folder()
{
    let repo = one_finding_repo();
    repo.write(
        "src/domain/order.rs",
        "//! Orders.\n\nuse crate::bridge::Session;\n",
    );
    repo.write("src/bridge.rs", "pub struct Session;\n");

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        "\
L1 no-undeclared-layer-import (required) at src/domain/order.rs:3:5
fact: this file is in layer `domain`, and it imports `src/bridge.rs`, which belongs to no layer
code: use crate::bridge::Session;
fix: depend on code in a layer that `domain` may use; if the code needs a new place, say so in your report
"
    );
    assert!(!text.contains("allow"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

#[test]
fn the_sarif_format_of_one_finding() {
    let output = one_finding_repo().check(&["--format", "sarif"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let log: Value = serde_json::from_str(&stdout(&output)).unwrap();
    let run = &log["runs"][0];
    assert_eq!(
        run["results"],
        json!([{
            "ruleId": "no-undeclared-layer-import",
            "level": "error",
            "message": {
                "text": "layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`"
            },
            "locations": [{
                "physicalLocation": {
                    "artifactLocation": { "uri": "src/domain/order.rs", "uriBaseId": "%SRCROOT%" },
                    "region": {
                        "startLine": 3,
                        "startColumn": 5,
                        "endLine": 3,
                        "endColumn": 24
                    }
                }
            }],
            "partialFingerprints": {
                "proctorFingerprint/v1": "0062cdbe4910f4820653d10dc02de8fc04a47b58b7cf52314adebb8497ac52cb"
            }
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
            "pack: layers (edition 1); recommended level: required\n\n# no-undeclared-layer-import (L1)\n"
        ),
        "{text}"
    );
}

#[test]
fn explain_layers_prints_the_pack_with_its_rule() {
    let output = explain("layers");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stdout(&output),
        "\
layers (edition 3): a repository that names its layers
  needs: [layers]

rules:
  L1 no-undeclared-layer-import: recommended level required, edition 1
  L2 no-layer-cycle: recommended level required, edition 2
  L3 no-banned-package-import: recommended level required, edition 3

naming mark of `proctor layers draft`:
  An entry of a may-import list gets the mark \"a layer named `X` doesn't usually import one named `Y`\" when the folder of the importing layer is named one of:
    domain, model, entities
  and the folder of the imported layer is named one of:
    web, api, http, ui, cli, controllers, handlers, db, storage, persistence, infrastructure, infra
  A folder name must match a whole name, in any letter case. The mark asks a question: the arrow stays in the list.
"
    );
}

// The fingerprint and the place of a finding.

/// The `fingerprint` and the `column` of each finding of a `jsonl` output, in order.
fn fingerprints(output: &Output) -> Vec<(String, u64)> {
    stdout(output)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|finding| {
            (
                finding["fingerprint"].as_str().unwrap().to_owned(),
                finding["column"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn the_fingerprint_of_a_rust_import_in_a_function_holds_the_name_of_the_function() {
    let repo = one_finding_repo();
    repo.write(
        "src/domain/order.rs",
        "//! Orders.\n\nfn run() {\n    let _ = crate::web::Session;\n}\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        fingerprints(&output),
        [(
            // printf 'no-undeclared-layer-import\0src/domain/order.rs\0run\0crate::web::Session' | shasum -a 256
            "a285755bafee52a2c2a8cc5b88d3fc0be45ca7f7a58dd8c64fad1de0d3a1818a".to_owned(),
            13
        )]
    );
}

/// A repository of two TypeScript layers: `domain`, which may import nothing, and `web`.
fn typescript_repo(order: &str) -> Repo {
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n",
    );
    repo.write("src/domain/order.ts", order);
    repo.write("src/web/session.ts", "export class Session {}\n");
    repo
}

#[test]
fn the_fingerprint_of_a_typescript_import_in_a_function_holds_the_name_of_the_function() {
    let repo = typescript_repo("function load() {\n  return import(\"../web/session\");\n}\n");

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        fingerprints(&output),
        [(
            // printf 'no-undeclared-layer-import\0src/domain/order.ts\0load\0../web/session' | shasum -a 256
            "41df4a310886a5a4aaf1645c51aa1b3799bb7831a38765ba16d223cbe0eb7c93".to_owned(),
            18
        )]
    );
}

#[test]
fn the_fingerprint_of_an_aliased_import_holds_the_string_as_written() {
    let repo = typescript_repo("function load() {\n  return import(\"@/web/session\");\n}\n");
    repo.write(
        "tsconfig.json",
        "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"./src/*\"] } } }\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        fingerprints(&output),
        [(
            // printf 'no-undeclared-layer-import\0src/domain/order.ts\0load\0@/web/session' | shasum -a 256
            "4733d5ceda44744841b6fd35590f1d294994ef1efc20f8a69568d777c2b78d0d".to_owned(),
            18
        )]
    );
}

#[test]
fn a_bare_import_under_the_base_url_of_a_tsconfig_with_no_paths_is_followed() {
    let repo = typescript_repo("import { Session } from \"web/session\";\n");
    repo.write(
        "tsconfig.json",
        "{ \"compilerOptions\": { \"baseUrl\": \"src\" } }\n",
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        concise("src/domain/order.ts:1:26", &another_layer("domain", "web"))
    );
}

#[test]
fn the_same_bare_import_with_no_tsconfig_is_a_library_so_no_import_leads_to_a_file() {
    let repo = typescript_repo("import { Session } from \"web/session\";\n");

    let output = repo.check(&["--format", "concise"]);

    // The only import leads to no file, so the rule would see nothing and the run stops.
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_full_format_underlines_the_string_of_a_typescript_import() {
    let repo = typescript_repo("import { Session } from \"../web/session\";\n");

    let output = repo.check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
error[L1]: layer `domain` imports layer `web`, which isn't in its `may-import` list
 --> src/domain/order.ts:1:26
  |
1 | import { Session } from \"../web/session\";
  |                          ^^^^^^^^^^^^^^
  |
help: remove the dependency, or have `web` call `domain`
see: proctor explain no-undeclared-layer-import

"
    );
}

#[test]
fn the_full_format_underlines_the_item_of_a_use_group_and_not_the_whole_group() {
    let repo = one_finding_repo();
    repo.write(
        "src/domain/order.rs",
        "//! Orders.\n\nuse crate::{web::Session, domain::order};\n",
    );

    let output = repo.check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
error[L1]: layer `domain` imports layer `web`, which isn't in its `may-import` list
 --> src/domain/order.rs:3:13
  |
3 | use crate::{web::Session, domain::order};
  |             ^^^^^^^^^^^^
  |
help: remove the dependency, or have `web` call `domain`
see: proctor explain no-undeclared-layer-import

"
    );
}
