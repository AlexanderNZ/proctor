//! Black-box tests of L2 `no-layer-cycle` (docs/design/layers.md, "L2 `no-layer-cycle`", "How
//! boundary rules are tested" and "The pack's own behaviour", tests 1, 2, 5 and 8).
//!
//! The example repositories under `src/rules/no_layer_cycle/examples/` are the rule's tests:
//! each one is copied into a throwaway git repository, with its `config.toml` as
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

const SLUG: &str = "no-layer-cycle";

/// The note about the rules on trial, for the pack `layers` reviewed at edition 1: L2 and L3.
const TRIAL_NOTE: &str = "proctor: layers is at edition 4 and you reviewed edition 1. On trial, running report-only: no-layer-cycle, no-banned-package-import. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4";

/// The words of a finding for the arrow from `from` to `to`, and the way back `cycle`.
fn arrow(from: &str, to: &str, cycle: &str) -> String {
    format!(
        "layer `{from}` imports layer `{to}`, and `{to}` leads back to it: {cycle}; fix: make one of these layers depend on the other, never both ways"
    )
}

/// One line of the `concise` format for a required L2 finding.
fn concise(place: &str, words: &str) -> String {
    format!("{place}: required L2[{SLUG}] {words}\n")
}

/// The folder of the example repository of `language`.
fn example_dir(language: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/rules/no_layer_cycle/examples")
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

/// The place (file and line) of each L2 finding of a `jsonl` output.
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
    assert_flags_exactly_the_marked_lines("rust", 5);
}

#[test]
fn the_typescript_example_repository_flags_exactly_its_marked_lines() {
    assert_flags_exactly_the_marked_lines("typescript", 5);
}

#[test]
fn a_copy_of_the_rust_example_reports_every_marked_line_with_its_circle_and_exits_1() {
    let repo = Repo::example("rust");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise(
                "src/api/handler.rs:9:5",
                &arrow("api", "service", "api → service → store → api")
            ),
            concise(
                "src/billing/invoice.rs:4:5",
                &arrow("billing", "pricing", "billing → pricing → billing")
            ),
            concise(
                "src/pricing/rate.rs:4:18",
                &arrow("pricing", "billing", "pricing → billing → pricing")
            ),
            concise(
                "src/service/run.rs:5:13",
                &arrow("service", "store", "service → store → api → service")
            ),
            concise(
                "src/store/table.rs:3:5",
                &arrow("store", "api", "store → api → service → store")
            ),
        ]
        .concat()
    );
}

#[test]
fn a_copy_of_the_typescript_example_reports_every_marked_line_with_its_circle_and_exits_1() {
    let repo = Repo::example("typescript");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise(
                "src/api/handler.ts:8:21",
                &arrow("api", "service", "api → service → store → api")
            ),
            concise(
                "src/billing/invoice.ts:4:34",
                &arrow("billing", "pricing", "billing → pricing → billing")
            ),
            concise(
                "src/pricing/rate.ts:3:26",
                &arrow("pricing", "billing", "pricing → billing → pricing")
            ),
            concise(
                "src/service/run.ts:4:22",
                &arrow("service", "store", "service → store → api → service")
            ),
            concise(
                "src/store/table.ts:3:24",
                &arrow("store", "api", "store → api → service → store")
            ),
        ]
        .concat()
    );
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
fn the_example_circles_are_found_with_l1_on_too_and_l1_flags_only_what_is_not_on_a_list_or_in_no_layer()
 {
    let repo = Repo::example("rust");
    let config = repo
        .read(".proctor/config.toml")
        .replace("no-undeclared-layer-import = \"off\"\n", "");
    repo.write(".proctor/config.toml", &config);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    let l2: Vec<&str> = text.lines().filter(|line| line.contains("L2[")).collect();
    let l1: Vec<&str> = text.lines().filter(|line| line.contains("L1[")).collect();
    assert_eq!(l2.len(), 5, "{text}");
    // `src/lib.rs` and `src/bridge.rs` are files in no layer that a layer imports, and `pricing`
    // doesn't list `billing`. Every arrow of the three circles is on a list or has no L1 finding
    // of its own but this one.
    assert_eq!(l1.len(), 3, "{text}");
    assert!(l1[0].starts_with("src/api/handler.rs:4:5: "), "{text}");
    assert!(l1[1].starts_with("src/pricing/rate.rs:4:18: "), "{text}");
    assert!(l1[2].starts_with("src/report/summary.rs:6:5: "), "{text}");
}

// Which import is flagged, and the way back.

const TWO_LAYERS: &str = "[packs]\nlayers = { level = \"required\", reviewed = 2 }\n\n[rules]\nno-undeclared-layer-import = \"off\"\n\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = \"any\"\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = \"any\"\n";

#[test]
fn an_arrow_is_flagged_once_at_its_first_import_by_file_path_then_line() {
    let repo = Repo::with_config(TWO_LAYERS);
    // Three imports of `b` in `a`: the first by path is in `m.rs`, and its first line is 3.
    repo.write(
        "src/a/m.rs",
        "// A file of a.\n\nuse crate::b::one::One;\nuse crate::b::one::Two;\n",
    );
    repo.write("src/a/x.rs", "use crate::b::one::Three;\n");
    repo.write("src/b/one.rs", "use crate::a::m::M;\nuse crate::a::x::X;\n");
    repo.write("src/a/mod.rs", "pub mod m;\npub mod x;\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.rs:3:5", &arrow("a", "b", "a → b → a")),
            concise("src/b/one.rs:1:5", &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
}

/// The two layers of `TWO_LAYERS`, with TypeScript files that close a circle only through an
/// import that is not relative: `a` imports `b` by a relative path, and `b` imports `a` by
/// `specifier`.
fn circle_through(specifier: &str, tsconfig: &str) -> Repo {
    let repo = Repo::with_config(TWO_LAYERS);
    repo.write("tsconfig.json", tsconfig);
    repo.write("src/a/m.ts", "import { one } from \"../b/one\";\n");
    repo.write(
        "src/b/one.ts",
        &format!("import {{ m }} from \"{specifier}\";\n"),
    );
    repo
}

#[test]
fn a_circle_closed_only_through_a_path_alias_is_found() {
    let repo = circle_through(
        "@/a/m",
        "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"./src/*\"] } } }\n",
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.ts:1:22", &arrow("a", "b", "a → b → a")),
            concise("src/b/one.ts:1:20", &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
}

#[test]
fn a_circle_closed_only_through_a_base_url_is_found() {
    let repo = circle_through("a/m", "{ \"compilerOptions\": { \"baseUrl\": \"src\" } }\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.ts:1:22", &arrow("a", "b", "a → b → a")),
            concise("src/b/one.ts:1:20", &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
}

#[test]
fn the_same_import_with_no_alias_closes_no_circle() {
    // The string `@/a/m` names no file, so it is a library and `b` leads nowhere.
    let repo = circle_through("@/a/m", "{}\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

/// The fingerprint of each finding of a `jsonl` output, in order.
fn fingerprints(output: &Output) -> Vec<String> {
    stdout(output)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .map(|finding| finding["fingerprint"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_fingerprint_is_the_rule_and_the_two_layer_names_so_an_earlier_import_does_not_change_it() {
    let repo = Repo::with_config(TWO_LAYERS);
    repo.write("src/a/m.rs", "use crate::b::one::One;\n");
    repo.write("src/b/one.rs", "use crate::a::m::M;\n");
    let before = repo.check(&["--format", "jsonl"]);
    assert_eq!(before.status.code(), Some(1), "{}", stderr(&before));

    // An earlier file and an earlier line of the same arrow: the finding moves, and its id stays.
    repo.write("src/a/earlier.rs", "\n\n\nuse crate::b::one::Other;\n");
    repo.write(
        "src/a/m.rs",
        "// A line before.\n\nfn f() {\n    let _ = crate::b::one::One;\n}\n",
    );
    let after = repo.check(&["--format", "jsonl"]);

    assert_eq!(after.status.code(), Some(1), "{}", stderr(&after));
    assert_eq!(
        flagged(&after),
        BTreeSet::from([
            ("src/a/earlier.rs".to_owned(), 4),
            ("src/b/one.rs".to_owned(), 1)
        ])
    );
    assert_eq!(fingerprints(&before), fingerprints(&after));
    assert_eq!(
        fingerprints(&before),
        [
            // printf 'no-layer-cycle\0a\0b' | shasum -a 256
            "57d6acf271a70f28f714f37b91ffae1477329474257aa92be1fcc9901924698d".to_owned(),
            // printf 'no-layer-cycle\0b\0a' | shasum -a 256
            "d2ff70b146a8468b9ba8bdc9ffa6b867b288b493af56a9a521081982ac5a7df2".to_owned(),
        ]
    );
}

#[test]
fn the_way_back_is_the_shortest_and_the_first_by_layer_name_when_two_are_as_short() {
    let config = "[packs]\nlayers = { level = \"required\", reviewed = 2 }\n\n[rules]\nno-undeclared-layer-import = \"off\"\n".to_owned()
        + &["a", "b", "c", "d", "e"]
            .map(|layer| {
                format!("\n[layers.{layer}]\npaths = [\"src/{layer}/**\"]\nmay-import = \"any\"\n")
            })
            .concat();
    let repo = Repo::with_config(&config);
    // a → b, b → c, b → d, b → e, c → a, d → a, e → c. From `b` back to `a`: b → c → a and
    // b → d → a are as short, and `c` comes first. b → e → c → a is longer.
    for (layer, targets) in [
        ("a", &["b"][..]),
        ("b", &["c", "d", "e"]),
        ("c", &["a"]),
        ("d", &["a"]),
        ("e", &["c"]),
    ] {
        let mut imports = String::new();
        for target in targets {
            imports.push_str("use crate::");
            imports.push_str(target);
            imports.push_str("::T;\n");
        }
        repo.write(&format!("src/{layer}/mod.rs"), &imports);
    }

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/mod.rs:1:5", &arrow("a", "b", "a → b → c → a")),
            concise("src/b/mod.rs:1:5", &arrow("b", "c", "b → c → a → b")),
            concise("src/b/mod.rs:2:5", &arrow("b", "d", "b → d → a → b")),
            concise("src/b/mod.rs:3:5", &arrow("b", "e", "b → e → c → a → b")),
            concise("src/c/mod.rs:1:5", &arrow("c", "a", "c → a → b → c")),
            concise("src/d/mod.rs:1:5", &arrow("d", "a", "d → a → b → d")),
            concise("src/e/mod.rs:1:5", &arrow("e", "c", "e → c → a → b → e")),
        ]
        .concat()
    );
}

#[test]
fn an_arrow_that_is_on_no_circle_is_not_flagged_even_beside_a_circle() {
    let repo = Repo::with_config(TWO_LAYERS);
    repo.write("src/a/m.rs", "use crate::b::one::One;\n");
    repo.write("src/b/one.rs", "pub struct One;\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// L1 and L2 on one import.

/// Two layers: `a` lists `b`, and `b` lists nothing. With L1 on, `use crate::a::m::M;` in `b` is
/// a finding of L1, and it closes a circle, so it is a finding of L2 too.
fn l1_and_l2_repo() -> Repo {
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 2 }\n\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = [\"b\"]\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = []\n",
    );
    repo.write("src/a/m.rs", "use crate::b::one::One;\n");
    repo.write("src/b/one.rs", "use crate::a::m::M;\n");
    repo
}

#[test]
fn an_import_that_is_not_on_a_list_and_closes_a_circle_carries_an_l1_and_an_l2_finding() {
    let output = l1_and_l2_repo().check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.rs:1:5", &arrow("a", "b", "a → b → a")),
            // L2 sorts before L1 on one line, by slug.
            concise("src/b/one.rs:1:5", &arrow("b", "a", "b → a → b")),
            "src/b/one.rs:1:5: required L1[no-undeclared-layer-import] layer `b` imports layer `a`, which isn't in its `may-import` list; fix: remove the dependency, or have `a` call `b`\n".to_owned(),
        ]
        .concat()
    );
}

#[test]
fn each_of_the_two_findings_needs_its_own_allow() {
    let repo = l1_and_l2_repo();

    // One `allow`, for L1: L2 still fails the check.
    repo.write(
        "src/b/one.rs",
        "// proctor: allow no-undeclared-layer-import: the list moves next week\nuse crate::a::m::M;\n",
    );
    let only_l1 = repo.check(&["--format", "concise"]);
    assert_eq!(only_l1.status.code(), Some(1), "{}", stderr(&only_l1));
    assert_eq!(
        stdout(&only_l1),
        [
            concise("src/a/m.rs:1:5", &arrow("a", "b", "a → b → a")),
            concise("src/b/one.rs:2:5", &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );

    // One `allow` for each rule, one before the line and one at its end, and `a`'s own arrow.
    repo.write(
        "src/b/one.rs",
        "// proctor: allow no-undeclared-layer-import: the list moves next week\nuse crate::a::m::M; // proctor: allow no-layer-cycle: the two layers merge next week\n",
    );
    repo.write(
        "src/a/m.rs",
        "use crate::b::one::One; // proctor: allow no-layer-cycle: the two layers merge next week\n",
    );
    let both = repo.check(&["--format", "jsonl"]);

    assert_eq!(both.status.code(), Some(0), "{}", stderr(&both));
    let allowed: Vec<String> = stdout(&both)
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|finding| finding["allowed"] == true)
        .map(|finding| finding["rule"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        allowed,
        [SLUG, SLUG, "no-undeclared-layer-import"]
            .map(str::to_owned)
            .to_vec()
    );
    assert!(stderr(&both).contains(", 3 allowed, "), "{}", stderr(&both));
}

// One L2 finding in each output format.

/// A repository of two layers that import each other, with L1 off: `domain` in line 3 of
/// `src/domain/order.rs`, and `storage` in line 3 of `src/storage/orders.rs`.
fn cycle_repo() -> Repo {
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 2 }\n\n[rules]\nno-undeclared-layer-import = \"off\"\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = \"any\"\n\n[layers.storage]\npaths = [\"src/storage/**\"]\nmay-import = \"any\"\n",
    );
    repo.write(
        "src/domain/order.rs",
        "//! Orders.\n\nuse crate::storage::orders::Store;\n\npub struct Order;\n",
    );
    repo.write(
        "src/storage/orders.rs",
        "//! Storage.\n\nuse crate::domain::order::Order;\n\npub struct Store;\n",
    );
    repo
}

#[test]
fn the_concise_format_of_a_circle() {
    let output = cycle_repo().check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
src/domain/order.rs:3:5: required L2[no-layer-cycle] layer `domain` imports layer `storage`, and `storage` leads back to it: domain → storage → domain; fix: make one of these layers depend on the other, never both ways
src/storage/orders.rs:3:5: required L2[no-layer-cycle] layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways
"
    );
}

#[test]
fn the_full_format_of_a_circle() {
    let output = cycle_repo().check(&["--format", "full", "--no-color"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "\
error[L2]: layer `domain` imports layer `storage`, and `storage` leads back to it: domain → storage → domain
 --> src/domain/order.rs:3:5
  |
3 | use crate::storage::orders::Store;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: make one of these layers depend on the other, never both ways
see: proctor explain no-layer-cycle

error[L2]: layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage
 --> src/storage/orders.rs:3:5
  |
3 | use crate::domain::order::Order;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: make one of these layers depend on the other, never both ways
see: proctor explain no-layer-cycle

"
    );
}

#[test]
fn the_jsonl_format_of_a_circle() {
    let output = cycle_repo().check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let lines: Vec<Value> = stdout(&output)
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            json!({
                "schema": "proctor.finding/1",
                "rule": "no-layer-cycle",
                "code": "L2",
                "level": "required",
                "path": "src/domain/order.rs",
                "line": 3,
                "column": 5,
                "message": "layer `domain` imports layer `storage`, and `storage` leads back to it: domain → storage → domain",
                "fix": "make one of these layers depend on the other, never both ways",
                // printf 'no-layer-cycle\0domain\0storage' | shasum -a 256
                "fingerprint": "7420c63bc1b8e570d3dfa7933edfaefa5bc4178a8e089a327e8653d9405868e8",
            }),
            json!({
                "schema": "proctor.finding/1",
                "rule": "no-layer-cycle",
                "code": "L2",
                "level": "required",
                "path": "src/storage/orders.rs",
                "line": 3,
                "column": 5,
                "message": "layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage",
                "fix": "make one of these layers depend on the other, never both ways",
                // printf 'no-layer-cycle\0storage\0domain' | shasum -a 256
                "fingerprint": "17a4cb5a42308cdbd825a463ade1fc8b906fb47fa7aa470e3a46fd0200bb6f1d",
            }),
        ]
    );
}

#[test]
fn the_agent_format_of_a_circle_names_no_allow_and_no_proctor_folder() {
    let output = cycle_repo().check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        "\
L2 no-layer-cycle (required) at src/domain/order.rs:3:5
fact: this import completes a cycle between layers: domain → storage → domain
code: use crate::storage::orders::Store;
fix: make one of these layers depend on the other, never both ways; if you can't, say so in your report

L2 no-layer-cycle (required) at src/storage/orders.rs:3:5
fact: this import completes a cycle between layers: storage → domain → storage
code: use crate::domain::order::Order;
fix: make one of these layers depend on the other, never both ways; if you can't, say so in your report
"
    );
    assert!(!text.contains("allow"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

#[test]
fn the_sarif_format_of_a_circle() {
    let output = cycle_repo().check(&["--format", "sarif"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let log: Value = serde_json::from_str(&stdout(&output)).unwrap();
    let run = &log["runs"][0];
    assert_eq!(
        run["results"],
        json!([
            {
                "ruleId": "no-layer-cycle",
                "level": "error",
                "message": {
                    "text": "layer `domain` imports layer `storage`, and `storage` leads back to it: domain → storage → domain; fix: make one of these layers depend on the other, never both ways"
                },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "src/domain/order.rs", "uriBaseId": "%SRCROOT%" },
                        "region": { "startLine": 3, "startColumn": 5, "endLine": 3, "endColumn": 34 }
                    }
                }],
                "partialFingerprints": {
                    "proctorFingerprint/v1": "7420c63bc1b8e570d3dfa7933edfaefa5bc4178a8e089a327e8653d9405868e8"
                }
            },
            {
                "ruleId": "no-layer-cycle",
                "level": "error",
                "message": {
                    "text": "layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways"
                },
                "locations": [{
                    "physicalLocation": {
                        "artifactLocation": { "uri": "src/storage/orders.rs", "uriBaseId": "%SRCROOT%" },
                        "region": { "startLine": 3, "startColumn": 5, "endLine": 3, "endColumn": 32 }
                    }
                }],
                "partialFingerprints": {
                    "proctorFingerprint/v1": "17a4cb5a42308cdbd825a463ade1fc8b906fb47fa7aa470e3a46fd0200bb6f1d"
                }
            }
        ])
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
            "pack: layers (edition 2); recommended level: required\n\n# no-layer-cycle (L2)\n"
        ),
        "{text}"
    );
}

// Test 1: the trial.

/// The Rust example repository with the pack reviewed at `reviewed`.
fn example_reviewed(reviewed: u32) -> Repo {
    let repo = Repo::example("rust");
    let config = repo
        .read(".proctor/config.toml")
        .replace("reviewed = 2", &format!("reviewed = {reviewed}"));
    repo.write(".proctor/config.toml", &config);
    repo
}

#[test]
fn with_the_pack_reviewed_at_1_the_findings_of_l2_are_in_the_log_and_not_printed_and_the_exit_is_0()
{
    let repo = example_reviewed(1);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let log = repo.log_lines();
    assert_eq!(log.len(), 5, "{log:?}");
    for line in &log {
        let finding: Value = serde_json::from_str(line).unwrap();
        assert_eq!(finding["rule"], SLUG);
        assert_eq!(finding["level"], "report-only");
    }
}

#[test]
fn the_trial_note_names_the_rule_both_editions_and_the_command_that_shows_its_findings() {
    let output = example_reviewed(1).check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines_naming_the_rule(&output), [TRIAL_NOTE]);
}

#[test]
fn include_report_only_prints_the_findings_of_a_rule_on_trial_and_the_exit_is_still_0() {
    let output = example_reviewed(1).check(&["--format", "concise", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(text.lines().count(), 5, "{text}");
    assert!(
        text.starts_with("src/api/handler.rs:9:5: report-only L2[no-layer-cycle] layer `api` imports layer `service`, and `service` leads back to it: api → service → store → api; fix: "),
        "{text}"
    );
}

#[test]
fn moving_reviewed_to_2_makes_l2_run_at_its_level_for_rust_and_the_note_names_java_alone() {
    let repo = example_reviewed(2);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output).lines().count(), 5);
    assert_eq!(
        lines_naming_the_rule(&output),
        [
            "proctor: layers is at edition 4 and you reviewed edition 2. On trial, running report-only: no-layer-cycle for Java, no-banned-package-import. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"
        ]
    );
    assert_eq!(repo.log_lines(), Vec::<String>::new());
}

// Test 2: a `[rules]` line beats the pack.

#[test]
fn a_rules_line_beats_the_pack_for_a_rule_on_trial_and_the_note_stops_listing_it() {
    for (word, code, printed) in [("required", 1, 5), ("flagged", 0, 5), ("off", 0, 0)] {
        let repo = example_reviewed(1);
        let config = repo.read(".proctor/config.toml").replace(
            "no-undeclared-layer-import = \"off\"\n",
            &format!("no-undeclared-layer-import = \"off\"\nno-layer-cycle = \"{word}\"\n"),
        );
        repo.write(".proctor/config.toml", &config);

        let output = repo.check(&["--format", "concise"]);

        assert_eq!(
            output.status.code(),
            Some(code),
            "{word}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output).lines().count(), printed, "{word}");
        assert_eq!(
            lines_naming_the_rule(&output),
            Vec::<String>::new(),
            "{word}"
        );
        // The note stays for L3, which is still on trial, and no longer lists L2.
        let notes: Vec<String> = stderr(&output)
            .lines()
            .filter(|line| line.contains("On trial"))
            .map(str::to_owned)
            .collect();
        assert_eq!(
            notes,
            [
                "proctor: layers is at edition 4 and you reviewed edition 1. On trial, running report-only: no-banned-package-import. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4"
            ],
            "{word}"
        );
    }
}

#[test]
fn a_rules_line_with_off_runs_nothing_even_when_the_pack_is_reviewed_at_2() {
    let repo = example_reviewed(2);
    let config = repo.read(".proctor/config.toml").replace(
        "no-undeclared-layer-import = \"off\"\n",
        "no-undeclared-layer-import = \"off\"\nno-layer-cycle = \"off\"\n",
    );
    repo.write(".proctor/config.toml", &config);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// Test 5: the note is not for an agent.

#[test]
fn with_the_agent_format_the_trial_note_is_not_printed() {
    let output = example_reviewed(1).check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(lines_naming_the_rule(&output), Vec::<String>::new());
    assert!(!stderr(&output).contains("On trial"), "{}", stderr(&output));
}

// Test 8: a rule on trial that would see nothing does not run, and does not stop the run.

/// The pack reviewed at `reviewed`, L1 off, and `layers`.
fn trial_config(reviewed: u32, layers: &str) -> String {
    format!(
        "[packs]\nlayers = {{ level = \"required\", reviewed = {reviewed} }}\n\n[rules]\nno-undeclared-layer-import = \"off\"\n{layers}"
    )
}

/// Stderr names the rule once, in the note, and `check` did not stop.
fn assert_on_trial_and_silent(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{}", stderr(output));
    assert_eq!(stdout(output), "");
    assert_eq!(lines_naming_the_rule(output), [TRIAL_NOTE]);
    assert!(!stderr(output).contains("error"), "{}", stderr(output));
    assert!(!stderr(output).contains("imports:"), "{}", stderr(output));
}

#[test]
fn on_trial_with_l1_off_and_no_layers_table_l2_does_not_run_and_only_the_note_names_it() {
    let repo = Repo::with_config(&trial_config(1, ""));
    repo.write("src/a.rs", "pub struct A;\n");

    let output = repo.check(&[]);

    assert_on_trial_and_silent(&output);
}

#[test]
fn on_trial_with_l1_off_and_one_layer_l2_does_not_run_and_only_the_note_names_it() {
    let repo = Repo::with_config(&trial_config(
        1,
        "\n[layers.a]\npaths = [\"src/**\"]\nmay-import = []\n",
    ));
    repo.write("src/a.rs", "use crate::b::B;\n");
    repo.write("src/b.rs", "pub struct B;\n");

    let output = repo.check(&[]);

    assert_on_trial_and_silent(&output);
}

#[test]
fn on_trial_with_l1_off_and_no_import_that_leads_to_a_file_l2_does_not_run_and_only_the_note_names_it()
 {
    let repo = Repo::with_config(&trial_config(
        1,
        "\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = []\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = []\n",
    ));
    repo.write("src/a/m.rs", "use serde::Serialize;\n");
    repo.write("src/b/m.rs", "use std::fmt;\n");

    let output = repo.check(&[]);

    assert_on_trial_and_silent(&output);
}

#[test]
fn on_trial_with_l1_off_and_a_tsconfig_that_proctor_cannot_read_over_a_layer_l2_does_not_run_and_only_the_note_names_it()
 {
    let repo = Repo::with_config(&trial_config(
        1,
        "\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = []\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = []\n",
    ));
    repo.write("src/a/m.ts", "import { b } from \"../b/m\";\n");
    repo.write("src/b/m.ts", "export const b = 1;\n");
    // Not strict JSON: a row of "When proctor can't read it" that stops a rule asked for.
    repo.write("tsconfig.json", "{ \"compilerOptions\": \n");

    let output = repo.check(&[]);

    assert_on_trial_and_silent(&output);
}

#[test]
fn on_trial_with_l1_on_the_row_stops_the_run_and_names_l1_alone() {
    let repo = Repo::with_config("[packs]\nlayers = { level = \"required\", reviewed = 1 }\n");
    repo.write("src/a.rs", "pub struct A;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("layers: missing; no-undeclared-layer-import checks"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains(SLUG), "{}", stderr(&output));
}

#[test]
fn when_reviewed_reaches_2_with_l1_off_and_no_layers_table_the_row_stops_the_run_and_names_l2() {
    let repo = Repo::with_config(&trial_config(2, ""));
    repo.write("src/a.rs", "pub struct A;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("layers: missing; no-layer-cycle checks"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_rules_line_with_report_only_is_not_a_trial_so_a_row_stops_the_run() {
    let repo = Repo::with_config("[rules]\nno-layer-cycle = \"report-only\"\n");
    repo.write("src/a.rs", "pub struct A;\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("layers: missing; no-layer-cycle checks"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn on_trial_beside_l1_that_runs_l2_runs_report_only_and_the_count_line_is_printed() {
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 1 }\n\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = \"any\"\n\n[layers.b]\npaths = [\"src/b/**\"]\nmay-import = \"any\"\n",
    );
    repo.write("src/a/m.rs", "use crate::b::one::One;\n");
    repo.write("src/b/one.rs", "use crate::a::m::M;\n");

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(repo.log_lines().len(), 2, "{:?}", repo.log_lines());
    assert!(
        stderr(&output).contains("proctor: 2 imports: 2 to another layer, 0 inside one layer"),
        "{}",
        stderr(&output)
    );
}

// Java: L2 follows Java imports (docs/design/java-imports.md, "How we'll know it works", tests 4
// and 5), and judges them in two passes while Java is on trial (§ The trial).

/// A repository whose layers `a` and `b` each hold a TypeScript folder and a Java package. L1 and
/// L3 are off, so only L2 runs. The pack is `reviewed` at the given edition.
fn java_and_ts_layers(reviewed: u32) -> Repo {
    let repo = Repo::with_config(&format!(
        "[packs]\nlayers = {{ level = \"required\", reviewed = {reviewed} }}\n\n[rules]\nno-undeclared-layer-import = \"off\"\nno-banned-package-import = \"off\"\n\n[layers.a]\npaths = [\"src/a/**\", \"src/main/java/com/acme/a/**\"]\nmay-import = \"any\"\n\n[layers.b]\npaths = [\"src/b/**\", \"src/main/java/com/acme/b/**\"]\nmay-import = \"any\"\n"
    ));
    // A glob that matches no file is an error, so each layer holds one TypeScript file.
    repo.write("src/a/keep.ts", "export const a = 1;\n");
    repo.write("src/b/keep.ts", "export const b = 1;\n");
    repo
}

/// Java files that close a circle between `a` and `b` and no other file does.
fn java_circle(repo: &Repo) {
    repo.write(
        "src/main/java/com/acme/a/A.java",
        "package com.acme.a;\nimport com.acme.b.B;\nclass A {}\n",
    );
    repo.write(
        "src/main/java/com/acme/b/B.java",
        "package com.acme.b;\nimport com.acme.a.A;\nclass B {}\n",
    );
}

const JAVA_A: &str = "src/main/java/com/acme/a/A.java:2:8";
const JAVA_B: &str = "src/main/java/com/acme/b/B.java:2:8";

#[test]
fn a_circle_closed_only_through_java_imports_is_found() {
    let repo = java_and_ts_layers(4);
    java_circle(&repo);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise(JAVA_A, &arrow("a", "b", "a → b → a")),
            concise(JAVA_B, &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
}

#[test]
fn a_circle_that_needs_a_java_arrow_and_a_typescript_arrow_is_found() {
    let repo = java_and_ts_layers(4);
    // `a` leads to `b` through TypeScript, and `b` leads back to `a` through Java.
    repo.write("src/a/m.ts", "import { one } from \"../b/one\";\n");
    repo.write("src/b/one.ts", "export const one = 1;\n");
    repo.write(
        "src/main/java/com/acme/b/B.java",
        "package com.acme.b;\nimport com.acme.a.A;\nclass B {}\n",
    );
    repo.write(
        "src/main/java/com/acme/a/A.java",
        "package com.acme.a;\nclass A {}\n",
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.ts:1:22", &arrow("a", "b", "a → b → a")),
            concise(JAVA_B, &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
}

#[test]
fn a_java_import_inside_one_layer_closes_no_circle() {
    let repo = java_and_ts_layers(4);
    repo.write(
        "src/main/java/com/acme/a/A.java",
        "package com.acme.a;\nimport com.acme.a.Other;\nclass A {}\n",
    );
    repo.write(
        "src/main/java/com/acme/a/Other.java",
        "package com.acme.a;\nclass Other {}\n",
    );
    repo.write(
        "src/main/java/com/acme/b/B.java",
        "package com.acme.b;\nclass B {}\n",
    );

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// Test 5 for L2: the trial of Java.

#[test]
fn at_reviewed_3_a_circle_closed_only_by_java_arrows_fails_no_build_and_the_note_names_java() {
    let repo = java_and_ts_layers(3);
    java_circle(&repo);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains(
            "proctor: layers is at edition 4 and you reviewed edition 3. On trial, running report-only: no-layer-cycle for Java."
        ),
        "{}",
        stderr(&output)
    );
    // The findings are in the log, at report-only.
    let log = repo.log_lines();
    assert_eq!(log.len(), 2, "{log:?}");
    for line in &log {
        let finding: Value = serde_json::from_str(line).unwrap();
        assert_eq!(finding["rule"], SLUG);
        assert_eq!(finding["level"], "report-only");
    }
}

#[test]
fn at_reviewed_3_include_report_only_prints_the_java_circle_at_report_only() {
    let repo = java_and_ts_layers(3);
    java_circle(&repo);

    let output = repo.check(&["--format", "concise", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            format!(
                "{JAVA_A}: report-only L2[{SLUG}] {}\n",
                arrow("a", "b", "a → b → a")
            ),
            format!(
                "{JAVA_B}: report-only L2[{SLUG}] {}\n",
                arrow("b", "a", "b → a → b")
            ),
        ]
        .concat()
    );
}

#[test]
fn at_reviewed_3_a_circle_that_needs_a_java_arrow_is_report_only_on_its_typescript_arrow_too() {
    let repo = java_and_ts_layers(3);
    repo.write("src/a/m.ts", "import { one } from \"../b/one\";\n");
    repo.write("src/b/one.ts", "export const one = 1;\n");
    repo.write(
        "src/main/java/com/acme/b/B.java",
        "package com.acme.b;\nimport com.acme.a.A;\nclass B {}\n",
    );
    repo.write(
        "src/main/java/com/acme/a/A.java",
        "package com.acme.a;\nclass A {}\n",
    );

    let output = repo.check(&["--format", "concise", "--include-report-only"]);

    // A Java import never makes a TypeScript finding fail a build.
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            format!(
                "src/a/m.ts:1:22: report-only L2[{SLUG}] {}\n",
                arrow("a", "b", "a → b → a")
            ),
            format!(
                "{JAVA_B}: report-only L2[{SLUG}] {}\n",
                arrow("b", "a", "b → a → b")
            ),
        ]
        .concat()
    );
}

#[test]
fn at_reviewed_3_java_arrows_do_not_change_the_level_or_the_words_of_a_typescript_circle() {
    // `a` and `b` close a circle through TypeScript. Java imports close a second circle between
    // `b` and `c`. The first circle stays required, with its own words; only the second is on
    // trial.
    let repo = Repo::with_config(
        "[packs]\nlayers = { level = \"required\", reviewed = 3 }\n\n[rules]\nno-undeclared-layer-import = \"off\"\nno-banned-package-import = \"off\"\n\n[layers.a]\npaths = [\"src/a/**\"]\nmay-import = \"any\"\n\n[layers.b]\npaths = [\"src/b/**\", \"src/main/java/com/acme/b/**\"]\nmay-import = \"any\"\n\n[layers.c]\npaths = [\"src/main/java/com/acme/c/**\"]\nmay-import = \"any\"\n",
    );
    repo.write("src/a/m.ts", "import { one } from \"../b/one\";\n");
    repo.write("src/b/one.ts", "import { m } from \"../a/m\";\n");
    repo.write(
        "src/main/java/com/acme/b/B.java",
        "package com.acme.b;\nimport com.acme.c.C;\nclass B {}\n",
    );
    repo.write(
        "src/main/java/com/acme/c/C.java",
        "package com.acme.c;\nimport com.acme.b.B;\nclass C {}\n",
    );

    let output = repo.check(&["--format", "concise", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise("src/a/m.ts:1:22", &arrow("a", "b", "a → b → a")),
            concise("src/b/one.ts:1:20", &arrow("b", "a", "b → a → b")),
            format!(
                "src/main/java/com/acme/b/B.java:2:8: report-only L2[{SLUG}] {}\n",
                arrow("b", "c", "b → c → b")
            ),
            format!(
                "src/main/java/com/acme/c/C.java:2:8: report-only L2[{SLUG}] {}\n",
                arrow("c", "b", "c → b → c")
            ),
        ]
        .concat()
    );
}

#[test]
fn at_reviewed_4_a_circle_closed_only_by_java_arrows_is_required_and_no_note_is_printed() {
    let repo = java_and_ts_layers(4);
    java_circle(&repo);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            concise(JAVA_A, &arrow("a", "b", "a → b → a")),
            concise(JAVA_B, &arrow("b", "a", "b → a → b")),
        ]
        .concat()
    );
    assert!(!stderr(&output).contains("On trial"), "{}", stderr(&output));
}

#[test]
fn a_rules_line_gives_the_java_circle_its_level_at_reviewed_3() {
    let repo = java_and_ts_layers(3);
    java_circle(&repo);
    let config = repo
        .read(".proctor/config.toml")
        .replace("[rules]\n", "[rules]\nno-layer-cycle = \"flagged\"\n");
    repo.write(".proctor/config.toml", &config);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            format!(
                "{JAVA_A}: flagged L2[{SLUG}] {}\n",
                arrow("a", "b", "a → b → a")
            ),
            format!(
                "{JAVA_B}: flagged L2[{SLUG}] {}\n",
                arrow("b", "a", "b → a → b")
            ),
        ]
        .concat()
    );
    assert!(!stderr(&output).contains("On trial"), "{}", stderr(&output));
}

#[test]
fn proctor_packs_shows_l2_for_java_on_trial_for_a_repository_that_reviewed_edition_3() {
    let repo = java_and_ts_layers(3);

    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("packs")
        .env("XDG_STATE_HOME", repo.state.path())
        .current_dir(repo.dir.path())
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains("no-layer-cycle (Java)"),
        "{}",
        stdout(&output)
    );
}
