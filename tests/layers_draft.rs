//! Black-box tests of `proctor layers draft` (docs/design/layers.md, "Bootstrapping a
//! repository" and "How we'll know it works"). The command prints a first `[layers]` table from
//! the code as it is. The expected texts are written out by hand from the design: none of them
//! is made with the code that the command runs.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};
use std::time::{Duration, Instant};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// The three fixed lines at the top of every draft, after the number of layers.
const FIXED_LINES: &str = "# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.\n# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.\n";

/// How long a run may take before the test fails.
const RUN_LIMIT: Duration = Duration::from_secs(10);

/// A throwaway git repository.
struct Repo {
    dir: TempDir,
}

impl Repo {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let output = Process::new("git")
            .args(["init", "--quiet"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git init failed: {output:?}");
        Self { dir }
    }

    /// A repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self::new();
        repo.write(".proctor/config.toml", config);
        repo
    }

    /// A repository that holds each file of `files`, a path and its text. A file that git does
    /// not ignore is one that git would commit, with no `git add`.
    fn with_files(files: &[(&str, &str)]) -> Self {
        let repo = Self::new();
        for (path, text) in files {
            repo.write(path, text);
        }
        repo
    }

    fn write(&self, path: &str, text: &str) {
        self.dir.child(path).write_str(text).unwrap();
    }

    fn path(&self) -> &Path {
        self.dir.path()
    }

    fn draft(&self) -> Output {
        run_in(self.path(), &["layers", "draft"])
    }

    fn check(&self) -> Output {
        run_in(self.path(), &["check", "--format", "concise"])
    }

    /// The text of a draft that exited 0.
    fn draft_text(&self) -> String {
        let output = self.draft();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stderr(&output), "");
        stdout(&output)
    }
}

/// Run `proctor <args>` in `directory`, with a state folder inside it that no run needs.
fn run_in(directory: &Path, args: &[&str]) -> Output {
    let started = Instant::now();
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(args)
        // A run takes milliseconds. A run that never ends fails the test, and does not hang it.
        .timeout(RUN_LIMIT)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env_remove("CLICOLOR_FORCE")
        .env("XDG_STATE_HOME", directory.join("no-state-here"))
        .current_dir(directory)
        .output()
        .unwrap();
    // The limit kills the run, which then has no exit code. Say so, so that the failure is not
    // read as a wrong exit code.
    assert!(
        output.status.code().is_some() || started.elapsed() < RUN_LIMIT,
        "`proctor {}` passed the run limit of {RUN_LIMIT:?} and was killed",
        args.join(" ")
    );
    output
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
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

/// The tree of proctor itself: `src/` with flat files and two folders, and `tests/`. The imports
/// are the ones the worked case of the design shows: `root` and `output` import each other,
/// `rules` imports `root`, and `tests` imports the library by its name, which no reader follows.
const PROCTOR_SHAPED: &[(&str, &str)] = &[
    (
        "src/lib.rs",
        "use crate::output::render;\nuse crate::rules::REGISTRY;\n",
    ),
    ("src/check.rs", "use crate::rules::REGISTRY;\n"),
    ("src/finding.rs", "pub struct Level;\n"),
    (
        "src/output/mod.rs",
        "use crate::finding::Level;\nuse crate::rules::RuleSpec;\n",
    ),
    ("src/output/agent.rs", "use crate::rules::RuleSpec;\n"),
    ("src/rules/mod.rs", "use crate::finding::Level;\n"),
    ("tests/check.rs", "use proctor::check::run;\n"),
];

/// What the draft of [`PROCTOR_SHAPED`] must print.
const PROCTOR_SHAPED_DRAFT: &str = r#"# proctor layers draft: 4 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.
# review: 3 files sit directly in src/ and are one layer, root.

[layers.output]
paths = ["src/output/**"]
may-import = [
  "root",  # review: on a cycle: output → root → output
  "rules",  # review: on a cycle: output → rules → root → output
]

[layers.root]
paths = ["src/*"]
may-import = [
  "output",  # review: on a cycle: root → output → root
  "rules",  # review: on a cycle: root → rules → root
]

[layers.rules]
paths = ["src/rules/**"]
may-import = [
  "root",  # review: on a cycle: rules → root → rules
]

[layers.tests]
paths = ["tests/**"]
may-import = []
"#;

// Test 1.

#[test]
fn run_twice_it_prints_the_same_bytes_and_creates_or_changes_no_file() {
    let repo = Repo::with_files(PROCTOR_SHAPED);
    let before = snapshot(repo.path());

    let first = repo.draft();
    let second = repo.draft();

    assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
    assert_eq!(stdout(&first), PROCTOR_SHAPED_DRAFT);
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(snapshot(repo.path()), before);
    // A repository with no `.proctor/` folder still has none, and no state folder is made.
    assert!(!repo.path().join(".proctor").exists());
    assert!(!repo.path().join("no-state-here").exists());
}

#[test]
fn the_same_repository_in_another_folder_gives_the_same_bytes() {
    let one = Repo::with_files(PROCTOR_SHAPED);
    let other = Repo::with_files(PROCTOR_SHAPED);

    assert_eq!(one.draft().stdout, other.draft().stdout);
}

#[test]
fn it_draws_from_a_subfolder_of_the_repository_as_from_its_top() {
    let repo = Repo::with_files(PROCTOR_SHAPED);

    let output = run_in(&repo.path().join("src/output"), &["layers", "draft"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), PROCTOR_SHAPED_DRAFT);
}

#[test]
fn outside_a_git_repository_it_exits_2_with_the_error_that_check_gives() {
    let directory = TempDir::new().unwrap();

    let draft = run_in(directory.path(), &["layers", "draft"]);
    let check = run_in(directory.path(), &["check"]);

    assert_eq!(draft.status.code(), Some(2));
    assert_eq!(stdout(&draft), "");
    assert_eq!(stderr(&draft), stderr(&check));
    assert!(stderr(&draft).contains("not inside a git repository"));
}

#[test]
fn a_config_file_that_is_not_toml_exits_2_with_the_error_that_check_gives() {
    let repo = Repo::with_config("[check\nexclude = 1\n");
    repo.write("src/a.rs", "");

    let draft = repo.draft();
    let check = repo.check();

    assert_eq!(draft.status.code(), Some(2));
    assert_eq!(stdout(&draft), "");
    assert_eq!(stderr(&draft), stderr(&check));
    assert!(stderr(&draft).contains("config.toml"), "{}", stderr(&draft));
}

#[test]
fn a_bad_check_exclude_exits_2_with_the_error_that_check_gives() {
    for config in [
        "[check]\nexclude = [\"/src/**\"]\n",
        "[check]\nexclude = \"src/**\"\n",
        "[check]\nexclude = [\"src/[\"]\n",
        "[check]\nother = 1\n",
    ] {
        let repo = Repo::with_config(config);
        repo.write("src/a.rs", "");

        let draft = repo.draft();
        let check = repo.check();

        assert_eq!(draft.status.code(), Some(2), "{config}");
        assert_eq!(stdout(&draft), "", "{config}");
        assert_eq!(stderr(&draft), stderr(&check), "{config}");
        assert!(stderr(&draft).contains("check"), "{config}");
    }
}

#[test]
fn a_wrong_layers_table_does_not_stop_it_and_changes_nothing_in_the_draft() {
    let without = Repo::with_files(PROCTOR_SHAPED);
    let with = Repo::with_files(PROCTOR_SHAPED);
    // No `may-import`, a glob that matches nothing, a layer named `any` and an unknown key.
    with.write(
        ".proctor/config.toml",
        "[layers.web]\npaths = [\"nowhere/**\"]\n[layers.any]\nbogus = 1\n",
    );

    let output = with.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), without.draft_text());
}

#[test]
fn an_unknown_top_level_key_does_not_stop_it() {
    let repo = Repo::with_files(PROCTOR_SHAPED);
    repo.write(".proctor/config.toml", "[bogus]\nkey = 1\n");

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), PROCTOR_SHAPED_DRAFT);
}

#[test]
fn it_runs_in_a_repository_with_a_config_file_that_holds_only_other_tables() {
    let repo = Repo::with_files(PROCTOR_SHAPED);
    repo.write(
        ".proctor/config.toml",
        "[packs]\ncore = { level = \"required\", reviewed = 2 }\n[rules]\nno-endless-loop = \"flagged\"\n",
    );

    assert_eq!(repo.draft_text(), PROCTOR_SHAPED_DRAFT);
}

// Test 4 and test 6: the snapshot of the worked case.

#[test]
fn a_tree_laid_out_as_proctor_gives_the_four_layers_of_the_worked_case_and_none_is_named_src() {
    let repo = Repo::with_files(PROCTOR_SHAPED);

    let text = repo.draft_text();

    assert_eq!(text, PROCTOR_SHAPED_DRAFT);
    assert!(!text.contains("[layers.src]"));
}

// Test 2 (its L1 half) and test 6: the draft, saved as the map, passes.

/// The draft of `repo` saved as its `[layers]` table, with the L1 rule on.
fn save_draft_as_the_map(repo: &Repo) {
    let draft = repo.draft_text();
    repo.write(
        ".proctor/config.toml",
        &format!("[rules]\nno-undeclared-layer-import = \"required\"\n\n{draft}"),
    );
}

#[test]
fn the_draft_of_the_worked_case_saved_as_the_map_gives_no_error_and_no_l1_finding() {
    let repo = Repo::with_files(PROCTOR_SHAPED);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// Test 3.

#[test]
fn deleting_a_line_from_a_may_import_list_makes_each_import_behind_it_an_l1_finding() {
    let repo = Repo::with_files(PROCTOR_SHAPED);
    save_draft_as_the_map(&repo);
    let saved = fs::read_to_string(repo.path().join(".proctor/config.toml")).unwrap();
    // The first `"rules",` line is the one of `output`: the layers are in the order of names.
    let edited = saved.replacen(
        "  \"rules\",  # review: on a cycle: output → rules → root → output\n",
        "",
        1,
    );
    assert_ne!(saved, edited);
    repo.write(".proctor/config.toml", &edited);

    let output = repo.check();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(
        lines[0].starts_with(
            "src/output/agent.rs:1:5: required L1[no-undeclared-layer-import] layer `output` imports layer `rules`"
        ),
        "{text}"
    );
    assert!(
        lines[1].starts_with(
            "src/output/mod.rs:2:5: required L1[no-undeclared-layer-import] layer `output` imports layer `rules`"
        ),
        "{text}"
    );
}

// Test 5: a Rust module's first file.

#[test]
fn a_rust_modules_first_file_is_in_its_layers_paths_and_under_the_except_of_root() {
    let repo = Repo::with_files(&[
        ("src/lib.rs", "use crate::web::Session;\n"),
        ("src/web.rs", "pub struct Session;\n"),
        ("src/web/handler.rs", "use crate::web::Session;\n"),
        ("src/store/mod.rs", "use crate::web::Session;\n"),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 3 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in src/ and is one layer, root.

[layers.root]
paths = ["src/*"]
except = ["src/web.rs"]
may-import = [
  "web",
]

[layers.store]
paths = ["src/store/**"]
may-import = [
  "web",
]

[layers.web]
paths = ["src/web.rs", "src/web/**"]
may-import = []
"#
        )
    );
}

#[test]
fn a_first_file_that_check_exclude_skips_is_still_in_its_layer() {
    let repo = Repo::with_config("[check]\nexclude = [\"src/web.rs\"]\n");
    repo.write("src/lib.rs", "");
    repo.write("src/web.rs", "");
    repo.write("src/web/handler.rs", "");

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web.rs\", \"src/web/**\"]\n"),
        "{text}"
    );
    assert!(text.contains("except = [\"src/web.rs\"]\n"), "{text}");
}

#[test]
fn a_first_file_beside_a_typescript_folder_is_not_special() {
    let repo = Repo::with_files(&[
        ("src/web.ts", ""),
        ("src/web/handler.ts", ""),
        ("src/index.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.root]\npaths = [\"src/*\"]\nmay-import = []\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\n"),
        "{text}"
    );
}

#[test]
fn the_draft_with_a_first_file_saved_as_the_map_gives_no_configuration_error() {
    let repo = Repo::with_files(&[
        ("src/lib.rs", "use crate::web::Session;\n"),
        ("src/web.rs", "pub struct Session;\n"),
        ("src/web/handler.rs", "use crate::web::Session;\n"),
        ("src/store/mod.rs", "use crate::web::Session;\n"),
    ]);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// What counts as a file of the draft.

#[test]
fn a_file_under_check_exclude_makes_no_layer_unless_a_checked_file_imports_it() {
    let repo = Repo::with_config("[check]\nexclude = [\"src/generated/**\", \"src/skipped/**\"]\n");
    repo.write("src/lib.rs", "use crate::generated::table;\n");
    repo.write("src/generated/table.rs", "");
    repo.write("src/skipped/other.rs", "");
    repo.write("src/web/page.rs", "");

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 3 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in src/ and is one layer, root.

[layers.generated]
paths = ["src/generated/**"]
may-import = []

[layers.root]
paths = ["src/*"]
may-import = [
  "generated",
]

[layers.web]
paths = ["src/web/**"]
may-import = []
"#
        )
    );
}

#[test]
fn a_javascript_file_that_a_typescript_file_imports_is_in_the_layer_of_its_folder() {
    let repo = Repo::with_files(&[
        (
            "src/web/page.ts",
            "import { help } from \"../util/help.js\";\n",
        ),
        ("src/util/help.js", "export const help = 1;\n"),
        ("src/util/unused.js", "export const unused = 1;\n"),
        ("src/ignored/only.js", "export const only = 1;\n"),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}
[layers.util]
paths = ["src/util/**"]
may-import = []

[layers.web]
paths = ["src/web/**"]
may-import = [
  "util",
]
"#
        )
    );
}

#[test]
fn a_type_only_typescript_import_is_an_import_that_exists() {
    let repo = Repo::with_files(&[
        (
            "src/web/page.ts",
            "import type { Order } from \"../domain/order\";\n",
        ),
        ("src/domain/order.ts", "export type Order = {};\n"),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\n  \"domain\",\n]\n"),
        "{text}"
    );
}

#[test]
fn an_import_inside_one_layer_and_a_library_import_are_in_no_list() {
    let repo = Repo::with_files(&[
        (
            "src/web/page.ts",
            "import { a } from \"./other\";\nimport { b } from \"react\";\n",
        ),
        ("src/web/other.ts", ""),
        ("src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n"),
        "{text}"
    );
}

#[test]
fn java_and_csharp_files_make_no_layer() {
    let repo = Repo::with_files(&[
        ("src/web/page.ts", ""),
        ("src/main/java/com/example/Order.java", ""),
        ("src/Domain/Order.cs", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("java"), "{text}");
    assert!(!text.contains("Domain"), "{text}");
    assert!(text.contains("# proctor layers draft: 1 layer,"), "{text}");
}

#[test]
fn a_file_with_text_that_is_not_utf8_stops_the_draft_as_it_stops_check() {
    let repo = Repo::with_files(&[("src/a.rs", "")]);
    fs::write(repo.path().join("src/b.rs"), [0xFF, 0xFE, 0xFD]).unwrap();

    let draft = repo.draft();

    assert_eq!(draft.status.code(), Some(2));
    assert_eq!(stdout(&draft), "");
    assert!(stderr(&draft).contains("src/b.rs"), "{}", stderr(&draft));
}

// Test 7: names.

#[test]
fn two_roots_with_a_folder_of_one_name_get_the_label_of_their_roots() {
    let repo = Repo::with_files(&[
        ("packages/orders/src/domain/order.ts", ""),
        ("packages/billing/src/domain/invoice.ts", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}
[layers.billing-domain]
paths = ["packages/billing/src/domain/**"]
may-import = []

[layers.orders-domain]
paths = ["packages/orders/src/domain/**"]
may-import = []
"#
        )
    );
}

#[test]
fn a_src_folder_at_the_top_is_labelled_src_and_the_top_is_labelled_top() {
    let repo = Repo::with_files(&[
        ("src/domain/a.ts", ""),
        ("domain/b.ts", ""),
        ("lib/src/domain/c.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(text.contains("[layers.lib-domain]\n"), "{text}");
    assert!(text.contains("[layers.src-domain]\n"), "{text}");
    assert!(text.contains("[layers.top-domain]\n"), "{text}");
    assert!(!text.contains("[layers.domain]"), "{text}");
}

#[test]
fn a_folder_named_root_beside_the_root_layer_is_root_2_and_the_root_layer_keeps_its_name() {
    let repo = Repo::with_files(&[("src/main.rs", ""), ("src/root/a.rs", "")]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.root]\npaths = [\"src/*\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.root-2]\npaths = [\"src/root/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_folder_named_any_is_the_layer_any_folder() {
    let repo = Repo::with_files(&[("src/any/a.rs", ""), ("src/web/b.rs", "")]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.any-folder]\npaths = [\"src/any/**\"]\n"),
        "{text}"
    );
    assert!(!text.contains("[layers.any]"), "{text}");
}

#[test]
fn a_character_that_a_name_cannot_hold_becomes_a_hyphen() {
    let repo = Repo::with_files(&[
        ("src/my.folder/a.rs", ""),
        ("src/under_score-ok/b.rs", ""),
        ("src/Mixed9@case/c.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.my-folder]\npaths = [\"src/my.folder/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.under_score-ok]\npaths = [\"src/under_score-ok/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.Mixed9-case]\npaths = [\"src/Mixed9@case/**\"]\n"),
        "{text}"
    );
}

#[test]
fn layers_of_one_root_that_share_a_name_get_numbers_in_the_byte_order_of_their_first_glob() {
    let repo = Repo::with_files(&[
        ("src/a-b/y.rs", ""),
        ("src/a b/x.rs", ""),
        ("src/a+b/z.rs", ""),
    ]);

    let text = repo.draft_text();

    // The space comes first, then `+`, then `-`: the order of the folders, not of the names.
    assert!(
        text.contains("[layers.a-b]\npaths = [\"src/a b/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.a-b-2]\npaths = [\"src/a+b/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.a-b-3]\npaths = [\"src/a-b/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_name_that_clashes_after_the_label_gets_a_number_after_the_label() {
    let repo = Repo::with_files(&[
        ("one/src/a b/x.rs", ""),
        ("one/src/a-b/y.rs", ""),
        ("two/src/a-b/z.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.one-a-b]\npaths = [\"one/src/a b/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.one-a-b-2]\npaths = [\"one/src/a-b/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.two-a-b]\npaths = [\"two/src/a-b/**\"]\n"),
        "{text}"
    );
}

#[test]
fn two_layers_that_still_clash_are_numbered_by_their_first_glob_not_by_their_roots() {
    // Both layers are `top-zed`: the root `top/src` has the label `top`, and so has the top of
    // the repository. The top comes first as a root (the empty path), but its first glob,
    // `zed/**`, comes after `top/src/zed/**` in byte order, so the other layer keeps the name.
    let repo = Repo::with_files(&[("zed/a.rs", ""), ("top/src/zed/b.rs", "")]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.top-zed]\npaths = [\"top/src/zed/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.top-zed-2]\npaths = [\"zed/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_numbered_name_never_takes_the_name_of_another_layer() {
    let repo = Repo::with_files(&[
        ("src/main.rs", ""),
        ("src/root/a.rs", ""),
        ("src/root-2/b.rs", ""),
    ]);

    let text = repo.draft_text();

    // `root-2` is a folder of its own, so the folder `root` takes the next number.
    assert!(
        text.contains("[layers.root-2]\npaths = [\"src/root-2/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.root-3]\npaths = [\"src/root/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_top_level_typescript_file_beside_a_nested_src_is_the_root_layer_of_the_top() {
    let repo = Repo::with_files(&[
        ("index.ts", ""),
        ("packages/orders/src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in the top of the repository and is one layer, root.

[layers.domain]
paths = ["packages/orders/src/domain/**"]
may-import = []

[layers.root]
paths = ["*"]
may-import = []
"#
        )
    );
    assert!(!text.contains("packages/**"));
    assert!(!text.contains("[layers.packages]"));
}

#[test]
fn the_files_directly_in_two_roots_are_two_root_layers_with_their_labels_and_two_review_lines() {
    let repo = Repo::with_files(&[
        ("index.ts", ""),
        ("lib.ts", ""),
        ("packages/orders/src/main.ts", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in packages/orders/src/ and is one layer, orders-root.
# review: 2 files sit directly in the top of the repository and are one layer, top-root.

[layers.orders-root]
paths = ["packages/orders/src/*"]
may-import = []

[layers.top-root]
paths = ["*"]
may-import = []
"#
        )
    );
}

#[test]
fn a_glob_character_in_a_folder_name_is_written_so_that_it_matches_the_folder_only() {
    let repo = Repo::with_files(&[
        (
            "src/[id]/page.ts",
            "import { page } from \"../web/page\";\n",
        ),
        ("src/web/page.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(text.contains("[layers.-id-]\n"), "{text}");
    assert!(text.contains("paths = [\"src/[[]id]/**\"]\n"), "{text}");
    // The saved map has to find the folder: no error for a glob that matches no file.
    save_draft_as_the_map(&repo);
    let output = repo.check();
    assert_ne!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn a_closing_brace_in_a_folder_name_is_written_so_that_the_saved_map_gives_no_error() {
    let repo = Repo::with_files(&[
        ("src/a}b/page.ts", "import { page } from \"../web/page\";\n"),
        ("src/web/page.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(text.contains("paths = [\"src/a[}]b/**\"]\n"), "{text}");
    save_draft_as_the_map(&repo);
    let output = repo.check();
    assert_ne!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[cfg(unix)]
#[test]
fn a_backslash_in_a_folder_name_is_written_so_that_the_saved_map_finds_the_folder() {
    let repo = Repo::with_files(&[
        (
            "src/a\\b/page.ts",
            "import { page } from \"../web/page\";\n",
        ),
        ("src/web/page.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(text.contains("paths = ['src/a[\\]b/**']\n"), "{text}");
    save_draft_as_the_map(&repo);
    let output = repo.check();
    assert_ne!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn the_except_of_root_lists_the_first_files_of_its_own_root_in_byte_order() {
    let repo = Repo::with_files(&[
        ("src/lib.rs", ""),
        ("src/web.rs", ""),
        ("src/web/a.rs", ""),
        ("src/store.rs", ""),
        ("src/store/b.rs", ""),
        ("lib/src/main.rs", ""),
        ("lib/src/ui.rs", ""),
        ("lib/src/ui/c.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains(
            "[layers.src-root]\npaths = [\"src/*\"]\nexcept = [\"src/store.rs\", \"src/web.rs\"]\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("[layers.lib-root]\npaths = [\"lib/src/*\"]\nexcept = [\"lib/src/ui.rs\"]\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.ui]\npaths = [\"lib/src/ui.rs\", \"lib/src/ui/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_tsx_file_is_drafted_and_a_csharp_file_that_is_not_utf8_is_never_read() {
    let repo = Repo::with_files(&[("src/web/page.tsx", ""), ("src/lib.ts", "")]);
    fs::create_dir_all(repo.path().join("Orders")).unwrap();
    fs::write(repo.path().join("Orders/Order.cs"), [0xFF, 0xFE]).unwrap();

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_java_file_that_is_not_utf8_stops_the_draft_as_it_stops_check() {
    let repo = Repo::with_files(&[("src/web/page.tsx", ""), ("src/lib.ts", "")]);
    fs::create_dir_all(repo.path().join("src/main/java")).unwrap();
    fs::write(repo.path().join("src/main/java/A.java"), [0xFF, 0xFE]).unwrap();

    let draft = repo.draft();

    assert_eq!(draft.status.code(), Some(2));
    assert_eq!(stdout(&draft), "");
    assert!(
        stderr(&draft).contains("src/main/java/A.java"),
        "{}",
        stderr(&draft)
    );
}

// Test 8: the lines at the top.

#[test]
fn a_repository_with_no_rust_typescript_or_java_layer_has_nothing_to_draft_and_exits_0() {
    let repo = Repo::with_files(&[("README.md", ""), ("src/main/java/com/example/A.java", "")]);

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        format!(
            "# proctor layers draft: 0 layers, with the imports as they are today.\n{FIXED_LINES}# review: no Rust, TypeScript or Java files, so there is nothing to draft.\n# review: 1 Java file isn't in this draft: its folder doesn't end in its package, or it has no package.\n"
        )
    );
}

#[test]
fn a_repository_whose_only_source_is_under_check_exclude_has_nothing_to_draft() {
    let repo = Repo::with_config("[check]\nexclude = [\"src/**\"]\n");
    repo.write("src/a.rs", "");

    assert!(
        repo.draft_text().ends_with(
            "# review: no Rust, TypeScript or Java files, so there is nothing to draft.\n"
        )
    );
}

#[test]
fn an_empty_repository_has_nothing_to_draft_and_exits_0() {
    let repo = Repo::new();

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "# proctor layers draft: 0 layers, with the imports as they are today.\n{FIXED_LINES}# review: no Rust, TypeScript or Java files, so there is nothing to draft.\n"
        )
    );
}

#[test]
fn one_folder_gives_one_layer_and_the_one_layer_only_line_and_exits_0() {
    let repo = Repo::with_files(&[("src/web/a.rs", ""), ("src/web/b.rs", "")]);

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            r#"# proctor layers draft: 1 layer, with the imports as they are today.
{FIXED_LINES}# review: one layer only. A map needs two, and proctor doesn't invent folders.

[layers.web]
paths = ["src/web/**"]
may-import = []
"#
        )
    );
}

#[test]
fn no_folder_gives_the_root_layer_alone_with_both_lines_and_exits_0() {
    let repo = Repo::with_files(&[("src/main.rs", ""), ("src/lib.rs", "")]);

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            r#"# proctor layers draft: 1 layer, with the imports as they are today.
{FIXED_LINES}# review: one layer only. A map needs two, and proctor doesn't invent folders.
# review: 2 files sit directly in src/ and are one layer, root.

[layers.root]
paths = ["src/*"]
may-import = []
"#
        )
    );
}

#[test]
fn two_layers_have_no_one_layer_only_line() {
    let repo = Repo::with_files(&[("src/web/a.rs", ""), ("src/store/b.rs", "")]);

    let text = repo.draft_text();

    assert!(!text.contains("one layer only"), "{text}");
    assert!(!text.contains("nothing to draft"), "{text}");
    assert!(text.contains("# proctor layers draft: 2 layers,"), "{text}");
}

#[test]
fn a_root_with_no_file_directly_in_it_has_no_root_layer_and_no_line() {
    let repo = Repo::with_files(&[("src/web/a.rs", ""), ("src/store/b.rs", "")]);

    let text = repo.draft_text();

    assert!(!text.contains("root"), "{text}");
    assert!(!text.contains("review:"), "{text}");
}

#[test]
fn the_files_line_says_one_file_sits_or_n_files_sit() {
    let one = Repo::with_files(&[("src/main.rs", ""), ("src/web/a.rs", "")]);
    let many = Repo::with_files(&[
        ("src/main.rs", ""),
        ("src/lib.rs", ""),
        ("src/util.rs", ""),
        ("src/web/a.rs", ""),
    ]);

    assert!(
        one.draft_text()
            .contains("\n# review: 1 file sits directly in src/ and is one layer, root.\n")
    );
    assert!(
        many.draft_text()
            .contains("\n# review: 3 files sit directly in src/ and are one layer, root.\n")
    );
}

#[test]
fn the_files_line_of_the_top_of_the_repository_reads_the_top_of_the_repository() {
    let repo = Repo::with_files(&[("build.rs", ""), ("tests/a.rs", "")]);

    let text = repo.draft_text();

    assert!(
        text.contains(
            "\n# review: 1 file sits directly in the top of the repository and is one layer, root.\n"
        ),
        "{text}"
    );
    assert!(text.contains("[layers.root]\npaths = [\"*\"]\n"), "{text}");
}

#[test]
fn a_first_file_is_not_counted_among_the_files_of_the_root_layer() {
    let repo = Repo::with_files(&[("src/lib.rs", ""), ("src/web.rs", ""), ("src/web/a.rs", "")]);

    assert!(
        repo.draft_text()
            .contains("\n# review: 1 file sits directly in src/ and is one layer, root.\n")
    );
}

// Test 7 (the rest): a source root inside a layer's folder.

#[test]
fn a_source_root_inside_a_layers_folder_is_under_that_layers_except() {
    let repo = Repo::with_files(&[
        ("src/domain/order.ts", ""),
        ("src/web/page.ts", ""),
        ("src/web/src/inner.ts", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 3 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in src/web/src/ and is one layer, root.

[layers.domain]
paths = ["src/domain/**"]
may-import = []

[layers.root]
paths = ["src/web/src/*"]
may-import = []

[layers.web]
paths = ["src/web/**"]
except = ["src/web/src/**"]
may-import = []
"#
        )
    );
}

#[test]
fn a_packages_folder_over_a_nested_root_has_that_root_under_its_except() {
    let repo = Repo::with_files(&[
        ("index.ts", ""),
        ("packages/shared.ts", ""),
        ("packages/orders/src/domain/order.ts", ""),
        ("packages/orders/src/web/page.ts", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 4 layers, with the imports as they are today.
{FIXED_LINES}# review: 1 file sits directly in the top of the repository and is one layer, root.

[layers.domain]
paths = ["packages/orders/src/domain/**"]
may-import = []

[layers.packages]
paths = ["packages/**"]
except = ["packages/orders/src/**"]
may-import = []

[layers.root]
paths = ["*"]
may-import = []

[layers.web]
paths = ["packages/orders/src/web/**"]
may-import = []
"#
        )
    );
}

#[test]
fn only_the_outermost_nested_root_is_under_the_except() {
    let repo = Repo::with_files(&[
        ("src/domain/order.ts", ""),
        ("src/web/page.ts", ""),
        ("src/web/src/inner.ts", ""),
        ("src/web/src/deep/src/core.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nexcept = [\"src/web/src/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_nested_root_is_not_under_the_except_of_the_layer_of_the_files_directly_in_the_outer_root() {
    let repo = Repo::with_files(&[
        ("src/lib.ts", ""),
        ("src/web/page.ts", ""),
        ("src/web/src/inner.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.src-root]\npaths = [\"src/*\"]\nmay-import = []\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nexcept = [\"src/web/src/**\"]\n"),
        "{text}"
    );
}

#[test]
fn a_left_out_file_inside_a_nested_root_is_taken_out_by_the_nested_root_and_by_its_own_layer() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", STOPPED),
        ("src/domain/order.rs", ""),
        ("src/web/page.rs", ""),
        ("src/web/src/inner.rs", ""),
        ("src/web/src/inner.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nexcept = [\"src/web/src/**\"]\n"),
        "{text}"
    );
    assert!(
        text.contains(
            "[layers.root]\npaths = [\"src/web/src/*\"]\nexcept = [\"src/web/src/**/*.ts\"]\n"
        ),
        "{text}"
    );
}

#[test]
fn a_nested_root_makes_a_draft_that_saved_as_the_map_gives_no_error_and_no_finding() {
    let repo = Repo::with_files(&[
        ("index.ts", ""),
        ("packages/shared.ts", ""),
        ("packages/orders/src/domain/order.ts", ""),
        ("packages/orders/src/web/page.ts", ""),
        ("src/domain/order.ts", ""),
        (
            "src/web/page.ts",
            "import { order } from \"../domain/order\";\n",
        ),
        ("src/web/src/inner.ts", "import \"../page\";\n"),
    ]);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// Test 9, and the TypeScript rows of "The lines at the top": a `tsconfig` that sets `"paths"`.

const WITH_PATHS: &str = "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"src/*\"] } } }\n";
const WITHOUT_PATHS: &str = "{ \"compilerOptions\": { \"strict\": true } }\n";
/// A `tsconfig` that a row of "When proctor can't read it" stops: its `extends` names no file.
const STOPPED: &str = "{ \"extends\": \"./gone.json\" }\n";
/// What the review line of a [`STOPPED`] file says after its path.
const STOPPED_REASON: &str =
    "`extends` names `./gone.json`, which is not a file that git would commit.";

#[test]
fn a_repository_whose_one_tsconfig_is_stopped_gets_the_fixed_lines_that_review_line_and_no_table() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", STOPPED),
        ("src/a.ts", ""),
        ("src/web/b.tsx", ""),
    ]);

    let output = repo.draft();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        format!(
            "# proctor layers draft: 0 layers, with the imports as they are today.\n{FIXED_LINES}# review: tsconfig.json: {STOPPED_REASON} The 2 TypeScript files under the top of the repository aren't in this draft.\n"
        )
    );
}

#[test]
fn a_tsconfig_over_one_typescript_file_uses_the_singular_words() {
    let repo = Repo::with_files(&[("src/web/tsconfig.json", STOPPED), ("src/web/a.ts", "")]);

    assert_eq!(
        repo.draft_text(),
        format!(
            "# proctor layers draft: 0 layers, with the imports as they are today.\n{FIXED_LINES}# review: src/web/tsconfig.json: {STOPPED_REASON} The 1 TypeScript file under src/web/ isn't in this draft.\n"
        )
    );
}

#[test]
fn a_tsconfig_that_sets_no_paths_gives_no_line_and_leaves_no_file_out() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITHOUT_PATHS),
        ("src/web/a.ts", ""),
        ("src/domain/b.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("tsconfig"), "{text}");
    assert!(!text.contains("except"), "{text}");
    assert!(text.contains("# proctor layers draft: 2 layers,"), "{text}");
}

#[test]
fn a_stopped_tsconfig_over_no_typescript_file_gives_no_line() {
    let repo = Repo::with_files(&[
        ("tools/tsconfig.json", STOPPED),
        ("src/web/a.rs", ""),
        ("src/domain/b.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("tsconfig"), "{text}");
    assert!(!text.contains("except"), "{text}");
}

#[test]
fn a_folder_that_holds_typescript_beside_other_files_gets_one_except_for_each_ending() {
    let repo = Repo::with_files(&[
        ("src/web/tsconfig.json", STOPPED),
        ("src/web/a.ts", ""),
        ("src/web/forms/b.tsx", ""),
        ("src/web/forms/c.tsx", ""),
        ("src/web/handler.rs", ""),
        ("src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}# review: src/web/tsconfig.json: {STOPPED_REASON} The 3 TypeScript files under src/web/ aren't in this draft.

[layers.domain]
paths = ["src/domain/**"]
may-import = []

[layers.web]
paths = ["src/web/**"]
except = ["src/web/**/*.ts", "src/web/**/*.tsx"]
may-import = []
"#
        )
    );
}

#[test]
fn a_tsconfig_above_the_layers_folder_puts_the_except_at_the_layers_folder() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", STOPPED),
        ("src/web/a.ts", ""),
        ("src/web/handler.rs", ""),
        ("src/domain/b.mts", ""),
        ("src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}# review: tsconfig.json: {STOPPED_REASON} The 2 TypeScript files under the top of the repository aren't in this draft.

[layers.domain]
paths = ["src/domain/**"]
except = ["src/domain/**/*.mts"]
may-import = []

[layers.web]
paths = ["src/web/**"]
except = ["src/web/**/*.ts"]
may-import = []
"#
        )
    );
}

#[test]
fn a_tsconfig_inside_the_layers_folder_puts_the_except_at_the_tsconfigs_folder() {
    let repo = Repo::with_files(&[
        ("src/web/forms/tsconfig.json", STOPPED),
        ("src/web/forms/f.ts", ""),
        ("src/web/g.ts", ""),
        ("src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        text,
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}# review: src/web/forms/tsconfig.json: {STOPPED_REASON} The 1 TypeScript file under src/web/forms/ isn't in this draft.

[layers.domain]
paths = ["src/domain/**"]
may-import = []

[layers.web]
paths = ["src/web/**"]
except = ["src/web/forms/**/*.ts"]
may-import = []
"#
        )
    );
}

#[test]
fn a_folder_whose_only_typescript_files_are_left_out_makes_no_layer() {
    let repo = Repo::with_files(&[
        ("src/web/tsconfig.json", STOPPED),
        ("src/web/a.ts", ""),
        ("src/domain/order.rs", ""),
        ("src/data/store.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(text.contains("# proctor layers draft: 2 layers,"), "{text}");
    assert!(!text.contains("[layers.web]"), "{text}");
}

#[test]
fn the_files_directly_in_a_root_that_a_stopped_tsconfig_covers_are_left_out_of_its_root_layer() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", STOPPED),
        ("src/index.ts", ""),
        ("src/main.rs", ""),
        ("src/web/handler.rs", ""),
        ("src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("# review: 1 file sits directly in src/ and is one layer, root.\n"),
        "{text}"
    );
    assert!(
        text.contains("[layers.root]\npaths = [\"src/*\"]\nexcept = [\"src/**/*.ts\"]\n"),
        "{text}"
    );
}

#[test]
fn each_stopped_tsconfig_gets_its_line_in_the_byte_order_of_its_path() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", STOPPED),
        ("tsconfig.build.json", WITHOUT_PATHS),
        ("index.ts", ""),
        ("apps/web/tsconfig.json", STOPPED),
        ("apps/web/index.ts", ""),
    ]);

    let text = repo.draft_text();

    let lines: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("# review: ") && line.contains("TypeScript file"))
        .collect();
    assert_eq!(
        lines,
        [
            format!(
                "# review: apps/web/tsconfig.json: {STOPPED_REASON} The 1 TypeScript file under apps/web/ isn't in this draft."
            ),
            format!(
                "# review: tsconfig.json: {STOPPED_REASON} The 2 TypeScript files under the top of the repository aren't in this draft."
            ),
        ]
    );
}

#[test]
fn the_stopped_tsconfig_lines_come_after_the_root_lines_and_the_java_and_csharp_lines() {
    let repo = Repo::with_files(&[
        ("src/web/tsconfig.json", STOPPED),
        ("src/web/a.ts", ""),
        ("src/web/handler.rs", ""),
        ("src/lib.rs", ""),
        ("src/Order.java", ""),
        ("Orders/Order.cs", ""),
    ]);

    let text = repo.draft_text();

    let review: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("# review:"))
        .map(|line| line.split_once(',').map_or(line, |(head, _)| head))
        .collect();
    assert_eq!(
        review,
        [
            "# review: 1 file sits directly in src/ and is one layer",
            "# review: 1 Java file isn't in this draft: its folder doesn't end in its package",
            "# review: 1 C# file isn't in this draft. Its layer is written by hand.",
            "# review: src/web/tsconfig.json: `extends` names `./gone.json`",
        ]
    );
}

#[test]
fn the_draft_with_aliased_typescript_saved_as_the_map_gives_no_error_and_no_finding() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/a.ts", ""),
        ("src/web/handler.rs", "use crate::domain::order::Order;\n"),
        ("src/web/forms/tsconfig.app.json", WITH_PATHS),
        ("src/web/forms/f.tsx", ""),
        ("src/domain/order.rs", ""),
        ("src/domain/b.mts", ""),
        ("src/index.ts", ""),
        ("src/lib.rs", "mod domain;\nuse crate::web::handler;\n"),
    ]);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_one_l1_finding_of_the_saved_draft_is_a_relative_import_of_a_left_out_typescript_file() {
    let repo = Repo::with_files(&[
        ("src/web/tsconfig.json", STOPPED),
        ("src/web/a.ts", ""),
        ("src/web/handler.rs", ""),
        (
            "src/domain/order.ts",
            "import \"./extra\";\nimport \"../web/a\";\n",
        ),
        ("src/domain/extra.ts", ""),
    ]);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found = stdout(&output);
    assert_eq!(found.lines().count(), 1, "{found}");
    assert!(found.starts_with("src/domain/order.ts:2:"), "{found}");
}

#[cfg(unix)]
#[test]
fn a_tsconfig_that_cannot_be_read_stops_the_draft_as_it_stops_check() {
    use std::os::unix::fs::PermissionsExt;

    let repo = Repo::with_files(&[("tsconfig.json", WITH_PATHS), ("src/a.ts", "")]);
    let path = repo.path().join("tsconfig.json");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&path).is_ok() {
        // The user can read any file (the super-user): the test cannot make the file unreadable.
        return;
    }

    let draft = repo.draft();

    assert_eq!(draft.status.code(), Some(2));
    assert_eq!(stdout(&draft), "");
    assert!(
        stderr(&draft).contains("tsconfig.json: cannot read the file"),
        "{}",
        stderr(&draft)
    );
}

// Test 6 of docs/design/ts-aliases.md: the draft drafts aliased TypeScript files.

#[test]
fn an_import_through_an_alias_is_an_arrow_like_a_relative_one() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        (
            "src/web/page.ts",
            "import { order } from \"@/domain/order\";\n",
        ),
        ("src/domain/order.ts", ""),
    ]);

    assert_eq!(
        repo.draft_text(),
        format!(
            r#"# proctor layers draft: 2 layers, with the imports as they are today.
{FIXED_LINES}
[layers.domain]
paths = ["src/domain/**"]
may-import = []

[layers.web]
paths = ["src/web/**"]
may-import = [
  "domain",
]
"#
        )
    );
}

#[test]
fn the_draft_of_aliased_files_saved_as_the_map_gives_no_error_and_no_finding() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", "import \"@/store/db\";\n"),
        ("src/store/db.ts", ""),
    ]);

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn deleting_the_line_of_an_aliased_arrow_makes_the_aliased_import_an_l1_finding() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", ""),
    ]);
    save_draft_as_the_map(&repo);
    let saved = fs::read_to_string(repo.path().join(".proctor/config.toml")).unwrap();
    let edited = saved.replacen("  \"domain\",\n", "", 1);
    assert_ne!(saved, edited);
    repo.write(".proctor/config.toml", &edited);

    let output = repo.check();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found = stdout(&output);
    assert_eq!(found.lines().count(), 1, "{found}");
    assert!(found.starts_with("src/web/page.ts:1:"), "{found}");
}

#[test]
fn a_cycle_that_only_an_alias_closes_is_marked_and_found_by_l2() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", "import \"@/web/page\";\n"),
    ]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 2);
}

#[test]
fn an_alias_across_packages_makes_an_arrow_between_their_layers() {
    let repo = Repo::with_files(&[
        (
            "shop/tsconfig.json",
            "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"../app/src/*\"] } } }\n",
        ),
        ("shop/src/ui/page.ts", "import \"@/lib/money\";\n"),
        ("app/src/lib/money.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.ui]\npaths = [\"shop/src/ui/**\"]\nmay-import = [\n  \"lib\",\n]\n"),
        "{text}"
    );
    save_draft_as_the_map(&repo);
    let output = repo.check();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn an_alias_to_a_library_or_to_no_file_makes_no_arrow() {
    let repo = Repo::with_files(&[
        (
            "tsconfig.json",
            "{ \"compilerOptions\": { \"paths\": { \"@lib/*\": [\"node_modules/lib/*\"], \"@/*\": [\"src/*\"] } } }\n",
        ),
        (
            "src/web/page.ts",
            "import \"@lib/x\";\nimport \"@/nowhere/y\";\n",
        ),
        ("src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n"),
        "{text}"
    );
}

#[test]
fn a_tsconfig_with_only_a_base_url_makes_a_bare_import_of_a_committed_file_an_arrow() {
    let repo = Repo::with_files(&[
        (
            "tsconfig.json",
            "{ \"compilerOptions\": { \"baseUrl\": \"src\" } }\n",
        ),
        ("src/web/page.ts", "import \"domain/order\";\n"),
        ("src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains("[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\n  \"domain\",\n]\n"),
        "{text}"
    );
}

#[test]
fn a_tsconfig_that_sets_paths_gives_no_review_line_when_a_chain_reads_it() {
    let repo = Repo::with_files(&[
        (
            "tsconfig.json",
            "{ \"extends\": \"./tsconfig.base.json\" }\n",
        ),
        ("tsconfig.base.json", WITH_PATHS),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("tsconfig"), "{text}");
    assert!(
        text.contains("may-import = [\n  \"domain\",\n]\n"),
        "{text}"
    );
}

#[test]
fn a_base_tsconfig_in_a_hidden_folder_is_read_and_its_paths_make_an_arrow() {
    let repo = Repo::with_files(&[
        (
            "tsconfig.json",
            "{ \"extends\": \"./.config/base.json\" }\n",
        ),
        (
            ".config/base.json",
            "{ \"compilerOptions\": { \"paths\": { \"@/*\": [\"${configDir}/src/*\"] } } }\n",
        ),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("# review: tsconfig.json"), "{text}");
    assert!(
        text.contains("may-import = [\n  \"domain\",\n]\n"),
        "{text}"
    );
}

#[test]
fn a_paths_key_that_no_chain_reads_leaves_out_the_files_under_it_and_names_the_file() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITHOUT_PATHS),
        ("tsconfig.app.json", WITH_PATHS),
        ("src/web/a.ts", ""),
        ("src/domain/order.rs", ""),
        ("src/data/store.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains(
            "\n# review: tsconfig.app.json sets \"paths\", and no tsconfig.json that governs these files reads it. The 1 TypeScript file under the top of the repository isn't in this draft.\n"
        ),
        "{text}"
    );
    assert!(!text.contains("[layers.web]"), "{text}");
}

#[test]
fn a_tsconfig_that_is_not_json_leaves_out_the_files_under_it_and_says_so() {
    let repo = Repo::with_files(&[
        ("app/tsconfig.json", "{ // a comment\n}\n"),
        ("app/src/web/a.ts", ""),
        ("app/src/web/b.ts", ""),
        ("app/src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    let line = text
        .lines()
        .find(|line| line.starts_with("# review: app/tsconfig.json"))
        .unwrap_or_else(|| panic!("no line for the file in {text}"));
    assert!(
        line.starts_with("# review: app/tsconfig.json: the file is not valid JSON ("),
        "{line}"
    );
    assert!(
        line.ends_with(
            "proctor reads strict JSON, so comments and trailing commas are not allowed. The 2 TypeScript files under app/ aren't in this draft."
        ),
        "{line}"
    );
    assert!(!text.contains("[layers.web]"), "{text}");
}

#[test]
fn an_extends_circle_leaves_out_the_files_under_it_and_names_the_chain() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", "{ \"extends\": \"./base.json\" }\n"),
        ("base.json", "{ \"extends\": \"./tsconfig.json\" }\n"),
        ("src/web/a.ts", ""),
        ("src/domain/order.rs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains(
            "\n# review: the `extends` chain goes round in a circle: tsconfig.json -> base.json -> tsconfig.json. The 1 TypeScript file under the top of the repository isn't in this draft.\n"
        ),
        "{text}"
    );
}

#[test]
fn a_stopped_tsconfig_leaves_out_its_own_files_and_not_those_of_a_tsconfig_that_reads_fine() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/page.ts", "import \"@/domain/order\";\n"),
        ("src/domain/order.ts", ""),
        ("legacy/tsconfig.json", STOPPED),
        ("legacy/old.ts", ""),
    ]);

    let text = repo.draft_text();

    let review: Vec<&str> = text
        .lines()
        .filter(|line| line.starts_with("# review:"))
        .collect();
    assert_eq!(
        review,
        [format!(
            "# review: legacy/tsconfig.json: {STOPPED_REASON} The 1 TypeScript file under legacy/ isn't in this draft."
        )]
    );
    assert!(
        text.contains("may-import = [\n  \"domain\",\n]\n"),
        "{text}"
    );
}

#[test]
fn a_stopped_tsconfig_that_covers_no_drafted_typescript_file_gives_no_line() {
    let repo = Repo::with_files(&[
        ("tools/tsconfig.json", STOPPED),
        ("tools/run.rs", ""),
        ("src/web/a.ts", ""),
        ("src/domain/b.ts", ""),
    ]);

    let text = repo.draft_text();

    assert!(!text.contains("tsconfig"), "{text}");
    assert!(text.contains("# proctor layers draft: 3 layers,"), "{text}");
    assert!(text.contains("[layers.web]"), "{text}");
}

// The C# line. The Java lines are in `tests/layers_draft_java.rs`.

#[test]
fn csharp_files_get_one_line_with_their_count() {
    let repo = Repo::with_files(&[
        ("src/web/a.rs", ""),
        ("src/domain/b.rs", ""),
        ("Orders/Order.cs", ""),
        ("Orders/Item.cs", ""),
    ]);

    let text = repo.draft_text();

    assert!(
        text.contains(
            "\n# review: 2 C# files aren't in this draft. Their layers are written by hand.\n"
        ),
        "{text}"
    );
}

#[test]
fn one_csharp_file_uses_the_singular_line_and_a_file_that_check_exclude_skips_is_not_counted() {
    let repo = Repo::with_config("[check]\nexclude = [\"generated/**\"]\n");
    repo.write("src/web/a.rs", "");
    repo.write("src/domain/b.rs", "");
    repo.write("Orders/Order.cs", "");
    repo.write("generated/Item.cs", "");

    let text = repo.draft_text();

    assert!(
        text.contains("\n# review: 1 C# file isn't in this draft. Its layer is written by hand.\n"),
        "{text}"
    );
}

#[test]
fn a_repository_with_no_java_or_csharp_file_has_no_such_line() {
    let repo = Repo::with_files(&[("src/web/a.rs", ""), ("src/domain/b.rs", "")]);

    let text = repo.draft_text();

    assert!(!text.contains("Java"), "{text}");
    assert!(!text.contains("C#"), "{text}");
}

// The command in the help.

#[test]
fn help_lists_the_layers_command_and_layers_help_lists_draft() {
    let top = Command::cargo_bin("proctor")
        .unwrap()
        .arg("--help")
        .output()
        .unwrap();
    let layers = Command::cargo_bin("proctor")
        .unwrap()
        .args(["layers", "--help"])
        .output()
        .unwrap();
    let draft = Command::cargo_bin("proctor")
        .unwrap()
        .args(["layers", "draft", "--help"])
        .output()
        .unwrap();

    assert_eq!(top.status.code(), Some(0));
    assert!(
        stdout(&top)
            .lines()
            .any(|line| line.trim_start().starts_with("layers ")),
        "{}",
        stdout(&top)
    );
    assert_eq!(layers.status.code(), Some(0));
    assert!(
        stdout(&layers)
            .lines()
            .any(|line| line.trim_start().starts_with("draft ")),
        "{}",
        stdout(&layers)
    );
    assert_eq!(draft.status.code(), Some(0));
    let help = stdout(&draft);
    assert!(help.contains("never writes a file"), "{help}");
    assert!(help.contains("`check.exclude`"), "{help}");
}

// The two marks on an entry (test 10, and the L2 halves of tests 2, 6 and 9).

/// The folders that the naming mark takes as the importing side, as the design writes them.
const INNER_FOLDERS: [&str; 3] = ["domain", "model", "entities"];

/// The folders that the naming mark takes as the imported side, as the design writes them.
const OUTER_FOLDERS: [&str; 12] = [
    "web",
    "api",
    "http",
    "ui",
    "cli",
    "controllers",
    "handlers",
    "db",
    "storage",
    "persistence",
    "infrastructure",
    "infra",
];

/// The naming mark of the arrow from the layer `from` to the layer `to`.
fn naming(from: &str, to: &str) -> String {
    format!("a layer named `{from}` doesn't usually import one named `{to}`")
}

/// The entry of `to` in a `may-import` list, with its `mark` when it has one.
fn entry(to: &str, mark: Option<&str>) -> String {
    match mark {
        Some(mark) => format!("  \"{to}\",  # review: {mark}\n"),
        None => format!("  \"{to}\",\n"),
    }
}

/// The `may-import` list of `layer` in `text`, as the lines between its brackets.
fn list_of(text: &str, layer: &str) -> String {
    let header = format!("[layers.{layer}]\n");
    assert!(text.contains(&header), "no layer {layer} in {text}");
    let table = text.split(&header).nth(1).unwrap();
    let after = table.split("may-import = [\n").nth(1).unwrap_or("");
    after.split("]\n").next().unwrap_or("").to_owned()
}

#[test]
fn each_pair_of_the_fixed_list_gets_the_naming_mark_and_no_other_pair_does() {
    // Each inner folder imports each outer folder, and nothing imports the other way.
    let mut files: Vec<(String, String)> = Vec::new();
    for outer in OUTER_FOLDERS {
        files.push((format!("src/{outer}/mod.rs"), String::new()));
    }
    for inner in INNER_FOLDERS {
        let mut uses = String::new();
        for outer in OUTER_FOLDERS {
            uses.push_str("use crate::");
            uses.push_str(outer);
            uses.push_str("::x;\n");
        }
        files.push((format!("src/{inner}/mod.rs"), uses));
    }
    let listed: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let text = Repo::with_files(&listed).draft_text();

    // The entries are in the byte order of the names.
    let mut outers = OUTER_FOLDERS.to_vec();
    outers.sort_unstable();
    for inner in INNER_FOLDERS {
        let expected: String = outers
            .iter()
            .map(|outer| entry(outer, Some(&naming(inner, outer))))
            .collect();
        assert_eq!(list_of(&text, inner), expected, "{inner}");
    }
    for outer in OUTER_FOLDERS {
        assert!(
            text.contains(&format!(
                "[layers.{outer}]\npaths = [\"src/{outer}/**\"]\nmay-import = []\n"
            )),
            "{text}"
        );
    }
}

#[test]
fn the_naming_mark_matches_the_whole_folder_name_in_any_letter_case() {
    let text = Repo::with_files(&[
        ("src/Domain/a.ts", "import \"../API/x\";\n"),
        ("src/API/x.ts", ""),
        ("src/ENTITIES/a.ts", "import \"../Infra/x\";\n"),
        ("src/Infra/x.ts", ""),
        ("src/mOdEl/a.ts", "import \"../wEb/x\";\n"),
        ("src/wEb/x.ts", ""),
    ])
    .draft_text();

    assert_eq!(
        list_of(&text, "Domain"),
        entry("API", Some(&naming("Domain", "API")))
    );
    assert_eq!(
        list_of(&text, "ENTITIES"),
        entry("Infra", Some(&naming("ENTITIES", "Infra")))
    );
    assert_eq!(
        list_of(&text, "mOdEl"),
        entry("wEb", Some(&naming("mOdEl", "wEb")))
    );
}

#[test]
fn a_pair_that_is_not_on_the_fixed_list_gets_no_naming_mark() {
    let text = Repo::with_files(&[
        // An outer folder importing an inner one, and an inner one importing an inner one.
        ("src/web/a.ts", "import \"../domain/x\";\n"),
        ("src/model/a.ts", "import \"../domain/x\";\n"),
        ("src/domain/x.ts", ""),
        // A folder name that holds a listed name is not that name.
        ("src/domains/a.ts", "import \"../webs/x\";\n"),
        ("src/webs/x.ts", ""),
        ("src/my-domain/a.ts", "import \"../web-ui/x\";\n"),
        ("src/web-ui/x.ts", ""),
        ("src/domain2/a.ts", "import \"../ui2/x\";\n"),
        ("src/ui2/x.ts", ""),
        // A listed outer folder imported by a folder that is not an inner one.
        ("src/services/a.ts", "import \"../db/x\";\n"),
        ("src/db/x.ts", ""),
        // Files directly in the root are a layer with no folder.
        ("src/main.ts", "import \"./storage/x\";\n"),
        ("src/storage/x.ts", ""),
    ])
    .draft_text();

    assert!(!text.contains("usually import"), "{text}");
}

#[test]
fn an_arrow_with_both_marks_has_both_joined_by_a_semicolon_and_stays_in_its_list() {
    let text = Repo::with_files(&[
        ("src/domain/a.rs", "use crate::storage::x;\n"),
        ("src/storage/mod.rs", "use crate::domain::y;\n"),
        ("src/domain/mod.rs", ""),
    ])
    .draft_text();

    assert_eq!(
        list_of(&text, "domain"),
        "  \"storage\",  # review: on a cycle: domain → storage → domain; a layer named `domain` doesn't usually import one named `storage`\n"
    );
    // The way back is not a pair of the list: it has the cycle mark alone.
    assert_eq!(
        list_of(&text, "storage"),
        "  \"domain\",  # review: on a cycle: storage → domain → storage\n"
    );
}

#[test]
fn the_naming_mark_prints_the_final_names_of_the_layers_and_not_the_folders() {
    let text = Repo::with_files(&[
        ("packages/orders/src/domain/a.ts", "import \"../web/x\";\n"),
        ("packages/orders/src/web/x.ts", ""),
        ("packages/billing/src/domain/b.ts", ""),
    ])
    .draft_text();

    assert_eq!(
        list_of(&text, "orders-domain"),
        entry("web", Some(&naming("orders-domain", "web")))
    );
}

#[test]
fn an_arrow_on_a_cycle_through_three_layers_spells_the_shortest_way_back() {
    let text = Repo::with_files(&[
        ("src/a/mod.rs", "use crate::b::x;\n"),
        ("src/b/mod.rs", "use crate::c::x;\n"),
        ("src/c/mod.rs", "use crate::a::x;\nuse crate::b::x;\n"),
    ])
    .draft_text();

    assert_eq!(
        list_of(&text, "a"),
        entry("b", Some("on a cycle: a → b → c → a"))
    );
    assert_eq!(
        list_of(&text, "b"),
        entry("c", Some("on a cycle: b → c → b"))
    );
    assert_eq!(
        list_of(&text, "c"),
        format!(
            "{}{}",
            entry("a", Some("on a cycle: c → a → b → c")),
            entry("b", Some("on a cycle: c → b → c"))
        )
    );
}

#[test]
fn an_arrow_off_every_cycle_has_no_mark() {
    let text = Repo::with_files(&[
        ("src/a/mod.rs", "use crate::b::x;\n"),
        ("src/b/mod.rs", "use crate::c::x;\n"),
        ("src/c/mod.rs", ""),
    ])
    .draft_text();

    assert!(!text.contains("on a cycle"), "{text}");
    assert_eq!(list_of(&text, "a"), entry("b", None));
}

#[test]
fn a_circle_closed_only_by_an_import_type_makes_no_cycle_mark_and_the_arrow_stays() {
    let text = Repo::with_files(&[
        ("src/web/a.ts", "import \"../core/b\";\n"),
        ("src/core/b.ts", "import type { A } from \"../web/a\";\n"),
    ])
    .draft_text();

    assert!(!text.contains("on a cycle"), "{text}");
    assert_eq!(list_of(&text, "core"), entry("web", None));
    assert_eq!(list_of(&text, "web"), entry("core", None));
}

#[test]
fn a_circle_closed_by_an_import_that_mixes_a_type_and_a_value_is_on_a_cycle() {
    let text = Repo::with_files(&[
        ("src/web/a.ts", "import \"../core/b\";\n"),
        (
            "src/core/b.ts",
            "import { type A, helper } from \"../web/a\";\n",
        ),
    ])
    .draft_text();

    assert_eq!(
        list_of(&text, "core"),
        entry("web", Some("on a cycle: core → web → core"))
    );
}

// Test 2, its L2 half: the findings of the saved draft are the arrows it marked.

/// The draft of `repo` saved as its `[layers]` table, with the `layers` pack on at edition 2, so
/// that L1 and L2 run.
fn save_draft_with_the_pack_on(repo: &Repo) {
    let draft = repo.draft_text();
    repo.write(
        ".proctor/config.toml",
        &format!("[packs]\nlayers = {{ level = \"required\", reviewed = 2 }}\n\n{draft}"),
    );
}

/// Each arrow that `draft` marks as on a cycle, as `(from, to, way)`: the layer of the list, the
/// entry, and the cycle that the mark spells.
fn marked_arrows(draft: &str) -> Vec<(String, String, String)> {
    let mut layer = String::new();
    let mut found = Vec::new();
    for line in draft.lines() {
        if let Some(name) = line
            .strip_prefix("[layers.")
            .and_then(|rest| rest.strip_suffix(']'))
        {
            name.clone_into(&mut layer);
        }
        let Some((entry, mark)) = line.split_once(",  # review: on a cycle: ") else {
            continue;
        };
        let way = mark.split("; ").next().unwrap().to_owned();
        found.push((
            layer.clone(),
            entry.trim().trim_matches('"').to_owned(),
            way,
        ));
    }
    found
}

/// Each L2 finding of `output`, as `(from, to, way)`.
fn l2_findings(output: &Output) -> Vec<(String, String, String)> {
    stdout(output)
        .lines()
        .filter(|line| line.contains("L2[no-layer-cycle]"))
        .map(|line| {
            let words = line.split_once("layer `").unwrap().1;
            let (from, rest) = words.split_once("` imports layer `").unwrap();
            let (to, rest) = rest.split_once("`, and `").unwrap();
            let way = rest
                .split_once("leads back to it: ")
                .unwrap()
                .1
                .split_once("; fix:")
                .unwrap()
                .0;
            (from.to_owned(), to.to_owned(), way.to_owned())
        })
        .collect()
}

/// Assert that the draft of `repo`, saved as the map with the pack on, gives no configuration
/// error and no L1 finding, and gives as L2 findings exactly the arrows that the draft marks.
/// Returns how many arrows it marks.
fn assert_saved_draft_gives_the_marked_arrows(repo: &Repo) -> usize {
    save_draft_with_the_pack_on(repo);
    let saved = fs::read_to_string(repo.path().join(".proctor/config.toml")).unwrap();
    let mut marked = marked_arrows(&saved);
    marked.sort();

    let output = repo.check();

    let mut found = l2_findings(&output);
    found.sort();
    assert_eq!(found, marked, "{}", stdout(&output));
    let text = stdout(&output);
    assert!(!text.contains("L1["), "{text}");
    let expected_exit = i32::from(!marked.is_empty());
    assert_eq!(
        output.status.code(),
        Some(expected_exit),
        "{}",
        stderr(&output)
    );
    marked.len()
}

#[test]
fn the_worked_case_saved_with_the_pack_on_gives_the_l2_findings_of_its_marked_arrows() {
    let repo = Repo::with_files(PROCTOR_SHAPED);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 5);
}

#[test]
fn a_three_layer_circle_saved_with_the_pack_on_gives_one_l2_finding_for_each_marked_arrow() {
    let repo = Repo::with_files(&[
        ("src/a/mod.rs", "use crate::b::x;\n"),
        ("src/b/mod.rs", "use crate::c::x;\n"),
        (
            "src/c/mod.rs",
            "use crate::a::x;\nuse crate::b::x;\nuse crate::d::x;\n",
        ),
        ("src/d/mod.rs", ""),
    ]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 4);
}

#[test]
fn a_draft_with_no_cycle_saved_with_the_pack_on_gives_no_finding() {
    let repo = Repo::with_files(&[("src/a/mod.rs", "use crate::b::x;\n"), ("src/b/mod.rs", "")]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 0);
}

#[test]
fn a_type_only_circle_saved_with_the_pack_on_gives_no_l2_finding() {
    let repo = Repo::with_files(&[
        ("src/web/a.ts", "import \"../core/b\";\n"),
        ("src/core/b.ts", "import type { A } from \"../web/a\";\n"),
    ]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 0);
}

#[test]
fn a_circle_through_a_rust_modules_first_file_saved_with_the_pack_on_gives_the_marked_arrows() {
    let repo = Repo::with_files(&[
        ("src/lib.rs", "use crate::web::Session;\n"),
        ("src/web.rs", "pub struct Session;\n"),
        ("src/web/handler.rs", "use crate::store::x;\n"),
        ("src/store/mod.rs", "use crate::web::Session;\n"),
    ]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 2);
}

// Test 9, its L2 half: a draft that leaves out aliased TypeScript.

#[test]
fn the_draft_with_aliased_typescript_saved_with_the_pack_on_gives_the_marked_arrows() {
    let repo = Repo::with_files(&[
        ("tsconfig.json", WITH_PATHS),
        ("src/web/a.ts", ""),
        ("src/web/handler.rs", "use crate::domain::order::Order;\n"),
        ("src/web/forms/tsconfig.app.json", WITH_PATHS),
        ("src/web/forms/f.tsx", ""),
        ("src/domain/order.rs", "use crate::web::handler;\n"),
        ("src/domain/b.mts", ""),
        ("src/index.ts", ""),
        ("src/lib.rs", "mod domain;\nuse crate::web::handler;\n"),
    ]);

    assert_eq!(assert_saved_draft_gives_the_marked_arrows(&repo), 2);
}

// Test 11: a hidden folder is never part of the draft.

/// What the draft of the visible files of the tests below must print: `app` imports `lib`.
const APP_AND_LIB_DRAFT: &str = r#"# proctor layers draft: 2 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.

[layers.app]
paths = ["app/**"]
may-import = [
  "lib",
]

[layers.lib]
paths = ["lib/**"]
may-import = []
"#;

/// The visible files of the tests below: `app` imports `lib`.
const APP_AND_LIB: [(&str, &str); 2] = [
    ("app/main.ts", "import \"../lib/util\";\n"),
    ("lib/util.ts", ""),
];

/// `files` saved as the map must pass `proctor check` with no finding, `proctor packs` must count
/// `counted` (its words after `found: `), and the draft must be `expected`. `files` holds the
/// hidden files too.
fn assert_draft_leaves_out_the_hidden_files(files: &[(&str, &str)], counted: &str, expected: &str) {
    let repo = Repo::with_files(files);
    let text = repo.draft_text();
    // `proctor packs` counts what the draft covers, and no hidden file.
    let packs = run_in(repo.path(), &["packs"]);
    assert_eq!(packs.status.code(), Some(0), "{}", stderr(&packs));
    assert!(
        stdout(&packs).contains(&format!("found: {counted}; a draft has ")),
        "{}",
        stdout(&packs)
    );

    save_draft_as_the_map(&repo);
    let output = repo.check();

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(text, expected);
}

#[test]
fn a_hidden_folder_at_the_top_makes_no_layer_and_a_hidden_java_file_makes_no_review_line() {
    let mut files = APP_AND_LIB.to_vec();
    files.push((".tools/a.ts", "import \"../lib/util\";\n"));
    files.push((".tools/Hidden.java", ""));
    files.push((".tools/c.rs", "pub struct C;\n"));

    assert_draft_leaves_out_the_hidden_files(
        &files,
        "2 Rust, TypeScript and Java files",
        APP_AND_LIB_DRAFT,
    );
}

#[test]
fn a_hidden_folder_under_a_drafted_folder_is_taken_out_of_the_layer_by_an_except_glob() {
    // `b.ts` imports a layer that `app` does not list. Left in `app`, the saved map gives an L1
    // finding for it. `.deep` is inside the hidden folder, so it gets no glob of its own.
    let mut files = APP_AND_LIB.to_vec();
    files.push(("store/s.ts", ""));
    files.push(("app/.cache/b.ts", "import \"../../store/s\";\n"));
    files.push(("app/.cache/.deep/d.ts", ""));
    let expected = r#"# proctor layers draft: 3 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.

[layers.app]
paths = ["app/**"]
except = ["app/.cache/**"]
may-import = [
  "lib",
]

[layers.lib]
paths = ["lib/**"]
may-import = []

[layers.store]
paths = ["store/**"]
may-import = []
"#;

    assert_draft_leaves_out_the_hidden_files(&files, "3 Rust, TypeScript and Java files", expected);
}

#[test]
fn a_hidden_folder_inside_a_nested_root_gets_no_glob_because_the_nested_root_takes_it_out() {
    // `packages/orders/src` is a nested root, and the `except` of `packages` already holds its
    // glob. A second glob for `.gen` would be a copy of a rule.
    let files = [
        ("packages/shared.ts", ""),
        (
            "packages/orders/src/domain/order.ts",
            "import \"../../../shared\";\n",
        ),
        ("packages/orders/src/.gen/g.ts", ""),
    ];
    let expected = r#"# proctor layers draft: 2 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.

[layers.domain]
paths = ["packages/orders/src/domain/**"]
may-import = [
  "packages",
]

[layers.packages]
paths = ["packages/**"]
except = ["packages/orders/src/**"]
may-import = []
"#;

    assert_draft_leaves_out_the_hidden_files(&files, "2 Rust, TypeScript and Java files", expected);
}

#[test]
fn a_hidden_folder_that_holds_only_ignored_files_gets_no_except_glob() {
    // An `except` that takes no file out is a configuration error, so the draft writes none.
    let mut files = APP_AND_LIB.to_vec();
    files.push((".gitignore", "lib/.tmp/\n"));
    files.push(("lib/.tmp/t.ts", "import \"../../app/main\";\n"));

    assert_draft_leaves_out_the_hidden_files(
        &files,
        "2 Rust, TypeScript and Java files",
        APP_AND_LIB_DRAFT,
    );
}

#[test]
fn a_src_folder_under_a_hidden_folder_is_no_root() {
    let mut files = APP_AND_LIB.to_vec();
    files.push((".design/src/c.ts", "import \"../../lib/util\";\n"));

    assert_draft_leaves_out_the_hidden_files(
        &files,
        "2 Rust, TypeScript and Java files",
        APP_AND_LIB_DRAFT,
    );
}
