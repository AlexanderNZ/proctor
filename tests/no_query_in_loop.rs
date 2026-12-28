//! Black-box tests of D1 `no-query-in-loop` through `proctor check`, `proctor packs` and `proctor
//! explain` (docs/design/data-access.md, "D1 `no-query-in-loop`", "The `database` pack", and "How
//! we'll know it works", tests 1, 2, 5 and 7). Each test makes a throwaway git repository, runs
//! the built binary in it, and reads stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (tests 1 and 2), and `tests/rule_speed.rs` holds the speed guard. These tests check what a
//! user sees: the place of each finding, the level of the pack, the words, the fingerprint and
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

const D1_REQUIRED: &str = "no-query-in-loop = \"required\"";

const MESSAGE: &str = "this database read runs once for each pass of the loop";
const FIX: &str = "load the rows for every pass with one query before the loop";

const BAD_JAVA: &str = "src/rules/no_query_in_loop/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_query_in_loop/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_query_in_loop/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_query_in_loop/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_query_in_loop/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_query_in_loop/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_query_in_loop/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_query_in_loop/examples/tsx/good.tsx";
const BAD_RS: &str = "src/rules/no_query_in_loop/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_query_in_loop/examples/rust/good.rs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example and the list of its repository fields, not from the
// rule: the line of the marker, and the column where the name of the read method starts. A method
// reference or a method group has no call, so its finding starts where the reference starts. A
// line with two reads has two pairs, and a chain over many lines gives the line of its read.
const BAD_JAVA_PLACES: [(usize, usize); 70] = [
    (31, 20),
    (37, 25),
    (43, 23),
    (49, 19),
    (54, 38),
    (59, 20),
    (60, 20),
    (61, 20),
    (62, 20),
    (63, 20),
    (64, 20),
    (65, 20),
    (66, 20),
    (67, 20),
    (68, 20),
    (69, 20),
    (70, 20),
    (71, 20),
    (72, 20),
    (78, 18),
    (79, 23),
    (84, 34),
    (89, 20),
    (94, 39),
    (98, 51),
    (102, 42),
    (106, 44),
    (107, 44),
    (108, 45),
    (112, 41),
    (113, 45),
    (114, 65),
    (118, 59),
    (122, 26),
    (126, 21),
    (131, 20),
    (131, 58),
    (137, 30),
    (144, 18),
    (152, 24),
    (159, 39),
    (167, 20),
    (181, 18),
    (182, 18),
    (183, 18),
    (189, 18),
    (190, 18),
    (191, 18),
    (192, 18),
    (193, 18),
    (194, 18),
    (200, 53),
    (201, 53),
    (202, 53),
    (203, 58),
    (204, 16),
    (210, 21),
    (211, 64),
    (220, 40),
    (230, 79),
    (238, 18),
    (245, 18),
    (246, 18),
    (253, 21),
    (254, 21),
    (255, 18),
    (256, 18),
    (262, 28),
    (267, 37),
    (272, 18),
];

const BAD_TS_PLACES: [(usize, usize); 78] = [
    (32, 25),
    (38, 28),
    (44, 24),
    (50, 28),
    (56, 28),
    (61, 46),
    (66, 24),
    (67, 23),
    (68, 28),
    (74, 25),
    (75, 25),
    (76, 25),
    (77, 25),
    (78, 25),
    (79, 25),
    (80, 25),
    (81, 25),
    (82, 25),
    (83, 25),
    (84, 25),
    (85, 25),
    (86, 25),
    (91, 37),
    (96, 19),
    (101, 58),
    (106, 26),
    (112, 25),
    (112, 64),
    (119, 10),
    (127, 27),
    (134, 45),
    (142, 20),
    (152, 18),
    (158, 18),
    (159, 18),
    (165, 55),
    (166, 55),
    (167, 55),
    (173, 16),
    (179, 26),
    (180, 26),
    (181, 26),
    (182, 26),
    (183, 26),
    (184, 26),
    (185, 26),
    (186, 26),
    (187, 20),
    (193, 21),
    (194, 21),
    (195, 21),
    (196, 21),
    (197, 21),
    (198, 21),
    (199, 21),
    (200, 21),
    (201, 42),
    (202, 42),
    (203, 42),
    (204, 42),
    (205, 42),
    (206, 21),
    (212, 19),
    (213, 19),
    (214, 19),
    (215, 19),
    (216, 23),
    (222, 21),
    (223, 20),
    (230, 18),
    (231, 18),
    (232, 18),
    (233, 18),
    (234, 21),
    (235, 21),
    (244, 10),
    (249, 51),
    (254, 18),
];

const BAD_RUST_PLACES: [(usize, usize); 39] = [
    (13, 45),
    (14, 45),
    (15, 45),
    (16, 60),
    (17, 36),
    (23, 16),
    (24, 16),
    (25, 16),
    (26, 16),
    (32, 14),
    (33, 14),
    (34, 14),
    (40, 23),
    (41, 49),
    (42, 49),
    (43, 49),
    (49, 15),
    (50, 15),
    (51, 15),
    (58, 45),
    (62, 45),
    (66, 45),
    (69, 45),
    (75, 53),
    (84, 61),
    (85, 81),
    (86, 73),
    (87, 82),
    (88, 83),
    (95, 14),
    (104, 14),
    (111, 16),
    (112, 16),
    (113, 16),
    (114, 16),
    (115, 16),
    (116, 15),
    (117, 15),
    (124, 53),
];

const BAD_TSX_PLACES: [(usize, usize); 3] = [(13, 25), (18, 57), (22, 61)];

const BAD_CS_PLACES: [(usize, usize); 88] = [
    (30, 27),
    (38, 32),
    (46, 29),
    (54, 25),
    (60, 42),
    (67, 29),
    (68, 27),
    (69, 32),
    (70, 25),
    (78, 27),
    (79, 27),
    (80, 27),
    (81, 27),
    (82, 27),
    (83, 27),
    (84, 27),
    (85, 27),
    (86, 27),
    (87, 27),
    (88, 27),
    (89, 27),
    (90, 27),
    (96, 35),
    (103, 21),
    (109, 54),
    (114, 43),
    (119, 27),
    (124, 21),
    (131, 39),
    (140, 18),
    (151, 31),
    (160, 49),
    (174, 27),
    (187, 17),
    (188, 17),
    (196, 23),
    (197, 23),
    (205, 18),
    (206, 18),
    (207, 18),
    (208, 18),
    (209, 18),
    (210, 18),
    (211, 18),
    (212, 18),
    (213, 24),
    (214, 24),
    (215, 24),
    (216, 24),
    (217, 24),
    (218, 24),
    (219, 24),
    (220, 24),
    (221, 18),
    (222, 24),
    (230, 29),
    (231, 29),
    (232, 29),
    (233, 29),
    (234, 29),
    (235, 29),
    (236, 29),
    (237, 29),
    (238, 29),
    (239, 29),
    (240, 29),
    (241, 29),
    (242, 29),
    (243, 29),
    (244, 29),
    (245, 29),
    (246, 29),
    (247, 29),
    (248, 52),
    (256, 27),
    (257, 21),
    (258, 70),
    (268, 36),
    (280, 18),
    (289, 18),
    (290, 18),
    (291, 27),
    (292, 27),
    (293, 18),
    (294, 18),
    (295, 18),
    (301, 31),
    (308, 18),
];

/// A throwaway git repository.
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

fn d1_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} D1[no-query-in-loop] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of D1 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| d1_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

/// A Java service with a repository field and one read of it inside a loop, at line 5, column
/// 20.
const ONE_READ: &str = "class OrderService {\n    private final OrderRepository orders;\n    void load(List<Long> ids) {\n        for (Long id : ids) {\n            orders.findById(id);\n        }\n    }\n}\n";

/// The path of [`ONE_READ`].
const ONE_READ_PATH: &str = "src/main/java/com/example/OrderService.java";

// The examples, through the binary (test 5).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_read_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/orders/OrderService.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_read_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/OrderService.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_read_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/orders/order.service.ts", &BAD_TS_PLACES);
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_read_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/orders/OrderList.tsx", &BAD_TSX_PLACES);
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_read_and_exits_1() {
    assert_bad_copy(BAD_RS, "src/orders.rs", &BAD_RUST_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track("src/main/java/com/example/Good.java", &example(GOOD_JAVA));
    repo.track("src/Orders/Good.cs", &example(GOOD_CS));
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));
    repo.track("src/good.rs", &example(GOOD_RS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_rust_git_repository_read_in_a_loop_is_not_a_finding_because_rust_has_no_repository_read() {
    // A git repository read in a walk of history: the strongest Rust use of the word, and not a
    // database (docs/design/data-access.md, "No mark 3 in Rust").
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track(
        "src/history.rs",
        "struct Walk {\n    repo: OrderRepository,\n}\n\nimpl Walk {\n    fn run(&self, ids: &[Oid]) {\n        for id in ids {\n            self.repo.find_commit(*id);\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The calls of the database libraries (mark 2), through the binary (tests 5 and 6).

/// The `(line, column)` of each finding of D1 in a `check` of `source` at `path`.
fn places_of(path: &str, source: &str) -> Vec<(usize, usize)> {
    let repo = Repo::with_rules(D1_REQUIRED);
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

#[test]
fn a_chain_of_a_library_read_gives_one_finding_at_the_read_and_not_at_the_text_call() {
    // One finding for one read: the finding is at the call that runs the statement. The calls
    // that give the text, `createQuery`, `sql` and `sqlx::query`, are not reads.
    for (path, source, place) in [
        (
            "src/main/java/com/example/Orders.java",
            "import jakarta.persistence.EntityManager;\nclass Orders {\n    void load(java.util.List<Long> ids) {\n        for (Long id : ids) {\n            em.createQuery(\"SELECT o FROM Order o\").getResultList();\n        }\n    }\n}\n",
            (5, 53),
        ),
        (
            "src/main/java/com/example/Rows.java",
            "import org.springframework.jdbc.core.simple.JdbcClient;\nclass Rows {\n    void load(java.util.List<Long> ids) {\n        for (Long id : ids) {\n            client.sql(\"SELECT * FROM orders\").param(\"id\", id).query(Order.class).list();\n        }\n    }\n}\n",
            (5, 64),
        ),
        (
            "src/main/java/com/example/Statements.java",
            "import java.sql.PreparedStatement;\nclass Statements {\n    void load(java.util.List<Long> ids, Connection conn) {\n        for (long id : ids) {\n            PreparedStatement ps = conn.prepareStatement(\"SELECT * FROM orders WHERE id = ?\");\n            ps.setLong(1, id);\n            ps.executeQuery();\n        }\n    }\n}\n",
            (7, 16),
        ),
        (
            "src/orders.rs",
            "use sqlx::PgPool;\nasync fn load(ids: &[i64], pool: &PgPool) {\n    for id in ids {\n        sqlx::query(\"SELECT * FROM orders\").fetch_one(pool).await;\n    }\n}\n",
            (4, 45),
        ),
        (
            "src/Orders.cs",
            "using Dapper;\nclass Orders {\n    void Load(List<int> ids) {\n        foreach (var id in ids) {\n            conn.Query<Order>(\"SELECT * FROM orders\");\n        }\n    }\n}\n",
            (5, 18),
        ),
        (
            "src/orders.ts",
            "import { Pool } from \"pg\";\nasync function load(ids: number[], pool: Pool) {\n  for (const id of ids) {\n    await pool.query(\"SELECT * FROM orders\");\n  }\n}\n",
            (4, 16),
        ),
    ] {
        assert_eq!(places_of(path, source), [place], "{path}");
    }
}

#[test]
fn a_chain_of_a_repository_read_and_a_library_read_gives_one_finding_at_the_last_read() {
    // "One read, one finding": a chain gives one finding, at its last read call
    // (docs/design/data-access.md). The repository read (mark 3) starts the chain, and the
    // library read (mark 2) ends it.
    for (path, source, place) in [
        (
            "src/OrderService.cs",
            "using Microsoft.EntityFrameworkCore;\nclass OrderService {\n    private readonly IOrderRepository _orders;\n    async Task Load(List<int> ids) {\n        foreach (var id in ids) {\n            await _orders.Query().Where(o => o.Id == id).FirstOrDefaultAsync();\n        }\n    }\n}\n",
            (6, 58),
        ),
        (
            "src/main/java/com/example/Orders.java",
            "import jakarta.persistence.EntityManager;\nclass Orders {\n    private final OrderRepository orderRepository;\n    void load(java.util.List<Long> ids) {\n        for (Long id : ids) {\n            orderRepository.query(\"SELECT o FROM Order o\").getResultList();\n        }\n    }\n}\n",
            (6, 60),
        ),
        (
            "src/orders.service.ts",
            "import { Repository } from \"typeorm\";\nexport class Orders {\n  constructor(private readonly orderDao: OrderDao) {}\n  async load(ids: number[]) {\n    for (const id of ids) {\n      await this.orderDao.queryBuilder().where(\"o.id = :id\", { id }).getMany();\n    }\n  }\n}\n",
            (6, 70),
        ),
    ] {
        assert_eq!(places_of(path, source), [place], "{path}");
    }
}

#[test]
fn a_chain_of_a_repository_read_that_ends_in_a_library_page_read_is_not_a_finding() {
    // The last read of the chain asks for one page, so the chain is a page read.
    for (path, source) in [
        (
            "src/OrderService.cs",
            "using Microsoft.EntityFrameworkCore;\nclass OrderService {\n    private readonly IOrderRepository _orders;\n    async Task Load(List<int> pages) {\n        foreach (var page in pages) {\n            await _orders.Query().Skip(page * 10).Take(10).ToListAsync();\n        }\n    }\n}\n",
        ),
        (
            "src/orders.service.ts",
            "import { Repository } from \"typeorm\";\nexport class Orders {\n  constructor(private readonly orderDao: OrderDao) {}\n  async load(pages: number[]) {\n    for (const page of pages) {\n      await this.orderDao.queryBuilder().skip(page * 10).take(10).getMany();\n    }\n  }\n}\n",
        ),
    ] {
        assert_eq!(places_of(path, source), [], "{path}");
    }
}

#[test]
fn a_library_call_in_a_file_that_does_not_import_the_library_is_not_a_finding() {
    for (path, source) in [
        (
            "src/orders.rs",
            "async fn load(ids: &[i64], pool: &Pool) {\n    for id in ids {\n        pool.fetch_one(id).await;\n    }\n}\n",
        ),
        (
            "src/orders.ts",
            "async function load(ids: number[], db: Db) {\n  for (const id of ids) {\n    await db.order.findMany({ where: { id } });\n  }\n}\n",
        ),
        (
            "src/graph.ts",
            "async function load(ids: number[], session: Session) {\n  for (const id of ids) {\n    await session.run(\"MATCH (n) RETURN n\");\n  }\n}\n",
        ),
        (
            "src/Orders.cs",
            "class Orders {\n    void Load(List<int> ids) {\n        foreach (var id in ids) {\n            conn.Query(\"SELECT * FROM orders\");\n        }\n    }\n}\n",
        ),
        (
            "src/main/java/com/example/Orders.java",
            "class Orders {\n    void load(java.util.List<Long> ids) {\n        for (Long id : ids) {\n            jdbc.queryForList(\"SELECT * FROM orders\");\n        }\n    }\n}\n",
        ),
    ] {
        assert_eq!(places_of(path, source), [], "{path}");
    }
}

#[test]
fn prisma_counts_on_a_chain_that_starts_at_a_client_named_prisma_with_no_import() {
    // The one qualifier instead of an import (docs/design/data-access.md, "The import gate").
    let path = "src/orders.service.ts";
    let model_read = "export class Orders {\n  async load(ids: number[]) {\n    for (const id of ids) {\n      await this.prisma.order.findMany({ where: { id } });\n    }\n  }\n}\n";
    let not_a_model = "export class Orders {\n  async load(ids: number[]) {\n    for (const id of ids) {\n      Object.groupBy(ids, (n) => n);\n      await this.prisma.order.findMany({ where: { id } });\n    }\n  }\n}\n";

    assert_eq!(places_of(path, model_read), [(4, 31)]);
    assert_eq!(places_of(path, not_a_model), [(5, 31)]);
}

#[test]
fn a_write_text_in_the_chain_decides_and_a_read_text_with_a_lock_is_a_read() {
    // `sqlx::query("INSERT … RETURNING id").fetch_one(..)` is a write, and `SELECT … FOR UPDATE` is
    // a locking read (docs/design/data-access.md, "The calls, by library").
    let source = "use sqlx::PgPool;\nasync fn load(ids: &[i64], pool: &PgPool) {\n    for id in ids {\n        sqlx::query(\"INSERT INTO orders VALUES ($1) RETURNING id\").bind(id).fetch_one(pool).await;\n        sqlx::query(\"SELECT * FROM orders WHERE id = $1 FOR UPDATE\").bind(id).fetch_one(pool).await;\n    }\n}\n";

    assert_eq!(places_of("src/orders.rs", source), [(5, 79)]);
}

#[test]
fn two_library_reads_of_one_method_in_one_function_have_two_fingerprints() {
    for (path, source) in [
        (
            "src/main/java/com/example/Orders.java",
            "import org.springframework.jdbc.core.JdbcTemplate;\nclass Orders {\n    void load(java.util.List<Long> ids) {\n        for (Long id : ids) {\n            jdbc.queryForList(\"SELECT 1\");\n            jdbc.queryForList(\"SELECT 2\");\n        }\n    }\n}\n",
        ),
        (
            "src/Orders.cs",
            "using Dapper;\nclass Orders {\n    void Load(List<int> ids) {\n        foreach (var id in ids) {\n            conn.Query(\"SELECT 1\");\n            conn.Query(\"SELECT 2\");\n        }\n    }\n}\n",
        ),
        (
            "src/orders.ts",
            "import { Pool } from \"pg\";\nasync function load(ids: number[], pool: Pool) {\n  for (const id of ids) {\n    await pool.query(\"SELECT 1\");\n    await pool.query(\"SELECT 2\");\n  }\n}\n",
        ),
        (
            "src/orders.rs",
            "use sqlx::PgPool;\nasync fn load(ids: &[i64], pool: &PgPool) {\n    for id in ids {\n        sqlx::query(\"SELECT 1\").fetch_one(pool).await;\n        sqlx::query(\"SELECT 2\").fetch_one(pool).await;\n    }\n}\n",
        ),
    ] {
        let prints = fingerprints(path, source);

        assert_eq!(prints.len(), 2, "{path}: {prints:?}");
        assert_ne!(prints[0], prints[1], "{path}");
    }
}

#[test]
fn an_allow_on_the_line_above_the_read_of_a_library_chain_over_many_lines_covers_the_finding() {
    let chain = |allow: &str| {
        format!(
            "use sqlx::PgPool;\nasync fn load(ids: &[i64], pool: &PgPool) {{\n    for id in ids {{\n        sqlx::query(\"SELECT * FROM orders WHERE id = $1\")\n            .bind(id)\n{allow}            .fetch_one(pool)\n            .await;\n    }}\n}}\n"
        )
    };
    let path = "src/orders.rs";
    let allowed = Repo::with_rules(D1_REQUIRED);
    allowed.track(
        path,
        &chain("            // proctor: allow no-query-in-loop: a retry until the row exists\n"),
    );
    let control = Repo::with_rules(D1_REQUIRED);
    control.track(path, &chain(""));

    let with_allow = allowed.check(&[]);
    let without_allow = control.check(&[]);

    assert_eq!(with_allow.status.code(), Some(0), "{}", stdout(&with_allow));
    assert_eq!(stdout(&with_allow), "");
    assert_eq!(
        without_allow.status.code(),
        Some(1),
        "{}",
        stderr(&without_allow)
    );
    assert_eq!(stdout(&without_allow), d1_line("required", path, 6, 14));
}

// The pack and the level (test 7).

#[test]
fn the_rule_is_off_until_the_repository_switches_the_database_pack_on() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 19 }\n");
    repo.track(ONE_READ_PATH, ONE_READ);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn with_the_database_pack_on_the_finding_is_flagged_so_it_is_printed_and_only_strict_exits_1() {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"required\", reviewed = 3 }\n");
    repo.track(ONE_READ_PATH, ONE_READ);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), d1_line("flagged", ONE_READ_PATH, 5, 20));
    assert_eq!(notes(&plain), "");
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    assert_eq!(stdout(&strict), d1_line("flagged", ONE_READ_PATH, 5, 20));
}

#[test]
fn proctor_packs_shows_the_database_pack_switched_on_with_nothing_on_trial() {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"flagged\", reviewed = 3 }\n");
    repo.track(ONE_READ_PATH, ONE_READ);

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(
            "database (edition 3): code that reads or writes a SQL or graph database\n  needs: nothing\n  here: on, level flagged, reviewed 3\n  found: nothing to set up\n"
        ),
        "{}",
        stdout(&output)
    );
}

// The words, the allow comment and the fingerprint.

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track(ONE_READ_PATH, ONE_READ);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this database read runs once for each pass of the loop, so N items cost N round trips"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "load the rows for every pass with one query before the loop, such as `WHERE id IN (..)`, and look each one up in memory; if this is a page loop, a retry or a loop over a short fixed list, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains(&format!("{ONE_READ_PATH}:5")), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_read_of_a_chain_over_many_lines_covers_the_finding() {
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track(
        ONE_READ_PATH,
        "class OrderService {\n    private final OrderRepository orders;\n    void load(List<Long> ids) {\n        for (Long id : ids) {\n            orders\n                // proctor: allow no-query-in-loop: a retry until the token is free\n                .findById(id)\n                .orElseThrow();\n        }\n    }\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

/// The fingerprint of each finding of a `jsonl` run of `proctor check` on `source` at `path`.
fn fingerprints(path: &str, source: &str) -> Vec<String> {
    let repo = Repo::with_rules(D1_REQUIRED);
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

#[test]
fn two_reads_of_one_method_in_one_function_have_two_fingerprints_because_each_holds_its_call() {
    for (path, source) in [
        (
            "src/main/java/com/example/OrderService.java",
            "class OrderService {\n    private final OrderRepository orders;\n    void load(List<Long> ids) {\n        for (Long id : ids) {\n            orders.findById(id);\n            orders.findById(id + 1);\n        }\n    }\n}\n",
        ),
        (
            "src/Orders/OrderService.cs",
            "class OrderService\n{\n    private readonly IOrderRepository _orders;\n    void Load(List<int> ids)\n    {\n        foreach (var id in ids)\n        {\n            _orders.FindById(id);\n            _orders.FindById(id + 1);\n        }\n    }\n}\n",
        ),
        (
            "src/orders/order.service.ts",
            "class OrderService {\n  private orders: OrderRepository;\n  async load(ids: number[]) {\n    for (const id of ids) {\n      await this.orders.findOne(id);\n      await this.orders.findOne(id + 1);\n    }\n  }\n}\n",
        ),
    ] {
        let prints = fingerprints(path, source);

        assert_eq!(prints.len(), 2, "{path}: {prints:?}");
        assert_ne!(prints[0], prints[1], "{path}");
    }
}

#[test]
fn a_read_in_test_code_is_still_a_finding_because_the_rule_does_not_skip_test_paths() {
    let path = "src/test/java/com/example/OrderServiceTest.java";
    let repo = Repo::with_rules(D1_REQUIRED);
    repo.track(path, ONE_READ);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), d1_line("required", path, 5, 20));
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
    let text = explain("no-query-in-loop");

    assert!(
        text.starts_with(
            "pack: database (edition 1); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\n\n# no-query-in-loop (D1)\n"
        ),
        "{text}"
    );
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_ends_with_the_shared_section_on_the_import_gates() {
    let text = explain("no-query-in-loop");

    let (own, shared) = text
        .split_once("## Which files a database library counts in\n")
        .unwrap_or_else(|| panic!("no section on the import gates: {text}"));
    assert!(own.contains("# no-query-in-loop (D1)"), "{own}");
    assert!(
        shared.contains("**Prisma's calls** also count, with no import, on a chain that starts at a name `prisma`"),
        "{shared}"
    );
    assert!(
        shared
            .trim_end()
            .ends_with("a library's calls are missed in the other files."),
        "{shared}"
    );
}

#[test]
fn explain_database_prints_the_pack_with_its_three_rules() {
    assert_eq!(
        explain("database"),
        "\
database (edition 3): code that reads or writes a SQL or graph database
  needs: nothing

rules:
  D1 no-query-in-loop: recommended level flagged, edition 1; languages: Rust, Java, TypeScript, TSX, C#
  D2 no-sql-string-concatenation: recommended level flagged, edition 2; languages: Rust, Java, TypeScript, TSX, C#
  D3 no-unbounded-variable-length-path: recommended level flagged, edition 3; languages: Rust, Java, TypeScript, TSX, C#
"
    );
}
