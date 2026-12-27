//! Black-box tests of D2 `no-sql-string-concatenation` through `proctor check` and `proctor
//! explain` (docs/design/data-access.md, "D2 `no-sql-string-concatenation`", and "How we'll know it
//! works", tests 3, 5, 7 and 9). Each test makes a throwaway git repository, runs the built binary
//! in it, and reads stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 3), and `tests/rule_speed.rs` holds the speed guard. These tests check what a user sees:
//! the place of each finding, the level of the pack and its trial, the words, the fingerprint and
//! the explanation.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const D2_REQUIRED: &str = "no-sql-string-concatenation = \"required\"";

const MESSAGE: &str = "this query text is built from a value, not given the value as a parameter";
const FIX: &str = "keep the query text constant, and pass each value as a parameter";

const BAD_JAVA: &str = "src/rules/no_sql_string_concatenation/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_sql_string_concatenation/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_sql_string_concatenation/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_sql_string_concatenation/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_sql_string_concatenation/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_sql_string_concatenation/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_sql_string_concatenation/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_sql_string_concatenation/examples/tsx/good.tsx";
const BAD_RS: &str = "src/rules/no_sql_string_concatenation/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_sql_string_concatenation/examples/rust/good.rs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, not from the rule: the line of the marker, and the
// column where the built text starts, which is the opening quote of the text, its `$` or `@`, the
// backtick, the name of a format call, or `format` in Rust. A line with a text call that holds two
// texts, the first argument and a later one, has one pair for the first argument.
const BAD_JAVA_PLACES: [(usize, usize); 46] = [
    (23, 27),
    (24, 28),
    (25, 33),
    (26, 22),
    (27, 23),
    (28, 31),
    (29, 26),
    (34, 20),
    (35, 29),
    (36, 27),
    (37, 26),
    (38, 29),
    (39, 29),
    (40, 21),
    (41, 26),
    (42, 22),
    (43, 20),
    (48, 24),
    (49, 30),
    (54, 21),
    (55, 33),
    (56, 21),
    (57, 21),
    (58, 21),
    (64, 27),
    (65, 22),
    (66, 22),
    (67, 22),
    (68, 27),
    (69, 27),
    (70, 27),
    (71, 27),
    (78, 27),
    (79, 27),
    (80, 27),
    (81, 27),
    (82, 27),
    (87, 27),
    (88, 27),
    (89, 27),
    (90, 27),
    (91, 27),
    (92, 27),
    (98, 27),
    (99, 27),
    (100, 27),
];

const BAD_CS_PLACES: [(usize, usize); 59] = [
    (20, 37),
    (21, 37),
    (22, 40),
    (23, 55),
    (24, 30),
    (25, 30),
    (31, 20),
    (32, 27),
    (33, 38),
    (34, 32),
    (35, 41),
    (36, 33),
    (37, 42),
    (38, 28),
    (39, 22),
    (40, 33),
    (41, 33),
    (42, 28),
    (48, 30),
    (49, 35),
    (50, 46),
    (51, 38),
    (57, 32),
    (58, 21),
    (59, 32),
    (60, 32),
    (61, 32),
    (68, 20),
    (69, 22),
    (70, 22),
    (71, 22),
    (72, 20),
    (73, 20),
    (74, 20),
    (75, 22),
    (82, 20),
    (83, 20),
    (84, 20),
    (85, 20),
    (86, 20),
    (87, 20),
    (88, 20),
    (89, 20),
    (90, 20),
    (91, 20),
    (92, 20),
    (93, 20),
    (94, 20),
    (100, 20),
    (101, 20),
    (102, 20),
    (103, 20),
    (104, 20),
    (105, 20),
    (106, 20),
    (113, 20),
    (114, 20),
    (115, 20),
    (116, 20),
];

const BAD_TS_PLACES: [(usize, usize); 43] = [
    (17, 22),
    (18, 22),
    (23, 22),
    (24, 24),
    (29, 16),
    (30, 13),
    (35, 18),
    (40, 34),
    (41, 36),
    (46, 24),
    (47, 27),
    (52, 23),
    (53, 31),
    (54, 23),
    (55, 23),
    (56, 23),
    (62, 22),
    (63, 22),
    (64, 22),
    (65, 22),
    (66, 22),
    (67, 22),
    (68, 22),
    (69, 22),
    (75, 22),
    (76, 22),
    (77, 22),
    (78, 22),
    (79, 22),
    (80, 22),
    (81, 22),
    (86, 22),
    (87, 22),
    (88, 22),
    (89, 22),
    (90, 22),
    (91, 22),
    (92, 22),
    (93, 22),
    (99, 22),
    (100, 22),
    (101, 22),
    (106, 39),
];

const BAD_TSX_PLACES: [(usize, usize); 3] = [(10, 28), (14, 62), (18, 34)];

const BAD_RS_PLACES: [(usize, usize); 47] = [
    (13, 18),
    (14, 33),
    (15, 25),
    (16, 20),
    (21, 19),
    (22, 23),
    (23, 23),
    (24, 23),
    (25, 21),
    (26, 21),
    (27, 27),
    (28, 26),
    (33, 19),
    (34, 25),
    (35, 19),
    (36, 26),
    (37, 21),
    (42, 24),
    (43, 16),
    (44, 12),
    (45, 20),
    (51, 18),
    (52, 18),
    (53, 18),
    (54, 18),
    (55, 18),
    (56, 18),
    (57, 18),
    (58, 18),
    (59, 18),
    (65, 18),
    (66, 17),
    (67, 17),
    (68, 18),
    (69, 18),
    (70, 18),
    (71, 18),
    (72, 18),
    (73, 18),
    (74, 18),
    (79, 18),
    (80, 18),
    (81, 18),
    (82, 18),
    (83, 18),
    (89, 18),
    (90, 18),
];

struct Repo {
    dir: TempDir,
    /// The state folder that each `check` run gets, so no test writes to the real one.
    state: TempDir,
}

impl Repo {
    /// A repository whose `.proctor/config.toml` holds `config`.
    fn with_config(config: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        repo.dir
            .child(".proctor/config.toml")
            .write_str(config)
            .unwrap();
        repo
    }

    /// A repository whose `[rules]` table is `rules`.
    fn with_rules(rules: &str) -> Self {
        Self::with_config(&format!("[rules]\n{rules}\n"))
    }

    fn git(&self, args: &[&str]) {
        let output = Process::new("git")
            .args(args)
            .current_dir(self.dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} failed: {output:?}");
    }

    /// Write a file and stage it, so git tracks it.
    fn track(&self, file: &str, text: &str) {
        self.dir.child(file).write_str(text).unwrap();
        self.git(&["add", file]);
    }

    fn run(&self, command: &str, args: &[&str]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg(command)
            .args(args)
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .output()
            .unwrap()
    }

    fn check(&self, args: &[&str]) -> Output {
        self.run("check", args)
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).unwrap()
}

/// What `proctor check` printed on stderr before its summary line: the notes. The summary holds
/// the time of the run, so a test does not compare it.
fn notes(output: &Output) -> String {
    let text = stderr(output);
    let mut lines: Vec<&str> = text.lines().collect();
    let summary = lines.pop().unwrap_or_default();
    assert!(
        summary.contains(" in ") && summary.contains("allowed"),
        "{text}"
    );
    lines.iter().flat_map(|line| [*line, "\n"]).collect()
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

fn d2_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} D2[no-sql-string-concatenation] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of D2 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| d2_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

/// The `(line, column)` of each finding of D2 in a `check` of `source` at `path`.
fn places_of(path: &str, source: &str) -> Vec<(usize, usize)> {
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(path, source);

    let output = repo.check(&[]);

    stdout(&output)
        .lines()
        .map(|line| {
            let mut parts = line.splitn(4, ':');
            let _path = parts.next().unwrap();
            let line_number = parts.next().unwrap().parse().unwrap();
            let column = parts.next().unwrap().parse().unwrap();
            (line_number, column)
        })
        .collect()
}

/// The fingerprint of each finding of a `jsonl` run of `proctor check` on `source` at `path`.
fn fingerprints(path: &str, source: &str) -> Vec<String> {
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(path, source);

    let output = repo.check(&["--format", "jsonl"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            finding["fingerprint"].as_str().unwrap().to_owned()
        })
        .collect()
}

/// A Java service with a text call that has one value in its text, at line 4, column 27.
const ONE_TEXT: &str = "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String id) throws Exception {\n        stmt.executeQuery(\"SELECT * FROM orders WHERE id = \" + id);\n    }\n}\n";

/// The path of [`ONE_TEXT`].
const ONE_TEXT_PATH: &str = "src/main/java/com/example/OrderReport.java";

// The examples, through the binary (test 5).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_text_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/orders/OrderReport.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_text_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/OrderReport.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_text_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/orders/order.report.ts", &BAD_TS_PLACES);
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_text_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/orders/OrderList.tsx", &BAD_TSX_PLACES);
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_text_and_exits_1() {
    assert_bad_copy(BAD_RS, "src/orders.rs", &BAD_RS_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    for (example_file, path) in [
        (
            GOOD_JAVA,
            "src/main/java/com/example/orders/OrderReport.java",
        ),
        (GOOD_CS, "src/Orders/OrderReport.cs"),
        (GOOD_TS, "src/orders/order.report.ts"),
        (GOOD_TSX, "src/orders/OrderList.tsx"),
        (GOOD_RS, "src/orders.rs"),
    ] {
        let repo = Repo::with_rules(D2_REQUIRED);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
        assert_eq!(notes(&output), "", "{path}");
    }
}

// The forms that a marker cannot follow, and the import gates (tests 3 and 5).

#[test]
fn a_java_text_block_with_formatted_or_a_plus_is_a_finding_at_the_line_where_the_block_opens() {
    // The opening line of a text block ends with `"""`, so no marker of the examples can follow it.
    let source = "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String id) throws Exception {\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM orders\n            WHERE id = %s\n            \"\"\".formatted(id));\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM orders\n            WHERE id = \"\"\" + id);\n    }\n}\n";

    assert_eq!(
        places_of("src/main/java/com/example/OrderReport.java", source),
        [(4, 27), (8, 27)]
    );
}

#[test]
fn a_java_text_block_with_no_value_or_a_name_after_from_is_not_a_finding() {
    let source = "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String table) throws Exception {\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM orders\n            \"\"\");\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM %s\n            \"\"\".formatted(table));\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM \"\"\" + table);\n    }\n}\n";

    assert_eq!(
        places_of("src/main/java/com/example/OrderReport.java", source),
        []
    );
}

#[test]
fn a_text_call_counts_only_in_a_file_that_imports_its_library() {
    // The same call twice: with the import it is a finding at the given place, and with no import
    // it is not (docs/design/data-access.md, "The import gate").
    for (path, imports, call, place) in [
        (
            "src/main/java/com/example/OrderReport.java",
            "import java.sql.Statement;\n",
            "class OrderReport {\n    void load(Statement stmt, String id) throws Exception {\n        stmt.executeQuery(\"SELECT * FROM orders WHERE id = \" + id);\n    }\n}\n",
            (3, 27),
        ),
        (
            "src/main/java/com/example/Graph.java",
            "import org.neo4j.driver.Session;\n",
            "class Graph {\n    void load(Session session, String name) {\n        session.run(\"MATCH (p:Person {name: '\" + name + \"'}) RETURN p\");\n    }\n}\n",
            (3, 21),
        ),
        (
            "src/Orders/OrderReport.cs",
            "using Dapper;\n",
            "class OrderReport {\n    void Load(IDbConnection conn, string id) {\n        conn.Query(\"SELECT * FROM orders WHERE id = \" + id);\n    }\n}\n",
            (3, 20),
        ),
        (
            "src/Orders/Command.cs",
            "using Microsoft.Data.SqlClient;\n",
            "class Command {\n    void Load(SqlConnection conn, string id) {\n        var cmd = new SqlCommand($\"SELECT * FROM orders WHERE id = {id}\", conn);\n    }\n}\n",
            (3, 34),
        ),
        (
            "src/orders/order.report.ts",
            "import { Pool } from \"pg\";\n",
            "export async function load(pool: Pool, id: string) {\n  await pool.query(`SELECT * FROM orders WHERE id = ${id}`);\n}\n",
            (2, 20),
        ),
        (
            "src/graph.ts",
            "import neo4j from \"neo4j-driver\";\n",
            "export async function load(session: neo4j.Session, name: string) {\n  await session.run(\"MATCH (p:Person {name: '\" + name + \"'}) RETURN p\");\n}\n",
            (2, 21),
        ),
        (
            "src/orders.rs",
            "use postgres::Client;\n",
            "async fn load(client: &mut Client, id: i64) {\n    client.query(&format!(\"SELECT * FROM orders WHERE id = {}\", id), &[]);\n}\n",
            (2, 19),
        ),
        (
            "src/graph.rs",
            "use neo4rs::query;\n",
            "async fn load(name: &str) {\n    query(&format!(\"MATCH (p:Person {{name: '{}'}}) RETURN p\", name));\n}\n",
            (2, 12),
        ),
    ] {
        let with_import = places_of(path, &format!("{imports}{call}"));
        let without_import = places_of(path, call);

        // The import is one line, so each place moves down by one line with it.
        assert_eq!(with_import, [(place.0 + 1, place.1)], "{path}");
        assert_eq!(without_import, [], "{path}: no import");
    }
}

#[test]
fn a_call_with_a_name_on_the_list_is_not_a_text_call_in_a_file_of_another_library() {
    // `execute` is a text call of JDBC, Spring JDBC and `mysql2`: a file that imports only an
    // unrelated library, or the library of another language's name, has none of them.
    let source = "import java.util.concurrent.Executor;\nclass Jobs {\n    void run(Executor executor, String name) {\n        executor.execute(\"SELECT \" + name);\n    }\n}\n";

    assert_eq!(places_of("src/main/java/com/example/Jobs.java", source), []);
}

#[test]
fn prisma_counts_on_a_chain_that_starts_at_a_client_named_prisma_with_no_import() {
    // The one qualifier instead of an import (docs/design/data-access.md, "The import gate").
    let path = "src/orders.service.ts";
    let named_prisma = "export class Orders {\n  async load(id: string) {\n    await this.prisma.$queryRawUnsafe(\"SELECT * FROM orders WHERE id = \" + id);\n    await prisma.$executeRawUnsafe(`DELETE FROM orders WHERE id = ${id}`);\n  }\n}\n";
    let named_other = "export class Orders {\n  async load(id: string) {\n    await this.client.$queryRawUnsafe(\"SELECT * FROM orders WHERE id = \" + id);\n  }\n}\n";

    assert_eq!(places_of(path, named_prisma), [(3, 39), (4, 36)]);
    assert_eq!(places_of(path, named_other), []);
}

// The levels, the trial and the pack (test 7).

/// The note when `database` is reviewed at edition 1 and a file in a language of the rules is
/// checked: D2 joined the pack at edition 2 and D3 at edition 3, so both are on trial.
const TRIAL_NOTE: &str = "proctor: database is at edition 3 and you reviewed edition 1. On trial, running report-only: no-sql-string-concatenation, no-unbounded-variable-length-path. See its findings with `proctor check --include-report-only`, then set packs.database.reviewed = 3\n";

/// The note when `database` is reviewed at edition 2: D2 is reviewed, and only D3 is on trial.
const D3_TRIAL_NOTE: &str = "proctor: database is at edition 3 and you reviewed edition 2. On trial, running report-only: no-unbounded-variable-length-path. See its findings with `proctor check --include-report-only`, then set packs.database.reviewed = 3\n";

#[test]
fn the_rule_is_off_until_the_repository_switches_the_database_pack_on() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 19 }\n");
    repo.track(ONE_TEXT_PATH, ONE_TEXT);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn with_the_database_pack_reviewed_at_1_the_rule_is_on_trial_so_the_finding_is_not_printed_and_the_note_names_it()
 {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"required\", reviewed = 1 }\n");
    repo.track(ONE_TEXT_PATH, ONE_TEXT);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0), "{}", stderr(&loud));
    assert_eq!(stdout(&loud), d2_line("report-only", ONE_TEXT_PATH, 4, 27));
}

#[test]
fn with_the_database_pack_reviewed_at_2_the_finding_is_flagged_so_it_is_printed_and_only_strict_exits_1()
 {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"required\", reviewed = 2 }\n");
    repo.track(ONE_TEXT_PATH, ONE_TEXT);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), d2_line("flagged", ONE_TEXT_PATH, 4, 27));
    assert_eq!(notes(&plain), D3_TRIAL_NOTE);
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    assert_eq!(stdout(&strict), d2_line("flagged", ONE_TEXT_PATH, 4, 27));
}

#[test]
fn proctor_packs_shows_the_database_pack_on_trial_for_this_rule_when_a_java_file_is_there() {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"flagged\", reviewed = 1 }\n");
    repo.track(ONE_TEXT_PATH, ONE_TEXT);

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(
            "database (edition 3): code that reads or writes a SQL or graph database\n  needs: nothing\n  here: on, level flagged, reviewed 1; on trial: no-sql-string-concatenation, no-unbounded-variable-length-path\n  found: nothing to set up\n"
        ),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_finding_in_test_code_is_still_a_finding_because_the_rule_does_not_skip_test_paths() {
    let path = "src/test/java/com/example/OrderReportTest.java";
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(path, ONE_TEXT);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), d2_line("required", path, 4, 27));
}

// The words, the allow comment and the fingerprint.

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(ONE_TEXT_PATH, ONE_TEXT);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this query text has a value written into it, so the value can change the query and the database can't reuse it"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "write a placeholder in the text and pass the value as a parameter; if the part is a table or column name from a fixed set, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains(&format!("{ONE_TEXT_PATH}:4")), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_text_covers_the_finding() {
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(
        ONE_TEXT_PATH,
        "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String id) throws Exception {\n        // proctor: allow no-sql-string-concatenation: the id is a whole number\n        stmt.executeQuery(\"SELECT * FROM orders WHERE id = \" + id);\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_above_a_text_block_covers_the_finding_at_the_line_where_the_block_opens() {
    // The finding of a text block is at the line where the block opens, so the `allow` goes on
    // the line above that line, not above the line of the value.
    let repo = Repo::with_rules(D2_REQUIRED);
    repo.track(
        ONE_TEXT_PATH,
        "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String id) throws Exception {\n        // proctor: allow no-sql-string-concatenation: the id is a whole number\n        stmt.executeQuery(\"\"\"\n            SELECT * FROM orders\n            WHERE id = %s\n            \"\"\".formatted(id));\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn two_texts_of_one_function_have_two_fingerprints_and_a_text_keeps_its_fingerprint_when_it_moves()
{
    // The fingerprint holds the built text, so two texts that differ in one value differ, and the
    // same text on another line is the same finding for the ratchet.
    for (path, one, two, imports) in [
        (
            "src/main/java/com/example/OrderReport.java",
            "stmt.executeQuery(\"SELECT * FROM orders WHERE id = \" + id);",
            "stmt.executeQuery(\"SELECT * FROM orders WHERE id = \" + other);",
            "import java.sql.Statement;\nclass OrderReport {\n    void load(Statement stmt, String id, String other) throws Exception {\n",
        ),
        (
            "src/orders/order.report.ts",
            "await pool.query(`SELECT * FROM orders WHERE id = ${id}`);",
            "await pool.query(`SELECT * FROM orders WHERE id = ${other}`);",
            "import { Pool } from \"pg\";\nexport async function load(pool: Pool, id: string, other: string) {\n",
        ),
        (
            "src/Orders/OrderReport.cs",
            "conn.Query($\"SELECT * FROM orders WHERE id = {id}\");",
            "conn.Query($\"SELECT * FROM orders WHERE id = {other}\");",
            "using Dapper;\nclass OrderReport {\n    void Load(IDbConnection conn, string id, string other) {\n",
        ),
        (
            "src/orders.rs",
            "sqlx::query(&format!(\"SELECT * FROM orders WHERE id = {}\", id));",
            "sqlx::query(&format!(\"SELECT * FROM orders WHERE id = {}\", other));",
            "use sqlx::PgPool;\nasync fn load(pool: &PgPool, id: i64, other: i64) {\n",
        ),
    ] {
        let both = format!("{imports}        {one}\n        {two}\n    }}\n}}\n");
        let moved = format!("{imports}\n\n        {one}\n    }}\n}}\n");
        let first_only = format!("{imports}        {one}\n    }}\n}}\n");

        let prints = fingerprints(path, &both);

        assert_eq!(prints.len(), 2, "{path}: {prints:?}");
        assert_ne!(prints[0], prints[1], "{path}");
        // The text moved two lines down, and the other text left: the first text is the same one.
        assert_eq!(
            fingerprints(path, &moved),
            fingerprints(path, &first_only),
            "{path}"
        );
        assert_eq!(fingerprints(path, &first_only)[0], prints[0], "{path}");
    }
}

// The explanation (test 7).

fn explain(name: &str) -> String {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    stdout(&output)
}

#[test]
fn explain_prints_the_pack_edition_level_and_languages_of_the_rule() {
    let text = explain("no-sql-string-concatenation");

    assert!(
        text.starts_with(
            "pack: database (edition 2); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\n\n# no-sql-string-concatenation (D2)\n"
        ),
        "{text}"
    );
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_ends_with_the_shared_section_on_the_import_gates_that_d1_prints() {
    let text = explain("no-sql-string-concatenation");
    let d1 = explain("no-query-in-loop");
    let heading = "## Which files a database library counts in\n";

    let (own, shared) = text
        .split_once(heading)
        .unwrap_or_else(|| panic!("no section on the import gates: {text}"));
    let (_, d1_shared) = d1.split_once(heading).unwrap();
    assert!(own.contains("# no-sql-string-concatenation (D2)"), "{own}");
    assert_eq!(shared, d1_shared, "one section, in two explanations");
    assert!(
        shared
            .trim_end()
            .ends_with("a library's calls are missed in the other files."),
        "{shared}"
    );
}
