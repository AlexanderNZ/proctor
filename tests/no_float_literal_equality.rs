//! Black-box tests of C17 `no-float-literal-equality` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/values-and-secrets.md, "V2 `no-float-literal-equality`", and
//! "How we'll know it works", tests 1 to 3, 5 and 7; V2 was the working name of the rule). Each
//! test makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr,
//! the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 1), and `tests/rule_speed.rs` holds the speed guard (test 6). These tests check what a
//! user sees: the places of the findings, the shapes of the "Flagged" and "Not flagged" columns,
//! the level, the trial of a rule that joined `core` at edition 18, and the explanation.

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

const C17_REQUIRED: &str = "no-float-literal-equality = \"required\"";

const MESSAGE: &str = "this compares a floating-point value to a literal exactly";
const FIX: &str = "compare the difference with a small tolerance";

const BAD_RUST: &str = "src/rules/no_float_literal_equality/examples/rust/bad.rs";
const GOOD_RUST: &str = "src/rules/no_float_literal_equality/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_float_literal_equality/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_float_literal_equality/examples/java/good.java";
const BAD_CS: &str = "src/rules/no_float_literal_equality/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_float_literal_equality/examples/csharp/good.cs";
const BAD_TS: &str = "src/rules/no_float_literal_equality/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_float_literal_equality/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_float_literal_equality/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_float_literal_equality/examples/tsx/good.tsx";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column where the comparison starts, that is, where its left operand starts. A line with two
// comparisons has two pairs, and `(x == 0.1) == flag` is a finding at `x`, inside the brackets.
const BAD_RUST_PLACES: [(usize, usize); 38] = [
    (5, 5),
    (9, 5),
    (13, 5),
    (17, 5),
    (21, 5),
    (25, 5),
    (29, 5),
    (33, 5),
    (37, 5),
    (41, 5),
    (45, 5),
    (49, 5),
    (53, 5),
    (57, 5),
    (61, 5),
    (65, 5),
    (69, 5),
    (73, 5),
    (77, 5),
    (81, 5),
    (85, 5),
    (89, 5),
    (93, 5),
    (97, 5),
    (101, 5),
    (105, 8),
    (111, 11),
    (118, 14),
    (124, 30),
    (128, 5),
    (128, 17),
    (132, 5),
    (136, 6),
    (140, 5),
    (145, 5),
    (149, 5),
    (153, 5),
    (158, 22),
];

const BAD_JAVA_PLACES: [(usize, usize); 42] = [
    (6, 16),
    (10, 16),
    (14, 16),
    (18, 16),
    (22, 16),
    (26, 16),
    (30, 16),
    (34, 16),
    (38, 16),
    (42, 16),
    (46, 16),
    (50, 16),
    (54, 16),
    (58, 16),
    (62, 16),
    (66, 16),
    (70, 16),
    (74, 16),
    (78, 16),
    (82, 16),
    (86, 16),
    (90, 16),
    (94, 16),
    (98, 16),
    (102, 16),
    (106, 16),
    (110, 16),
    (114, 16),
    (118, 16),
    (122, 16),
    (126, 13),
    (132, 16),
    (138, 17),
    (142, 44),
    (146, 16),
    (146, 28),
    (150, 16),
    (154, 17),
    (158, 16),
    (163, 16),
    (167, 16),
    (171, 16),
];

const BAD_CS_PLACES: [(usize, usize); 40] = [
    (8, 16),
    (13, 16),
    (18, 16),
    (23, 16),
    (28, 16),
    (33, 16),
    (38, 16),
    (43, 16),
    (48, 16),
    (53, 16),
    (58, 16),
    (63, 16),
    (68, 16),
    (73, 16),
    (78, 16),
    (83, 16),
    (88, 16),
    (93, 16),
    (98, 16),
    (103, 16),
    (108, 16),
    (113, 16),
    (118, 16),
    (123, 16),
    (128, 16),
    (133, 16),
    (138, 16),
    (143, 13),
    (151, 16),
    (159, 16),
    (164, 34),
    (167, 41),
    (171, 16),
    (171, 28),
    (176, 16),
    (181, 17),
    (186, 16),
    (192, 16),
    (197, 16),
    (202, 16),
];

const BAD_TS_PLACES: [(usize, usize); 39] = [
    (5, 10),
    (9, 10),
    (13, 10),
    (17, 10),
    (21, 10),
    (25, 10),
    (29, 10),
    (33, 10),
    (37, 10),
    (41, 10),
    (45, 10),
    (49, 10),
    (53, 10),
    (57, 10),
    (61, 10),
    (65, 10),
    (69, 10),
    (73, 10),
    (77, 10),
    (81, 10),
    (85, 10),
    (89, 10),
    (93, 10),
    (97, 10),
    (101, 10),
    (105, 7),
    (111, 10),
    (117, 10),
    (121, 31),
    (124, 59),
    (127, 10),
    (127, 23),
    (131, 10),
    (135, 11),
    (139, 10),
    (144, 10),
    (148, 10),
    (152, 10),
    (156, 10),
];

const BAD_TSX_PLACES: [(usize, usize); 7] = [
    (5, 21),
    (10, 14),
    (14, 25),
    (18, 33),
    (22, 14),
    (26, 14),
    (30, 14),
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

    /// A repository with `core` on at `required` and reviewed at edition `reviewed`, and the
    /// extra `[rules]` lines `rules`.
    fn with_core_reviewed(reviewed: u32, rules: &str) -> Self {
        Self::with_config(&format!(
            "[packs]\ncore = {{ level = \"required\", reviewed = {reviewed} }}\n\n[rules]\n{rules}\n"
        ))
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

    /// The findings that the log holds: one JSON object for each line of each file under
    /// `<state>/proctor/findings`. An empty list when no log exists.
    fn logged_findings(&self) -> Vec<serde_json::Value> {
        let findings = self.state.path().join("proctor").join("findings");
        if !findings.exists() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for repository in fs::read_dir(&findings).unwrap() {
            for file in fs::read_dir(repository.unwrap().path()).unwrap() {
                let text = fs::read_to_string(file.unwrap().path()).unwrap();
                found.extend(text.lines().map(|line| serde_json::from_str(line).unwrap()));
            }
        }
        found
    }
}

/// Whether the extension of `path` is one of `extensions`.
fn extension_is(path: &str, extensions: &[&str]) -> bool {
    Path::new(path)
        .extension()
        .is_some_and(|found| extensions.iter().any(|extension| found == *extension))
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

fn c17_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!(
        "{path}:{line}:{column}: {level} C17[no-float-literal-equality] {MESSAGE}; fix: {FIX}\n"
    )
}

/// The concise output of C17 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c17_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

// A repository, its output and the helpers of the tests.

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path}\n{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{path}\n{source}");
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings(path: &str, source: &str, places: &[(usize, usize)]) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{path}\n{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        concise_at("required", path, places),
        "{path}\n{source}"
    );
}

/// The line and the column (both from 1) of the first `needle` in `source`, worked out from the
/// text of the source and not from the rule.
fn place_of(source: &str, needle: &str) -> (usize, usize) {
    source
        .lines()
        .enumerate()
        .find_map(|(index, line)| line.find(needle).map(|offset| (index + 1, offset + 1)))
        .unwrap()
}

/// A file with one comparison on each line, `<before> == <literal> <after>`, as `wrap` makes it
/// from the comparison. The places are the start of each comparison.
fn one_comparison_per_line(
    wrap: impl Fn(&str) -> String,
    comparisons: &[String],
) -> (String, Vec<(usize, usize)>) {
    let mut source = String::new();
    let mut places = Vec::new();
    for (index, comparison) in comparisons.iter().enumerate() {
        let line = wrap(comparison);
        let (_, column) = place_of(&line, comparison);
        places.push((index + 1, column));
        source.push_str(&line);
        source.push('\n');
    }
    (source, places)
}

// The examples, through the binary (test 3).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_comparison_and_exits_1() {
    assert_bad_copy(BAD_RUST, "src/lib.rs", &BAD_RUST_PLACES);
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_comparison_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/Prices.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_comparison_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Orders/Prices.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_comparison_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/prices.ts", &BAD_TS_PLACES);
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_comparison_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/Prices.tsx", &BAD_TSX_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track("src/lib.rs", &example(GOOD_RUST));
    repo.track("src/main/java/com/example/Good.java", &example(GOOD_JAVA));
    repo.track("src/Orders/Good.cs", &example(GOOD_CS));
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The level, the words and the allow comment.

const ONE_COMPARISON: &str = "fn is_tenth(x: f64) -> bool {\n    x == 0.1\n}\n";

#[test]
fn at_its_recommended_level_the_finding_is_flagged_so_it_is_printed_and_the_run_exits_0() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 18 }\n");
    repo.track("src/lib.rs", ONE_COMPARISON);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(stdout(&plain), c17_line("flagged", "src/lib.rs", 2, 5));
    assert_eq!(notes(&plain), "");
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    assert_eq!(stdout(&strict), c17_line("flagged", "src/lib.rs", 2, 5));
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track("src/lib.rs", ONE_COMPARISON);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this compares a floating-point value to a literal exactly, and a computed value is rarely exact"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "check that the absolute difference is less than a small tolerance; if this value is only ever set, never computed, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/lib.rs:2"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_comparison_covers_the_finding() {
    assert_clean(
        "src/lib.rs",
        "fn is_default(scale: f64) -> bool {\n    // proctor: allow no-float-literal-equality: the scale is set from a list, never computed\n    scale == 1.0\n}\n",
    );
}

#[test]
fn the_fingerprint_holds_the_comparison_so_two_comparisons_of_one_line_differ() {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn both(x: f64, y: f64) -> bool {\n    x == 0.1 && y == 0.2\n}\n",
    );

    let output = repo.check(&["--format", "jsonl"]);

    let prints: Vec<String> = stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            finding["fingerprint"].as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(prints.len(), 2, "{prints:?}");
    assert_ne!(prints[0], prints[1]);
    assert!(prints.iter().all(|print| print.len() == 64));
}

#[test]
fn a_comparison_in_test_code_is_still_a_finding_because_the_rule_does_not_skip_test_paths() {
    for path in [
        "tests/prices.rs",
        "src/test/java/com/example/PricesTest.java",
        "src/prices.test.ts",
        "Shop.Tests/PricesTests.cs",
    ] {
        let source = match path.rsplit('.').next().unwrap() {
            "rs" => ONE_COMPARISON.to_owned(),
            "java" => "class PricesTest {\n    boolean f(double x) {\n        return x == 0.1;\n    }\n}\n".to_owned(),
            "ts" => "export const f = (x: number) => x === 0.1;\n".to_owned(),
            _ => "class PricesTests\n{\n    bool F(double x) => x == 0.1;\n}\n".to_owned(),
        };

        let output = check_file(path, &source);

        assert_eq!(output.status.code(), Some(1), "{path}: {}", stdout(&output));
        assert!(
            stdout(&output).contains(&format!(
                " required C17[no-float-literal-equality] {MESSAGE}"
            )),
            "{path}: {}",
            stdout(&output)
        );
    }
}

// The shapes of the table of the design. A column is worked out from the source text.

/// Literals that are flagged in every language, as the table gives them: a decimal point, an
/// exponent, a digit that is not zero, with a sign or a suffix where the language has one.
const COMMON_FLAGGED: [&str; 9] = [
    "0.1", "1.0", "2.5e3", "1e-3", "1.5E+2", "10.0", "0.05", "1_000.5", "1.0e0",
];

/// Literals of zero in every spelling that the language has: never a finding.
const COMMON_ZERO: [&str; 4] = ["0.0", "0e0", "0.0e5", "0.00e-3"];

/// Literals in a minus sign and brackets, to three levels: flagged on either side.
const WRAPPED_FLAGGED: [&str; 8] = [
    "-0.5",
    "(0.5)",
    "(-0.5)",
    "-(0.5)",
    "((0.5))",
    "(-(0.5))",
    "-((0.5))",
    "(((0.5)))",
];

/// Zeros in a minus sign and brackets: never a finding, at any level.
const WRAPPED_ZERO: [&str; 7] = [
    "-0.0",
    "(0.0)",
    "(-0.0)",
    "-(0.0)",
    "((0.0))",
    "(((-0.0)))",
    "-((0.0))",
];

/// For each literal two comparisons, the literal on the right of `equal` and on the left of
/// `unequal`.
fn wrapped_comparisons(equal: &str, unequal: &str, literals: &[&str]) -> Vec<String> {
    literals
        .iter()
        .flat_map(|l| [format!("x {equal} {l}"), format!("{l} {unequal} x")])
        .collect()
}

#[test]
fn rust_flags_each_spelling_of_a_float_literal_that_is_not_zero_on_either_side_of_either_operator()
{
    let mut literals: Vec<String> = COMMON_FLAGGED.map(str::to_owned).into();
    literals.extend(
        [
            "1.", "1.5_f32", "1.5f64", "1f64", "1_0_f32", "2f32", "1e3f64", "0.5_f64",
        ]
        .map(str::to_owned),
    );
    for operator in ["==", "!="] {
        let comparisons: Vec<String> = literals
            .iter()
            .flat_map(|l| [format!("x {operator} {l}"), format!("{l} {operator} x")])
            .collect();
        let (body, places) = one_comparison_per_line(|c| format!("    let _ = {c};"), &comparisons);
        assert_findings(
            "src/lib.rs",
            &format!("fn f(x: f64) {{\n{body}}}\n"),
            &shift(&places),
        );
    }
}

/// The same places one line down, for a file that opens a function on its first line.
fn shift(places: &[(usize, usize)]) -> Vec<(usize, usize)> {
    places
        .iter()
        .map(|(line, column)| (line + 1, *column))
        .collect()
}

#[test]
fn rust_does_not_flag_any_zero_a_hex_or_binary_integer_a_whole_number_or_an_integer_suffix() {
    let mut literals: Vec<String> = COMMON_ZERO.map(str::to_owned).into();
    literals.extend(
        [
            "0_0.0_0", "00.00", "0.", "0.0_f64", "0f32", "0_f64", "0f64", "-0.0", "(0.0)",
            "(-0.0)", "0x1f32", "0xf64", "0b101", "5u64", "1", "10", "1_000",
        ]
        .map(str::to_owned),
    );
    let lines: String = literals
        .iter()
        .flat_map(|l| {
            [
                format!("    let _ = x == {l};\n"),
                format!("    let _ = {l} != x;\n"),
            ]
        })
        .collect();

    assert_clean("src/lib.rs", &format!("fn f(x: f64) {{\n{lines}}}\n"));
}

#[test]
fn rust_flags_a_negated_or_bracketed_literal_to_three_levels_and_not_a_zero_in_them() {
    let mut flagged = WRAPPED_FLAGGED.to_vec();
    flagged.push("-2f64");
    let (body, places) = one_comparison_per_line(
        |c| format!("    let _ = {c};"),
        &wrapped_comparisons("==", "!=", &flagged),
    );
    assert_findings(
        "src/lib.rs",
        &format!("fn f(x: f64) {{\n{body}}}\n"),
        &shift(&places),
    );

    let (body, _) = one_comparison_per_line(
        |c| format!("    let _ = {c};"),
        &wrapped_comparisons("==", "!=", &WRAPPED_ZERO),
    );
    assert_clean("src/lib.rs", &format!("fn f(x: f64) {{\n{body}}}\n"));
}

#[test]
fn rust_flags_only_equality_and_not_the_other_comparisons_or_arithmetic_with_the_literal() {
    let operators = ["<", "<=", ">", ">=", "&&", "||", "+", "-", "*", "/", "%"]
        .map(|operator| format!("x {operator} 0.1"));
    let bodies = [
        "x * 0.5 == y",
        "x == y + 0.1",
        "x == round(0.1)",
        "x == y * 0.5",
        "x == a.b(0.1)",
        "x == [0.1][0]",
        "x.eq(&0.5)",
        "x.ne(&0.5)",
        "x == RATE",
        "a == b",
    ]
    .map(str::to_owned);
    let lines: String = operators
        .iter()
        .chain(&bodies)
        .map(|body| format!("    let _ = {body};\n"))
        .collect::<Vec<_>>()
        .concat();

    assert_clean(
        "src/lib.rs",
        &format!("fn f(x: f64, y: f64) {{\n{lines}}}\n"),
    );
}

#[test]
fn rust_does_not_read_a_float_in_a_macro_a_pattern_a_comment_or_a_string() {
    assert_clean(
        "src/lib.rs",
        "fn f(x: f64) {\n    assert_eq!(x, 0.1);\n    assert!(x == 0.1);\n    debug_assert_ne!(x, 0.1);\n}\n",
    );
    assert_clean(
        "src/lib.rs",
        "fn f(x: f64) -> u8 {\n    match x {\n        0.1 => 1,\n        0.2..=0.5 => 2,\n        _ => 0,\n    }\n}\n",
    );
    assert_clean(
        "src/lib.rs",
        "fn f(x: f64) -> bool {\n    // x == 0.1\n    /* x != 0.1 */\n    let text = \"x == 0.1\";\n    let raw = r#\"x != 0.1\"#;\n    x < 0.1\n}\n",
    );
}

#[test]
fn rust_gives_one_finding_for_a_comparison_with_a_literal_on_both_sides() {
    assert_findings(
        "src/lib.rs",
        "fn f() -> bool {\n    0.1 == 0.2\n}\n",
        &[(2, 5)],
    );
}

#[test]
fn java_flags_each_spelling_of_a_float_literal_that_is_not_zero_on_either_side_of_either_operator()
{
    let mut literals: Vec<String> = COMMON_FLAGGED.map(str::to_owned).into();
    literals.extend(
        [
            "1.", ".5", "1.5f", "1.5F", "2.5d", "2.5D", "1d", "3F", "1e3d", "0x1.8p1", "0x1p3f",
            "0X.8p1", "0x1.8", "0x0.1p0",
        ]
        .map(str::to_owned),
    );
    for operator in ["==", "!="] {
        let comparisons: Vec<String> = literals
            .iter()
            .flat_map(|l| [format!("x {operator} {l}"), format!("{l} {operator} x")])
            .collect();
        let (body, places) =
            one_comparison_per_line(|c| format!("        boolean b = {c};"), &comparisons);
        assert_findings(
            "src/Prices.java",
            &format!("class Prices {{\n    void f(double x) {{\n{body}    }}\n}}\n"),
            &places.iter().map(|(l, c)| (l + 2, *c)).collect::<Vec<_>>(),
        );
    }
}

#[test]
fn java_does_not_flag_any_zero_an_integer_a_character_a_named_constant_or_a_method() {
    let mut literals: Vec<String> = COMMON_ZERO.map(str::to_owned).into();
    literals.extend(
        [
            "0_0.0_0",
            "00.00",
            "0.",
            ".0",
            "0f",
            "0F",
            "0d",
            "0D",
            "0.0f",
            "0.0F",
            "0.0d",
            "-0.0",
            "(0.0)",
            "(-0.0)",
            "0x0.0p0",
            "0x0p0",
            "0X0.0P0f",
            "0x1F",
            "0x1f",
            "10L",
            "1",
            "10",
            "'a'",
            "HALF",
            "Double.NaN",
            "x.value()",
        ]
        .map(str::to_owned),
    );
    let lines: String = literals
        .iter()
        .flat_map(|l| {
            [
                format!("        boolean a = x == {l};\n"),
                format!("        boolean b = {l} != x;\n"),
            ]
        })
        .collect();

    assert_clean(
        "src/Prices.java",
        &format!("class Prices {{\n    void f(double x) {{\n{lines}    }}\n}}\n"),
    );
}

#[test]
fn java_flags_a_negated_or_bracketed_literal_to_three_levels_and_not_a_zero_in_them() {
    let wrap = |c: &str| format!("        boolean b = {c};");
    let head = "class P {\n    void f(double x) {\n";
    let (body, places) =
        one_comparison_per_line(wrap, &wrapped_comparisons("==", "!=", &WRAPPED_FLAGGED));
    assert_findings(
        "src/P.java",
        &format!("{head}{body}    }}\n}}\n"),
        &places.iter().map(|(l, c)| (l + 2, *c)).collect::<Vec<_>>(),
    );

    let (body, _) = one_comparison_per_line(wrap, &wrapped_comparisons("==", "!=", &WRAPPED_ZERO));
    assert_clean("src/P.java", &format!("{head}{body}    }}\n}}\n"));
}

#[test]
fn java_flags_only_equality_and_not_the_other_comparisons_the_library_calls_or_a_nested_literal() {
    let lines: String = [
        "x < 0.1",
        "x <= 0.1",
        "x > 0.1",
        "x >= 0.1",
        "x * 0.5 == y",
        "x == y + 0.1",
        "x == round(0.1)",
        "Double.compare(x, 0.1) == 0",
        "Math.abs(x - 0.1) < 1e-9",
        "x.equals(0.5)",
        "x == y",
    ]
    .iter()
    .map(|body| format!("        boolean b = {body};\n"))
    .collect::<Vec<_>>()
    .concat();

    assert_clean(
        "src/P.java",
        &format!("class P {{\n    void f(double x, double y) {{\n{lines}    }}\n}}\n"),
    );
    assert_clean(
        "src/P.java",
        "class P {\n    boolean f(double x) {\n        // x == 0.1\n        String text = \"x == 0.1\";\n        assertEquals(0.1, x);\n        return x < 0.1;\n    }\n}\n",
    );
}

#[test]
fn csharp_flags_each_spelling_of_a_float_literal_that_is_not_zero_on_either_side_of_either_operator()
 {
    let mut literals: Vec<String> = COMMON_FLAGGED.map(str::to_owned).into();
    literals.extend(
        [
            ".5", "1.5f", "1.5F", "2.5d", "2.5D", "1d", "3F", "1e3d", "1e3f", "1.5e-3F",
        ]
        .map(str::to_owned),
    );
    for operator in ["==", "!="] {
        let comparisons: Vec<String> = literals
            .iter()
            .flat_map(|l| [format!("x {operator} {l}"), format!("{l} {operator} x")])
            .collect();
        let (body, places) =
            one_comparison_per_line(|c| format!("        var b = {c};"), &comparisons);
        assert_findings(
            "src/Prices.cs",
            &format!("class Prices\n{{\n    void F(double x)\n    {{\n{body}    }}\n}}\n"),
            &places.iter().map(|(l, c)| (l + 4, *c)).collect::<Vec<_>>(),
        );
    }
}

#[test]
fn csharp_does_not_flag_any_zero_a_decimal_an_integer_a_character_or_a_named_constant() {
    let mut literals: Vec<String> = COMMON_ZERO.map(str::to_owned).into();
    literals.extend(
        [
            "0_0.0_0",
            "00.00",
            ".0",
            "0f",
            "0F",
            "0d",
            "0D",
            "0.0f",
            "0.0F",
            "0.0d",
            "-0.0",
            "(0.0)",
            "(-0.0)",
            "1.5m",
            "1.5M",
            "0.1m",
            "10m",
            "10M",
            "1e3m",
            "-0.1m",
            "(0.1m)",
            "0x1F",
            "0x1f",
            "10L",
            "1",
            "10",
            "'a'",
            "Half",
            "double.NaN",
            "x.Value()",
        ]
        .map(str::to_owned),
    );
    let lines: String = literals
        .iter()
        .flat_map(|l| {
            [
                format!("        var a = x == {l};\n"),
                format!("        var b = {l} != x;\n"),
            ]
        })
        .collect();

    assert_clean(
        "src/Prices.cs",
        &format!("class Prices\n{{\n    void F(double x)\n    {{\n{lines}    }}\n}}\n"),
    );
}

#[test]
fn csharp_flags_a_negated_or_bracketed_literal_to_three_levels_and_not_a_zero_in_them() {
    let wrap = |c: &str| format!("        var b = {c};");
    let head = "class P\n{\n    void F(double x)\n    {\n";
    let (body, places) =
        one_comparison_per_line(wrap, &wrapped_comparisons("==", "!=", &WRAPPED_FLAGGED));
    assert_findings(
        "src/P.cs",
        &format!("{head}{body}    }}\n}}\n"),
        &places.iter().map(|(l, c)| (l + 4, *c)).collect::<Vec<_>>(),
    );

    let (body, _) = one_comparison_per_line(wrap, &wrapped_comparisons("==", "!=", &WRAPPED_ZERO));
    assert_clean("src/P.cs", &format!("{head}{body}    }}\n}}\n"));
}

#[test]
fn csharp_flags_only_equality_and_not_the_other_comparisons_patterns_or_calls() {
    let lines: String = [
        "x < 0.1",
        "x <= 0.1",
        "x > 0.1",
        "x >= 0.1",
        "x * 0.5 == y",
        "x == y + 0.1",
        "x == Round(0.1)",
        "x.CompareTo(0.1) == 0",
        "Math.Abs(x - 0.1) < 1e-9",
        "x.Equals(0.5)",
        "x is 0.1",
        "x is not 0.1",
        "x == y",
    ]
    .iter()
    .map(|body| format!("        var b = {body};\n"))
    .collect::<Vec<_>>()
    .concat();

    assert_clean(
        "src/P.cs",
        &format!("class P\n{{\n    void F(double x, double y)\n    {{\n{lines}    }}\n}}\n"),
    );
    assert_clean(
        "src/P.cs",
        "class P\n{\n    string F(double x)\n    {\n        // x == 0.1\n        var text = \"x == 0.1\";\n        switch (x)\n        {\n            case 0.1:\n                return text;\n        }\n        return \"\";\n    }\n}\n",
    );
}

#[test]
fn a_csharp_expression_body_and_a_lambda_are_read_as_any_other_comparison() {
    let source = "class P\n{\n    bool F(double x) => x == 0.5;\n    int G(List<double> v) => v.Count(i => i != 0.25);\n}\n";

    assert_findings(
        "src/P.cs",
        source,
        &[place_of(source, "x == 0.5"), place_of(source, "i != 0.25")],
    );
}

#[test]
fn typescript_flags_each_spelling_of_a_float_literal_that_is_not_zero_with_each_of_the_four_operators()
 {
    let mut literals: Vec<String> = COMMON_FLAGGED.map(str::to_owned).into();
    literals.extend(["1.", ".5", "1e+3", "2.5E3", "1E3", "1.5e-3"].map(str::to_owned));
    for path in ["src/prices.ts", "src/prices.tsx"] {
        for operator in ["==", "!=", "===", "!=="] {
            let comparisons: Vec<String> = literals
                .iter()
                .flat_map(|l| [format!("x {operator} {l}"), format!("{l} {operator} x")])
                .collect();
            let (body, places) =
                one_comparison_per_line(|c| format!("  const b = {c};"), &comparisons);
            assert_findings(
                path,
                &format!("export function f(x: number) {{\n{body}}}\n"),
                &shift(&places),
            );
        }
    }
}

#[test]
fn typescript_does_not_flag_any_zero_an_integer_a_hex_binary_or_octal_literal_or_a_bigint() {
    let mut literals: Vec<String> = COMMON_ZERO.map(str::to_owned).into();
    literals.extend(
        [
            "0.", ".0", "-0.0", "(0.0)", "(-0.0)", "0", "1", "3", "10", "1_000", "0xE", "0xe",
            "0x1e3", "0XE", "0b101", "0o17", "10n", "'a'", "HALF", "NaN", "x.value",
        ]
        .map(str::to_owned),
    );
    for path in ["src/prices.ts", "src/prices.tsx"] {
        let lines: String = literals
            .iter()
            .flat_map(|l| {
                ["==", "!=", "===", "!=="].map(|operator| {
                    format!("  const a = x {operator} {l};\n  const b = {l} {operator} x;\n")
                })
            })
            .collect();

        assert_clean(
            path,
            &format!("export function f(x: number) {{\n{lines}}}\n"),
        );
    }
}

#[test]
fn typescript_flags_a_negated_or_bracketed_literal_to_three_levels_and_not_a_zero_in_them() {
    let wrap = |c: &str| format!("  const b = {c};");
    let (body, places) =
        one_comparison_per_line(wrap, &wrapped_comparisons("===", "!==", &WRAPPED_FLAGGED));
    let (zero, _) =
        one_comparison_per_line(wrap, &wrapped_comparisons("===", "!==", &WRAPPED_ZERO));
    for path in ["src/p.ts", "src/p.tsx"] {
        assert_findings(
            path,
            &format!("export function f(x: number) {{\n{body}}}\n"),
            &shift(&places),
        );
        assert_clean(
            path,
            &format!("export function f(x: number) {{\n{zero}}}\n"),
        );
    }
}

#[test]
fn typescript_flags_only_equality_and_not_the_other_comparisons_or_a_literal_in_a_nested_expression()
 {
    let lines: String = [
        "x < 0.1",
        "x <= 0.1",
        "x > 0.1",
        "x >= 0.1",
        "x * 0.5 === y",
        "x === y + 0.1",
        "x === round(0.1)",
        "Object.is(x, 0.5)",
        "Math.abs(x - 0.1) < 1e-9",
        "x === y",
        "x === `${0.1}`",
    ]
    .iter()
    .map(|body| format!("  const b = {body};\n"))
    .collect::<Vec<_>>()
    .concat();
    for path in ["src/p.ts", "src/p.tsx"] {
        assert_clean(
            path,
            &format!("export function f(x: number, y: number) {{\n{lines}}}\n"),
        );
    }
    assert_clean(
        "src/p.ts",
        "export function f(x: number) {\n  // x === 0.1\n  const text = 'x === 0.1';\n  switch (x) {\n    case 0.1:\n      return text;\n  }\n  return x < 0.1;\n}\n",
    );
}

#[test]
fn a_typescript_comparison_in_jsx_is_a_finding_at_the_start_of_the_comparison() {
    let source = "export const Zoom = ({ scale }: { scale: number }) => (\n  <div hidden={scale === 0.5}>{scale !== 1.5 ? 'a' : 'b'}</div>\n);\n";

    assert_findings(
        "src/Zoom.tsx",
        source,
        &[place_of(source, "scale ==="), place_of(source, "scale !==")],
    );
}

#[test]
fn a_javascript_file_and_a_python_file_are_not_read() {
    let repo = Repo::with_rules(C17_REQUIRED);
    repo.track("src/view.js", "export const f = (x) => x === 0.1;\n");
    repo.track("src/view.py", "def f(x):\n    return x == 0.1\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The levels, the trial and the packs (test 7).

/// The note when `reviewed` is 17 and a file in a language of the rule is checked.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 17. On trial, running report-only: no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_17_the_comparison_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(17, "");
    repo.track("src/lib.rs", ONE_COMPARISON);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c17_line("report-only", "src/lib.rs", 2, 5));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_18_the_comparison_is_a_flagged_finding_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(18, "");
    repo.track("src/lib.rs", ONE_COMPARISON);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), c17_line("flagged", "src/lib.rs", 2, 5));
    assert_eq!(notes(&output), "");
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(17, C17_REQUIRED);
    repo.track("src/lib.rs", ONE_COMPARISON);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c17_line("required", "src/lib.rs", 2, 5));
    assert_eq!(notes(&output), "");
}

#[test]
fn a_file_of_each_language_of_the_rule_puts_it_on_trial() {
    for (path, text) in [
        ("src/lib.rs", "pub fn open() {}\n"),
        ("src/Prices.java", "class Prices {}\n"),
        ("src/view.ts", "export const price = 1;\n"),
        ("src/view.tsx", "export const price = 1;\n"),
        ("src/Prices.cs", "class Prices {}\n"),
    ] {
        let repo = Repo::with_core_reviewed(17, "");
        repo.track(path, text);

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stderr(&output));
        // C18 `no-assertion-side-effects` (edition 19) is on trial too, in Java and C# only.
        let expected = if extension_is(path, &["java", "cs"]) {
            TRIAL_NOTE.replace(". See its", ", no-assertion-side-effects. See its")
        } else {
            TRIAL_NOTE.to_owned()
        };
        assert_eq!(notes(&output), expected, "{path}");
    }
}

#[test]
fn a_file_of_another_language_does_not_put_the_rule_on_trial() {
    let repo = Repo::with_core_reviewed(17, "");
    repo.track("src/view.js", "export const price = 1;\n");
    repo.track("src/view.py", "price = 1\n");

    let output = repo.check(&[]);

    assert!(
        !notes(&output).contains("no-float-literal-equality"),
        "{}",
        notes(&output)
    );
}

#[test]
fn proctor_packs_lists_the_rule_on_trial_in_the_core_block_for_a_rust_repository() {
    let repo = Repo::with_core_reviewed(17, "");
    repo.track("src/lib.rs", ONE_COMPARISON);

    let packs = repo.run("packs", &[]);

    assert_eq!(packs.status.code(), Some(0));
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 17; on trial: no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

// The explanation (test 5).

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
fn explain_prints_the_pack_edition_level_and_languages_and_the_zero_rule() {
    let text = explain("no-float-literal-equality");

    assert!(
        text.starts_with(
            "pack: core (edition 18); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-float-literal-equality (C17)\n"),
        "{text}"
    );
    assert!(text.contains("## Why not zero\n"), "{text}");
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_18_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C17 no-float-literal-equality: recommended level flagged, edition 18; languages: Rust, Java, TypeScript, TSX, C#\n"
        ),
        "{text}"
    );
}
