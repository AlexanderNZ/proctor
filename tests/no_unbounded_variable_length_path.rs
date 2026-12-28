//! Black-box tests of D3 `no-unbounded-variable-length-path` through `proctor check`, `proctor
//! packs` and `proctor explain` (docs/design/data-access.md, "D3 `no-unbounded-variable-length-path`",
//! and "How we'll know it works", tests 1, 4, 5, 7 and 9). Each test makes a throwaway git
//! repository, runs the built binary in it, and reads stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 4), and `tests/rule_speed.rs` holds the speed guard. These tests check what a user sees:
//! the shape table, the place of each finding, the level of the pack and its trial, the words, the
//! fingerprint and the explanation.
//!
//! **A Cypher path as test data (test 9).** D3 reads every Rust string literal, so a literal of
//! this file that held an unbounded path would be a finding in proctor's own code. This file holds
//! none. Each path is made at run time from a prefix and a range that are two literals, and
//! `cypher` joins them: neither literal holds the whole path. The paths that are written whole are
//! in the examples folder, which `.proctor/config.toml` excludes from the check.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const D3_REQUIRED: &str = "no-unbounded-variable-length-path = \"required\"";

const MESSAGE: &str = "this graph path has no upper bound on its length";
const FIX: &str = "give the variable-length path an upper bound, such as `*1..4`";

const BAD_JAVA: &str = "src/rules/no_unbounded_variable_length_path/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_unbounded_variable_length_path/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_unbounded_variable_length_path/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_unbounded_variable_length_path/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_unbounded_variable_length_path/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_unbounded_variable_length_path/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_unbounded_variable_length_path/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_unbounded_variable_length_path/examples/tsx/good.tsx";
const BAD_RS: &str = "src/rules/no_unbounded_variable_length_path/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_unbounded_variable_length_path/examples/rust/good.rs";

/// The text of a Cypher query with one relationship pattern that has `range` after its type: the
/// part between `*` and `]`, with the `*` itself, such as the star and a bound.
fn cypher(range: &str) -> String {
    let start = "MATCH (a)-[:KNOWS";
    format!("{start}{range}]->(b) RETURN b")
}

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

fn d3_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} D3[no-unbounded-variable-length-path] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The lines of `source` that end with the marker of an example.
fn marked_lines(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_end().ends_with("// proctor: expect"))
        .map(|(index, _)| index + 1)
        .collect()
}

/// The `(line, column)` of each finding of D3 in a `check` of `source` at `path`.
fn places_of(path: &str, source: &str) -> Vec<(usize, usize)> {
    let repo = Repo::with_rules(D3_REQUIRED);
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
    let repo = Repo::with_rules(D3_REQUIRED);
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

/// A Java file with an unbounded path at line 2, column 29.
fn one_path() -> String {
    format!(
        "class Friends {{\n    static final String Q = \"{}\";\n}}\n",
        cypher("*")
    )
}

/// The path of [`one_path`].
const ONE_PATH_PATH: &str = "src/main/java/com/example/Friends.java";

// The examples, through the binary (test 5).

/// A copy of the `bad` example at `path` gives a finding at the line of each marker, with the words
/// of the rule, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str) {
    let source = example(example_file);
    let lines = marked_lines(&source);
    let repo = Repo::with_rules(D3_REQUIRED);
    repo.track(path, &source);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found: Vec<usize> = stdout(&output)
        .lines()
        .map(|line| line.split(':').nth(1).unwrap().parse().unwrap())
        .collect();
    assert_eq!(found, lines, "{}", stdout(&output));
    for line in stdout(&output).lines() {
        assert!(
            line.starts_with(&format!("{path}:"))
                && line.ends_with(&format!(
                    ": required D3[no-unbounded-variable-length-path] {MESSAGE}; fix: {FIX}"
                )),
            "{line}"
        );
    }
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_JAVA, "src/main/java/com/example/graph/Friends.java");
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Graph/FriendQueries.cs");
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/graph/friends.ts");
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/graph/Friends.tsx");
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_RS, "src/graph.rs");
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    for (example_file, path) in [
        (GOOD_JAVA, "src/main/java/com/example/graph/Friends.java"),
        (GOOD_CS, "src/Graph/FriendQueries.cs"),
        (GOOD_TS, "src/graph/friends.ts"),
        (GOOD_TSX, "src/graph/Friends.tsx"),
        (GOOD_RS, "src/graph.rs"),
    ] {
        let repo = Repo::with_rules(D3_REQUIRED);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
        assert_eq!(notes(&output), "", "{path}");
    }
}

// The shape table (test 4), through the binary, in each language: one file for each form.

/// A file of each language that holds `text` in one string literal, and the extension of its path.
/// The file has no import and no call: the rule reads the literal alone.
fn wrapped(language: &str, text: &str) -> String {
    match language {
        "java" => format!("class Friends {{\n    static final String Q = \"{text}\";\n}}\n"),
        "cs" => format!("class Friends\n{{\n    const string Q = \"{text}\";\n}}\n"),
        "ts" | "tsx" => format!("export const Q = \"{text}\";\n"),
        _ => format!("const Q: &str = \"{text}\";\n"),
    }
}

const LANGUAGES: [&str; 5] = ["java", "cs", "ts", "tsx", "rs"];

/// The files of `ranges`, one for each range and language, are checked in one run. Returns the
/// indexes of the ranges that gave a finding, with the language that gave it.
fn flagged_ranges(ranges: &[String]) -> BTreeSet<(usize, &'static str)> {
    let repo = Repo::with_rules(D3_REQUIRED);
    for (index, range) in ranges.iter().enumerate() {
        for language in LANGUAGES {
            repo.track(
                &format!("src/f{index}.{language}"),
                &wrapped(language, range),
            );
        }
    }

    let output = repo.check(&[]);

    stdout(&output)
        .lines()
        .map(|line| {
            let path = line.split(':').next().unwrap();
            let (stem, extension) = path.strip_prefix("src/f").unwrap().split_once('.').unwrap();
            let language = LANGUAGES.iter().find(|name| **name == extension).unwrap();
            (stem.parse().unwrap(), *language)
        })
        .collect()
}

/// Each form of the range of a path, and whether the rule flags it. The expected column is from
/// the design's shape table, not from the pattern.
const RANGES: [(&str, bool); 27] = [
    // Flagged: no number at all, or `..` with no number after it.
    ("*", true),
    ("*..", true),
    ("*2..", true),
    ("*1..", true),
    ("*0..", true),
    ("* 2 .. ", true),
    ("*10..", true),
    ("* {since: 2020}", true),
    ("*{since: 2020}", true),
    ("*1.. {since: 2020}", true),
    // Not flagged: a number, an upper bound, or no star.
    ("*3", false),
    ("*30", false),
    ("*1..5", false),
    ("*0..3", false),
    ("*..4", false),
    ("*10..20", false),
    ("*1..4 {since: 2020}", false),
    ("* 1 .. 4 ", false),
    ("", false),
    (" {since: 2020}", false),
    // Not a range: text between `*` and `]` that is not a range is not a path.
    ("*+", false),
    ("*x", false),
    ("*1..x", false),
    ("*3 {x}", false),
    ("*1.", false),
    ("*.", false),
    ("*3*", false),
];

#[test]
fn a_path_is_unbounded_when_its_range_has_no_number_or_no_number_after_the_dots() {
    let ranges: Vec<String> = RANGES.iter().map(|(range, _)| cypher(range)).collect();

    let flagged = flagged_ranges(&ranges);

    let expected: BTreeSet<(usize, &str)> = RANGES
        .iter()
        .enumerate()
        .filter(|(_, (_, unbounded))| *unbounded)
        .flat_map(|(index, _)| LANGUAGES.map(|language| (index, language)))
        .collect();
    assert_eq!(flagged, expected);
}

/// Each way to write what comes before the `[` of a path, and whether it counts as a path.
const STARTS: [(&str, bool); 7] = [
    ("MATCH (a)-[", true),
    ("MATCH (a) -[", true),
    ("MATCH (a)<-[", true),
    ("MATCH (a) <- [", true),
    ("MATCH (a)->[", false),
    ("MATCH a-[", false),
    ("MATCH (a)--[", false),
];

#[test]
fn a_path_stands_after_a_node_and_a_dash_or_an_arrow_and_not_after_a_bare_name() {
    // The start is joined to the range at run time, so no literal of this file holds the path.
    let texts: Vec<String> = STARTS
        .iter()
        .map(|(start, _)| format!("{start}:KNOWS{}]->(b)", "*"))
        .collect();

    let flagged = flagged_ranges(&texts);

    let expected: BTreeSet<(usize, &str)> = STARTS
        .iter()
        .enumerate()
        .filter(|(_, (_, path))| *path)
        .flat_map(|(index, _)| LANGUAGES.map(|language| (index, language)))
        .collect();
    assert_eq!(flagged, expected);
}

/// Each way to write the variable and the types of a relationship before its star.
const TYPES: [&str; 6] = [
    "",
    "r",
    ":KNOWS",
    "r:KNOWS|LIKES",
    " r : KNOWS ",
    ":`KNOWS`",
];

#[test]
fn a_path_may_have_a_variable_and_several_types_before_its_star() {
    let texts: Vec<String> = TYPES
        .iter()
        .map(|types| format!("MATCH (a)-[{types}{}]->(b)", "*"))
        .collect();

    let flagged = flagged_ranges(&texts);

    let expected: BTreeSet<(usize, &str)> = TYPES
        .iter()
        .enumerate()
        .flat_map(|(index, _)| LANGUAGES.map(|language| (index, language)))
        .collect();
    assert_eq!(flagged, expected);
}

#[test]
fn a_literal_that_holds_a_call_that_stops_at_the_first_match_is_not_flagged_but_a_near_name_is() {
    let star = "*";
    let texts = [
        // The two calls of the design.
        format!("MATCH p = shortestPath((a)-[:KNOWS{star}]->(b)) RETURN p"),
        format!("MATCH p = allShortestPaths((a)-[{star}]-(b)) RETURN p"),
        // A second, unbounded path in the same literal: missed by design.
        format!("MATCH p = shortestPath((a)-[:X{star}1..3]->(b)), (b)-[{star}]->(c)"),
        // The words with no call after them, or another call, are not the exception.
        format!("MATCH (a)-[:KNOWS{star}]->(b) // the shortestPath of a, not a call"),
        format!("MATCH p = shortestPaths((a)-[:KNOWS{star}]->(b)) RETURN p"),
        format!("MATCH p = allShortestPath((a)-[:KNOWS{star}]->(b)) RETURN p"),
    ];

    let flagged = flagged_ranges(&texts);

    let expected: BTreeSet<(usize, &str)> = [3, 4, 5]
        .into_iter()
        .flat_map(|index| LANGUAGES.map(|language| (index, language)))
        .collect();
    assert_eq!(flagged, expected);
}

// The interpolation forms: a hole in the range is a bound.

#[test]
fn an_interpolation_in_the_range_is_a_bound_in_each_language_that_has_one() {
    // Each source has `STAR` where the star of the path goes, so no literal of this file holds a
    // whole path. (path, a source with a hole in the range, a source with a hole elsewhere)
    for (path, bounded, unbounded) in [
        (
            "src/Friends.ts",
            "export const f = (depth: number) => `MATCH (a)-[:KNOWSSTAR1..${depth}]->(b)`;\n",
            "export const f = (id: number) => `MATCH (a {id: ${id}})-[:KNOWSSTAR]->(b)`;\n",
        ),
        (
            "src/Friends.cs",
            "class Friends { string F(int depth) => $\"MATCH (a)-[:KNOWSSTAR1..{depth}]->(b)\"; }\n",
            "class Friends { string F(int id) => $\"MATCH (a {{id: {id}}})-[:KNOWSSTAR]->(b)\"; }\n",
        ),
        (
            "src/friends.rs",
            "fn f(depth: u32) -> String { format!(\"MATCH (a)-[:KNOWSSTAR1..{depth}]->(b)\") }\n",
            "fn f(id: u32) -> String { format!(\"MATCH (a {{id: {id}}})-[:KNOWSSTAR]->(b)\") }\n",
        ),
    ] {
        let bounded = bounded.replace("STAR", "*");
        let unbounded = unbounded.replace("STAR", "*");

        assert_eq!(places_of(path, &bounded), [], "{path}");
        assert_eq!(places_of(path, &unbounded).len(), 1, "{path}");
    }
}

// The place of a finding, in each kind of literal.

/// A source made of `head`, `prefix`, a literal and `tail`: the finding of D3 is expected at the
/// line after the lines of `head`, and at the column after `prefix`.
struct Place {
    path: &'static str,
    head: &'static str,
    prefix: &'static str,
    literal: String,
    tail: &'static str,
}

impl Place {
    fn source(&self) -> String {
        format!("{}{}{}{}", self.head, self.prefix, self.literal, self.tail)
    }

    fn expected(&self) -> (usize, usize) {
        (
            self.head.lines().count() + 1,
            self.prefix.chars().count() + 1,
        )
    }
}

/// The text of one query with an unbounded path, and of one that spans many lines.
fn one_and_many_lines() -> (String, String) {
    let many_lines = format!(
        "MATCH (a)\n    WHERE a.id = 1\n    MATCH (a)-[:KNOWS{}]->(b)\n    RETURN b",
        "*"
    );
    (cypher("*"), many_lines)
}

/// Java and C# literals, and the place where each finding is expected.
fn java_and_csharp_places() -> Vec<Place> {
    let (one, many_lines) = one_and_many_lines();
    vec![
        // A Java text block cannot carry a marker, so it is proved here: the finding is at the line
        // where the block opens, not at the line of the path.
        Place {
            path: "src/Friends.java",
            head: "class Friends {\n",
            prefix: "    static final String Q = ",
            literal: format!("\"\"\"\n    {many_lines}\n    \"\"\""),
            tail: ";\n}\n",
        },
        Place {
            path: "src/Friends.java",
            head: "interface Friends {\n",
            prefix: "    @Query(",
            literal: format!("\"{one}\""),
            tail: ")\n    List<Person> reachable();\n}\n",
        },
        Place {
            path: "src/Friends.cs",
            head: "class Friends\n{\n",
            prefix: "    const string Q = ",
            literal: format!("@\"{one}\""),
            tail: ";\n}\n",
        },
        Place {
            path: "src/Friends.cs",
            head: "class Friends\n{\n",
            prefix: "    const string Q = ",
            literal: format!("@\"{many_lines}\""),
            tail: ";\n}\n",
        },
        Place {
            path: "src/Friends.cs",
            head: "class Friends\n{\n",
            prefix: "    const string Q = ",
            literal: format!("\"\"\"\n    {many_lines}\n    \"\"\""),
            tail: ";\n}\n",
        },
        Place {
            path: "src/Friends.cs",
            head: "class Friends\n{\n",
            prefix: "    string F(string id) => ",
            literal: format!("$\"{one} WHERE a.id = {{id}}\""),
            tail: ";\n}\n",
        },
        Place {
            path: "src/Friends.cs",
            head: "class Friends\n{\n",
            prefix: "    string F(string id) => ",
            literal: format!("$@\"{one} WHERE a.id = {{id}}\""),
            tail: ";\n}\n",
        },
    ]
}

/// TypeScript and Rust literals, and the place where each finding is expected.
fn typescript_and_rust_places() -> Vec<Place> {
    let (one, many_lines) = one_and_many_lines();
    vec![
        Place {
            path: "src/friends.ts",
            head: "",
            prefix: "export const q = ",
            literal: format!("`{many_lines}`"),
            tail: ";\n",
        },
        Place {
            path: "src/friends.ts",
            head: "import { cypher } from \"./cypher\";\n",
            prefix: "export const q = cypher",
            literal: format!("`{one}`"),
            tail: ";\n",
        },
        Place {
            path: "src/friends.ts",
            head: "",
            prefix: "export const q = ",
            literal: format!("'{one}'"),
            tail: ";\n",
        },
        Place {
            path: "src/friends.rs",
            head: "fn f() {\n",
            prefix: "    let q = ",
            literal: format!("r#\"{one}\"#"),
            tail: ";\n}\n",
        },
        Place {
            path: "src/friends.rs",
            head: "fn f() {\n",
            prefix: "    let q = ",
            literal: format!("r#\"{many_lines}\"#"),
            tail: ";\n}\n",
        },
        // White space between the node and the dash may be a line break.
        Place {
            path: "src/friends.rs",
            head: "fn f() {\n",
            prefix: "    let q = ",
            literal: format!("r#\"MATCH (a)\n    -[:KNOWS{}]->(b)\"#", "*"),
            tail: ";\n}\n",
        },
        Place {
            path: "src/friends.rs",
            head: "fn f(id: i64) {\n",
            prefix: "    let q = format!(",
            literal: format!("\"{one} WHERE a.id = {{}}\""),
            tail: ", id);\n}\n",
        },
        Place {
            path: "src/friends.rs",
            head: "fn f() {\n",
            prefix: "    let q = query!(",
            literal: format!("\"{one}\""),
            tail: ");\n}\n",
        },
    ]
}

#[test]
fn a_finding_starts_at_the_start_of_the_literal_in_each_kind_of_literal() {
    let places: Vec<Place> = java_and_csharp_places()
        .into_iter()
        .chain(typescript_and_rust_places())
        .collect();

    for place in &places {
        assert_eq!(
            places_of(place.path, &place.source()),
            [place.expected()],
            "{}: {}",
            place.path,
            place.source()
        );
    }
}

#[test]
fn a_text_block_with_a_bounded_path_is_not_a_finding() {
    let bounded = format!("MATCH (a)-[:KNOWS{}]->(b)\n    RETURN b", "*1..4");
    let source = format!(
        "class Friends {{\n    static final String Q = \"\"\"\n    {bounded}\n    \"\"\";\n}}\n"
    );

    assert_eq!(places_of("src/Friends.java", &source), []);
}

#[test]
fn one_literal_with_two_unbounded_paths_is_one_finding() {
    let both = format!("{} UNION {}", cypher("*"), cypher("*2.."));
    let source = format!("class Friends {{\n    static final String Q = \"{both}\";\n}}\n");

    assert_eq!(places_of("src/Friends.java", &source), [(2, 29)]);
}

#[test]
fn two_literals_are_two_findings_on_their_own_lines() {
    let source = format!(
        "class Friends {{\n    static final String A = \"{}\";\n    static final String B = \"{}\";\n    static final String C = \"{}\";\n}}\n",
        cypher("*"),
        cypher("*1..3"),
        cypher("*..")
    );

    assert_eq!(places_of("src/Friends.java", &source), [(2, 29), (4, 29)]);
}

// The level, the pack and its trial.

/// The note when `database` is reviewed at edition 2 and a file in a language of the rule is
/// checked: D3 joined the pack at edition 3.
const TRIAL_NOTE: &str = "proctor: database is at edition 3 and you reviewed edition 2. On trial, running report-only: no-unbounded-variable-length-path. See its findings with `proctor check --include-report-only`, then set packs.database.reviewed = 3\n";

#[test]
fn the_rule_is_off_until_the_repository_switches_the_database_pack_on() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 19 }\n");
    repo.track(ONE_PATH_PATH, &one_path());

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn with_the_database_pack_reviewed_at_2_the_rule_is_on_trial_so_the_finding_is_not_printed_and_the_note_names_it()
 {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"required\", reviewed = 2 }\n");
    repo.track(ONE_PATH_PATH, &one_path());

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0), "{}", stderr(&loud));
    assert_eq!(stdout(&loud), d3_line("report-only", ONE_PATH_PATH, 2, 29));
}

#[test]
fn with_the_database_pack_reviewed_at_3_the_finding_is_flagged_so_it_is_printed_and_only_strict_exits_1()
 {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"required\", reviewed = 3 }\n");
    repo.track(ONE_PATH_PATH, &one_path());

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), d3_line("flagged", ONE_PATH_PATH, 2, 29));
    assert_eq!(notes(&plain), "");
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    assert_eq!(stdout(&strict), d3_line("flagged", ONE_PATH_PATH, 2, 29));
}

#[test]
fn proctor_packs_shows_the_database_pack_on_trial_for_this_rule_when_a_java_file_is_there() {
    let repo = Repo::with_config("[packs]\ndatabase = { level = \"flagged\", reviewed = 2 }\n");
    repo.track(ONE_PATH_PATH, &one_path());

    let output = repo.run("packs", &[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        stdout(&output).contains(
            "database (edition 3): code that reads or writes a SQL or graph database\n  needs: nothing\n  here: on, level flagged, reviewed 2; on trial: no-unbounded-variable-length-path\n  found: nothing to set up\n"
        ),
        "{}",
        stdout(&output)
    );
}

#[test]
fn a_finding_in_test_code_is_still_a_finding_because_the_rule_does_not_skip_test_paths() {
    let path = "src/test/java/com/example/FriendsTest.java";
    let repo = Repo::with_rules(D3_REQUIRED);
    repo.track(path, &one_path());

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), d3_line("required", path, 2, 29));
}

// The words, the allow comment and the fingerprint.

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(D3_REQUIRED);
    repo.track(ONE_PATH_PATH, &one_path());

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this Cypher path can follow relationships to any depth, so one query can walk the whole graph"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "give the path the smallest upper bound the query needs, such as `*1..4`; if the graph's shape ends every path, such as a tree, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains(&format!("{ONE_PATH_PATH}:2")), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_literal_covers_the_finding() {
    let repo = Repo::with_rules(D3_REQUIRED);
    repo.track(
        ONE_PATH_PATH,
        &format!(
            "class Friends {{\n    // proctor: allow no-unbounded-variable-length-path: the graph is a tree\n    static final String Q = \"{}\";\n}}\n",
            cypher("*")
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_above_a_text_block_covers_the_finding_at_the_line_where_the_block_opens() {
    // The finding of a text block is at the line where the block opens, so the `allow` goes on
    // the line above that line, not above the line of the path.
    let repo = Repo::with_rules(D3_REQUIRED);
    repo.track(
        ONE_PATH_PATH,
        &format!(
            "class Friends {{\n    // proctor: allow no-unbounded-variable-length-path: the graph is a tree\n    static final String Q = \"\"\"\n        {}\n        \"\"\";\n}}\n",
            cypher("*")
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn two_literals_of_one_file_have_two_fingerprints_and_a_literal_keeps_its_fingerprint_when_it_moves()
 {
    // The fingerprint holds the literal, so two literals that differ have two fingerprints, and
    // the same literal on another line is the same finding for the ratchet.
    for (path, one, two, head) in [
        (
            "src/Friends.java",
            format!("static final String A = \"{}\";", cypher("*")),
            format!("static final String B = \"{}\";", cypher("*2..")),
            "class Friends {\n",
        ),
        (
            "src/Friends.cs",
            format!("const string A = \"{}\";", cypher("*")),
            format!("const string B = \"{}\";", cypher("*2..")),
            "class Friends {\n",
        ),
        (
            "src/friends.ts",
            format!("export const a = `{}`;", cypher("*")),
            format!("export const b = `{}`;", cypher("*2..")),
            "",
        ),
        (
            "src/friends.rs",
            format!("const A: &str = r\"{}\";", cypher("*")),
            format!("const B: &str = r\"{}\";", cypher("*2..")),
            "",
        ),
    ] {
        let both = format!("{head}{one}\n{two}\n");
        let moved = format!("{head}\n\n{one}\n");
        let first_only = format!("{head}{one}\n");

        let prints = fingerprints(path, &both);

        assert_eq!(prints.len(), 2, "{path}: {prints:?}");
        assert_ne!(prints[0], prints[1], "{path}");
        // The literal moved two lines down, and the other literal left: it is the same one.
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
    let text = explain("no-unbounded-variable-length-path");

    assert!(
        text.starts_with(
            "pack: database (edition 3); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\n\n# no-unbounded-variable-length-path (D3)\n"
        ),
        "{text}"
    );
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_gives_the_two_false_alarms_and_the_misses_that_the_design_names() {
    let text = explain("no-unbounded-variable-length-path");

    for part in [
        "## What it catches",
        "## Why it matters",
        "## False alarms and what to do",
        "## What it misses, by design",
        "shortestPath(",
        "check.exclude",
        "Gremlin",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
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
