//! Black-box tests of `proctor layers draft` on Java (docs/design/java-draft.md, "How we'll know
//! it works", tests 2 to 6). The draft cuts each Java project one level under its base package,
//! and each test root is one layer. The expected texts are written out by hand from the design:
//! none of them is made with the code that the command runs.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::path::Path;
use std::process::{Command as Process, Output};
use std::time::{Duration, Instant};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

/// The two fixed lines after the first line of every draft.
const FIXED_LINES: &str = "# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.\n# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.\n";

/// How long a run may take before the test fails.
const RUN_LIMIT: Duration = Duration::from_secs(10);

/// A throwaway git repository, and a state folder outside it.
struct Repo {
    dir: TempDir,
    state: TempDir,
}

impl Repo {
    /// A repository that holds each file of `files`, a path and its text. A file that git does
    /// not ignore is one that git would commit, with no `git add`.
    fn with_files(files: &[(&str, &str)]) -> Self {
        let dir = TempDir::new().unwrap();
        let output = Process::new("git")
            .args(["init", "--quiet"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git init failed: {output:?}");
        let repo = Self {
            dir,
            state: TempDir::new().unwrap(),
        };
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

    /// Run `proctor <args>` in the repository.
    fn run(&self, args: &[&str]) -> Output {
        let started = Instant::now();
        let output = Command::cargo_bin("proctor")
            .unwrap()
            .args(args)
            // A run takes milliseconds. A run that never ends fails the test, and does not hang
            // it.
            .timeout(RUN_LIMIT)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.path())
            .output()
            .unwrap();
        assert!(
            output.status.code().is_some() || started.elapsed() < RUN_LIMIT,
            "`proctor {}` passed the run limit of {RUN_LIMIT:?} and was killed",
            args.join(" ")
        );
        output
    }

    /// The text of a draft that exited 0 and wrote nothing on stderr.
    fn draft_text(&self) -> String {
        let output = self.run(&["layers", "draft"]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stderr(&output), "");
        stdout(&output)
    }

    /// The draft saved as the `[layers]` table, with the `layers` pack on at the edition
    /// `reviewed`, so that L1 and L2 run. Returns the draft.
    fn save_draft_with_the_pack_on(&self, reviewed: u32) -> String {
        let draft = self.draft_text();
        self.save_map(reviewed, &draft);
        draft
    }

    /// `layers` saved as the map, with the `layers` pack on at the edition `reviewed`. L3 is
    /// off: a draft has no `banned-packages` list, and L3 stops a check that would see nothing.
    fn save_map(&self, reviewed: u32, layers: &str) {
        self.write(
            ".proctor/config.toml",
            &format!(
                "[packs]\nlayers = {{ level = \"required\", reviewed = {reviewed} }}\n\n[rules]\nno-banned-package-import = \"off\"\n\n{layers}"
            ),
        );
    }

    /// `proctor check` in the concise format, with the findings that run report-only.
    fn check(&self) -> Output {
        self.run(&["check", "--format", "concise", "--include-report-only"])
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// A Java file of the package `package` that holds `body` after its `package` line.
fn java(package: &str, body: &str) -> String {
    format!("package {package};\n\n{body}")
}

/// The `may-import` list of `layer` in `text`, as the lines between its brackets.
fn list_of(text: &str, layer: &str) -> String {
    let header = format!("[layers.{layer}]\n");
    assert!(text.contains(&header), "no layer {layer} in {text}");
    let table = text.split(&header).nth(1).unwrap();
    let after = table.split("may-import = [\n").nth(1).unwrap_or("");
    after.split("]\n").next().unwrap_or("").to_owned()
}

/// The table of `layer` in `text`, from its header to the line before the next table.
fn table_of(text: &str, layer: &str) -> String {
    let header = format!("[layers.{layer}]\n");
    assert!(text.contains(&header), "no layer {layer} in {text}");
    let table = text.split(&header).nth(1).unwrap();
    format!("{header}{}", table.split("\n\n").next().unwrap())
}

/// The `# review:` lines of `text`, each one whole.
fn review_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("# review:"))
        .collect()
}

/// The names of the layers of `text`, in the order of the text.
fn layer_names(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.strip_prefix("[layers.")?.strip_suffix(']'))
        .collect()
}

// Test 2: the monorepo's shape.

/// One project with a main and a test root. Under the base package `com.acme.app` sit `domain`,
/// `infrastructure` and two features, and two files sit directly in the base. The imports are
/// of each kind that L1 follows: an import, a static import, a wildcard of a package, and a full
/// name in the code. `domain` and `infrastructure` import each other, and so do the features.
/// The test root has a fixture package wider than the base, which does not move the base.
const MONOREPO_SHAPED: &[(&str, &str)] = &[
    ("api/build.gradle", "plugins {}\n"),
    (
        "api/src/main/java/com/acme/app/Application.java",
        "package com.acme.app;\n\nimport com.acme.app.orders.OrderController;\n\npublic class Application {}\n",
    ),
    (
        "api/src/main/java/com/acme/app/AppConfig.java",
        "package com.acme.app;\n\npublic class AppConfig {\n    com.acme.app.domain.model.Order order;\n}\n",
    ),
    (
        "api/src/main/java/com/acme/app/domain/model/Order.java",
        "package com.acme.app.domain.model;\n\nimport com.acme.app.infrastructure.persistence.OrderStore;\n\npublic class Order {}\n",
    ),
    (
        "api/src/main/java/com/acme/app/domain/port/OrderPort.java",
        "package com.acme.app.domain.port;\n\nimport com.acme.app.domain.model.Order;\n\npublic interface OrderPort {}\n",
    ),
    (
        "api/src/main/java/com/acme/app/infrastructure/persistence/OrderStore.java",
        "package com.acme.app.infrastructure.persistence;\n\nimport com.acme.app.domain.port.OrderPort;\n\npublic class OrderStore implements OrderPort {}\n",
    ),
    (
        "api/src/main/java/com/acme/app/orders/OrderController.java",
        "package com.acme.app.orders;\n\nimport static com.acme.app.billing.Invoices.total;\nimport com.acme.app.domain.model.*;\n\npublic class OrderController {}\n",
    ),
    (
        "api/src/main/java/com/acme/app/billing/Invoices.java",
        "package com.acme.app.billing;\n\nimport com.acme.app.orders.OrderController;\n\npublic class Invoices {}\n",
    ),
    (
        "api/src/test/java/com/acme/app/domain/OrderTest.java",
        "package com.acme.app.domain;\n\nimport com.acme.app.domain.model.Order;\nimport com.acme.fixtures.Fixtures;\n\nclass OrderTest {}\n",
    ),
    (
        "api/src/test/java/com/acme/fixtures/Fixtures.java",
        "package com.acme.fixtures;\n\npublic class Fixtures {}\n",
    ),
];

/// What the draft of [`MONOREPO_SHAPED`] must print.
const MONOREPO_SHAPED_DRAFT: &str = r#"# proctor layers draft: 6 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.
# review: 2 files sit directly in api/src/main/java/com/acme/app/ and are one layer, root.
# review: api/src/main/java/ holds the base package com.acme.app; each package directly under it is a layer.

[layers.billing]
paths = ["api/src/main/java/com/acme/app/billing/**"]
may-import = [
  "orders",  # review: on a cycle: billing → orders → billing
]

[layers.domain]
paths = ["api/src/main/java/com/acme/app/domain/**"]
may-import = [
  "infrastructure",  # review: on a cycle: domain → infrastructure → domain; a layer named `domain` doesn't usually import one named `infrastructure`
]

[layers.infrastructure]
paths = ["api/src/main/java/com/acme/app/infrastructure/**"]
may-import = [
  "domain",  # review: on a cycle: infrastructure → domain → infrastructure
]

[layers.orders]
paths = ["api/src/main/java/com/acme/app/orders/**"]
may-import = [
  "billing",  # review: on a cycle: orders → billing → orders
  "domain",
]

[layers.root]
paths = ["api/src/main/java/com/acme/app/*"]
may-import = [
  "domain",
  "orders",
]

[layers.test]
paths = ["api/src/test/java/**"]
may-import = [
  "domain",
]
"#;

#[test]
fn a_tree_of_the_monorepos_shape_gives_a_layer_for_each_package_under_the_base_root_and_test() {
    let repo = Repo::with_files(MONOREPO_SHAPED);

    assert_eq!(repo.draft_text(), MONOREPO_SHAPED_DRAFT);
}

// Test 3: the draft saved as the map passes, at `reviewed = 3` and at `reviewed = 4`.

/// Each arrow that `draft` marks as on a cycle, as `(from, to, way)`, sorted.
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
    found.sort();
    found
}

/// Each L2 finding of `output`, at any level, as `(from, to, way)`, sorted.
fn l2_findings(output: &Output) -> Vec<(String, String, String)> {
    let mut found: Vec<(String, String, String)> = stdout(output)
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
        .collect();
    found.sort();
    found
}

/// Assert that the draft of `files`, saved as the map with the pack on at the edition
/// `reviewed`, gives no configuration error and no L1 finding at any level, and gives as L2
/// findings exactly the arrows that the draft marks. `blocking` says whether those findings
/// fail the check. Returns how many arrows the draft marks.
fn assert_saved_draft_gives_the_marked_arrows(
    files: &[(&str, &str)],
    reviewed: u32,
    blocking: bool,
) -> usize {
    let repo = Repo::with_files(files);
    let draft = repo.save_draft_with_the_pack_on(reviewed);
    let marked = marked_arrows(&draft);

    let output = repo.check();

    let text = stdout(&output);
    assert_eq!(l2_findings(&output), marked, "{text}");
    assert!(!text.contains("L1["), "{text}");
    let expected_exit = i32::from(blocking && !marked.is_empty());
    assert_eq!(
        output.status.code(),
        Some(expected_exit),
        "{}",
        stderr(&output)
    );
    marked.len()
}

#[test]
fn the_monorepo_draft_saved_at_reviewed_4_gives_the_marked_arrows_as_required_findings() {
    assert_eq!(
        assert_saved_draft_gives_the_marked_arrows(MONOREPO_SHAPED, 4, true),
        4
    );
}

#[test]
fn the_monorepo_draft_saved_at_reviewed_3_gives_the_marked_arrows_as_report_only_findings() {
    assert_eq!(
        assert_saved_draft_gives_the_marked_arrows(MONOREPO_SHAPED, 3, false),
        4
    );
}

#[test]
fn deleting_a_java_arrow_from_the_saved_draft_makes_its_import_an_l1_finding() {
    let repo = Repo::with_files(MONOREPO_SHAPED);
    let draft = repo.save_draft_with_the_pack_on(4);
    let without = draft.replacen(
        "[layers.test]\npaths = [\"api/src/test/java/**\"]\nmay-import = [\n  \"domain\",\n]\n",
        "[layers.test]\npaths = [\"api/src/test/java/**\"]\nmay-import = []\n",
        1,
    );
    assert_ne!(without, draft);
    repo.save_map(4, &without);

    let output = repo.check();

    let text = stdout(&output);
    let l1: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("L1["))
        .map(|line| line.split_once(": ").unwrap().0)
        .collect();
    assert_eq!(
        l1,
        ["api/src/test/java/com/acme/app/domain/OrderTest.java:3:8"],
        "{text}"
    );
}

// Test 4: the naming mark, and a cycle between two features.

#[test]
fn domain_importing_infrastructure_gets_the_naming_mark_and_the_other_way_does_not() {
    let repo = Repo::with_files(&[
        (
            "src/main/java/org/shop/domain/Order.java",
            &java(
                "org.shop.domain",
                "import org.shop.infrastructure.Store;\n\nclass Order {}\n",
            ),
        ),
        (
            "src/main/java/org/shop/infrastructure/Store.java",
            &java("org.shop.infrastructure", "class Store {}\n"),
        ),
        (
            "src/main/java/org/shop/web/Page.java",
            &java(
                "org.shop.web",
                "import org.shop.infrastructure.Store;\n\nclass Page {}\n",
            ),
        ),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        list_of(&text, "domain"),
        "  \"infrastructure\",  # review: a layer named `domain` doesn't usually import one named `infrastructure`\n"
    );
    assert_eq!(list_of(&text, "web"), "  \"infrastructure\",\n");
}

#[test]
fn a_cycle_between_two_features_is_marked_on_both_arrows() {
    let repo = Repo::with_files(&[
        (
            "src/main/java/org/shop/orders/Order.java",
            &java(
                "org.shop.orders",
                "import org.shop.billing.Invoice;\n\nclass Order {}\n",
            ),
        ),
        (
            "src/main/java/org/shop/billing/Invoice.java",
            &java(
                "org.shop.billing",
                "import org.shop.orders.Order;\n\nclass Invoice {}\n",
            ),
        ),
        (
            "src/main/java/org/shop/catalog/Item.java",
            &java(
                "org.shop.catalog",
                "import org.shop.orders.Order;\n\nclass Item {}\n",
            ),
        ),
    ]);

    let text = repo.draft_text();

    assert_eq!(
        list_of(&text, "orders"),
        "  \"billing\",  # review: on a cycle: orders → billing → orders\n"
    );
    assert_eq!(
        list_of(&text, "billing"),
        "  \"orders\",  # review: on a cycle: billing → orders → billing\n"
    );
    assert_eq!(list_of(&text, "catalog"), "  \"orders\",\n");
}
