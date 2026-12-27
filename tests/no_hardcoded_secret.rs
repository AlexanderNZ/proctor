//! Black-box tests of C15 `no-hardcoded-secret`, the named form, through `proctor check`,
//! `proctor packs` and `proctor explain` (docs/design/values-and-secrets.md, "S1
//! `no-hardcoded-secret`", and "How we'll know it works", tests 2 to 5 and 7; S1 was the working
//! name of the rule). Each test makes a throwaway git repository, runs the built binary in it, and
//! reads stdout, stderr, the exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern files against the examples
//! (test 1), and `tests/rule_speed.rs` holds the speed guard (test 6). These tests check what a
//! user sees: the places of the findings, the test paths, the trial of a rule that joined `core`
//! at edition 16, and the explanation.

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

const C15_REQUIRED: &str = "no-hardcoded-secret = \"required\"";

/// A repository that has the rule on and the rule of swallowed errors, to see that a rule other
/// than C15 still runs in a test path.
const C15_AND_R1: &str = "no-hardcoded-secret = \"required\"\nno-swallowed-error = \"required\"";

const MESSAGE: &str =
    "this puts a secret in the code, where everyone who can read the code can read it";
const FIX: &str = "read the secret at runtime, from the environment or a secret store";

/// A value that passes every filter of the rule, in no format of a provider.
const VALUE: &str = "aaaa1111bbbb2222";

const BAD_RS: &str = "src/rules/no_hardcoded_secret/examples/rust/bad.rs";
const GOOD_RS: &str = "src/rules/no_hardcoded_secret/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_hardcoded_secret/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_hardcoded_secret/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_hardcoded_secret/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_hardcoded_secret/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_hardcoded_secret/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_hardcoded_secret/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_hardcoded_secret/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_hardcoded_secret/examples/csharp/good.cs";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and the
// column of the last string literal that opens on it, which is the literal that the finding is
// about.
const BAD_RS_PLACES: [(usize, usize); 61] = [
    (7, 27),
    (8, 24),
    (9, 28),
    (10, 25),
    (11, 30),
    (12, 29),
    (13, 28),
    (14, 22),
    (15, 26),
    (16, 27),
    (17, 33),
    (18, 27),
    (19, 30),
    (20, 26),
    (21, 26),
    (24, 28),
    (25, 31),
    (29, 18),
    (30, 27),
    (33, 20),
    (34, 19),
    (35, 33),
    (36, 37),
    (37, 21),
    (42, 19),
    (43, 31),
    (47, 13),
    (48, 23),
    (49, 26),
    (52, 22),
    (53, 17),
    (58, 54),
    (59, 65),
    (60, 74),
    (61, 63),
    (62, 39),
    (67, 32),
    (71, 29),
    (75, 30),
    (80, 20),
    (84, 30),
    (85, 28),
    (86, 28),
    (93, 18),
    (98, 19),
    (99, 19),
    (100, 18),
    (101, 19),
    (102, 21),
    (103, 31),
    (106, 19),
    (107, 28),
    (112, 29),
    (113, 26),
    (114, 26),
    (115, 21),
    (116, 22),
    (117, 26),
    (120, 37),
    (125, 50),
    (130, 33),
];
const BAD_JAVA_PLACES: [(usize, usize); 50] = [
    (6, 51),
    (9, 47),
    (10, 29),
    (11, 40),
    (12, 23),
    (13, 28),
    (14, 27),
    (15, 26),
    (16, 21),
    (17, 24),
    (18, 25),
    (19, 32),
    (20, 26),
    (21, 29),
    (22, 44),
    (23, 24),
    (26, 25),
    (27, 27),
    (32, 20),
    (33, 25),
    (34, 30),
    (35, 26),
    (36, 18),
    (41, 27),
    (42, 25),
    (43, 24),
    (48, 66),
    (49, 38),
    (50, 73),
    (54, 29),
    (57, 21),
    (62, 28),
    (63, 26),
    (64, 26),
    (65, 25),
    (69, 18),
    (70, 18),
    (71, 17),
    (72, 18),
    (73, 20),
    (74, 25),
    (77, 23),
    (82, 28),
    (83, 24),
    (84, 24),
    (85, 20),
    (86, 21),
    (87, 24),
    (90, 41),
    (94, 54),
];
const BAD_TS_PLACES: [(usize, usize); 58] = [
    (7, 20),
    (8, 16),
    (9, 20),
    (10, 16),
    (11, 23),
    (12, 22),
    (13, 29),
    (14, 16),
    (15, 19),
    (16, 20),
    (17, 25),
    (18, 21),
    (19, 23),
    (20, 19),
    (21, 23),
    (25, 14),
    (26, 27),
    (27, 30),
    (30, 35),
    (32, 21),
    (34, 26),
    (38, 25),
    (39, 30),
    (40, 20),
    (41, 24),
    (42, 20),
    (45, 26),
    (46, 18),
    (52, 13),
    (53, 16),
    (54, 22),
    (56, 22),
    (60, 50),
    (61, 47),
    (62, 44),
    (63, 45),
    (64, 48),
    (67, 23),
    (68, 21),
    (69, 21),
    (70, 20),
    (74, 13),
    (75, 13),
    (76, 12),
    (77, 13),
    (78, 15),
    (79, 23),
    (80, 8),
    (81, 36),
    (85, 23),
    (86, 19),
    (87, 19),
    (88, 15),
    (89, 16),
    (90, 19),
    (91, 40),
    (92, 36),
    (95, 57),
];
const BAD_TSX_PLACES: [(usize, usize); 55] = [
    (7, 20),
    (8, 16),
    (9, 20),
    (10, 16),
    (11, 23),
    (12, 22),
    (13, 29),
    (14, 16),
    (15, 19),
    (16, 20),
    (17, 25),
    (18, 21),
    (19, 23),
    (20, 19),
    (21, 23),
    (25, 14),
    (26, 27),
    (27, 30),
    (30, 35),
    (32, 21),
    (34, 26),
    (38, 25),
    (39, 30),
    (40, 20),
    (41, 24),
    (42, 20),
    (45, 26),
    (46, 18),
    (52, 13),
    (53, 16),
    (54, 22),
    (56, 22),
    (60, 50),
    (61, 47),
    (62, 44),
    (63, 45),
    (64, 48),
    (67, 23),
    (68, 21),
    (69, 21),
    (70, 20),
    (76, 20),
    (77, 19),
    (78, 21),
    (79, 23),
    (80, 24),
    (81, 27),
    (87, 13),
    (88, 12),
    (89, 23),
    (90, 15),
    (93, 13),
    (94, 16),
    (95, 35),
    (96, 22),
];
const BAD_CS_PLACES: [(usize, usize); 58] = [
    (6, 39),
    (10, 39),
    (11, 29),
    (12, 42),
    (13, 23),
    (14, 28),
    (15, 27),
    (16, 26),
    (17, 21),
    (18, 24),
    (19, 25),
    (20, 30),
    (21, 26),
    (22, 28),
    (23, 24),
    (26, 42),
    (27, 36),
    (31, 25),
    (32, 21),
    (38, 20),
    (39, 25),
    (40, 30),
    (41, 46),
    (42, 19),
    (46, 49),
    (48, 32),
    (49, 25),
    (50, 19),
    (56, 27),
    (62, 27),
    (63, 25),
    (69, 42),
    (70, 68),
    (71, 57),
    (77, 33),
    (81, 28),
    (82, 26),
    (83, 26),
    (84, 25),
    (88, 18),
    (89, 18),
    (90, 17),
    (91, 18),
    (92, 20),
    (93, 23),
    (94, 18),
    (95, 28),
    (99, 23),
    (104, 28),
    (105, 24),
    (106, 24),
    (107, 20),
    (108, 21),
    (109, 24),
    (110, 29),
    (114, 44),
    (118, 54),
    (121, 24),
];

/// The concise line of C15 at `level`, at `line` and `column` in `path`.
fn c15_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C15[no-hardcoded-secret] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C15 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c15_line(level, path, *line, *column))
        .collect::<Vec<_>>()
        .concat()
}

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

    /// A repository whose `[rules]` table is `rules` and whose `[check]` table is `check`.
    fn with_rules_and_check(rules: &str, check: &str) -> Self {
        Self::with_config(&format!("[rules]\n{rules}\n\n[check]\n{check}\n"))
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

/// Check one file, `path`, with the rule on at `required`, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{source}");
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings(path: &str, source: &str, places: &[(usize, usize)]) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(1),
        "{source}\n{}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        concise_at("required", path, places),
        "{source}"
    );
}

// The examples, through the binary (test 3).

/// A copy of the `bad` example at `path` gives a finding at each of `places`, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str, places: &[(usize, usize)]) {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), concise_at("required", path, places));
}

/// A copy of the `good` example at `path` gives no finding, no note and exit 0.
fn assert_good_copy(example_file: &str, path: &str) {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(path, &example(example_file));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_literal_and_exits_1() {
    assert_bad_copy(BAD_RS, "src/bad.rs", &BAD_RS_PLACES);
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_literal_and_exits_1() {
    assert_bad_copy(
        BAD_JAVA,
        "src/main/java/com/example/Bad.java",
        &BAD_JAVA_PLACES,
    );
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_literal_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/bad.ts", &BAD_TS_PLACES);
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_literal_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/bad.tsx", &BAD_TSX_PLACES);
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_literal_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Billing/Bad.cs", &BAD_CS_PLACES);
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    assert_good_copy(GOOD_RS, "src/good.rs");
    assert_good_copy(GOOD_JAVA, "src/main/java/com/example/Good.java");
    assert_good_copy(GOOD_TS, "src/good.ts");
    assert_good_copy(GOOD_TSX, "src/good.tsx");
    assert_good_copy(GOOD_CS, "src/Billing/Good.cs");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(
        "src/Keys.java",
        &format!("class Keys {{\n    String apiKey = \"{VALUE}\";\n}}\n"),
    );

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains(
            "this puts a secret into the code, where everyone who can read the code can read it"
        ),
        "{text}"
    );
    assert!(
        text.contains(
            "read the secret at runtime, from the environment or the project's secret store, with no value written in the code as a fallback; if this value isn't a secret, such as a placeholder or a key that is public by design, say so in your report"
        ),
        "{text}"
    );
    assert!(text.contains("src/Keys.java:2"), "{text}");
}

#[test]
fn the_log_jsonl_and_sarif_hold_a_hash_of_the_value_and_never_the_value() {
    // On trial, so the finding is report-only and the log holds it.
    let repo = Repo::with_core_reviewed(15, "");
    repo.track(
        "src/lib.rs",
        "const DB_PASSWORD: &str = \"cccc3333dddd4444\";\n",
    );

    let printed = repo.check(&[]);
    let jsonl = repo.check(&["--include-report-only", "--format", "jsonl"]);
    let sarif = repo.check(&["--include-report-only", "--format", "sarif"]);
    let full = repo.check(&["--include-report-only", "--format", "full"]);

    assert_eq!(printed.status.code(), Some(0));
    assert_eq!(stdout(&jsonl).lines().count(), 1, "{}", stdout(&jsonl));
    assert!(
        !stdout(&jsonl).contains("cccc3333dddd4444"),
        "{}",
        stdout(&jsonl)
    );
    assert!(
        !stdout(&sarif).contains("cccc3333dddd4444"),
        "{}",
        stdout(&sarif)
    );
    let logged = repo.logged_findings();
    assert_ne!(logged.len(), 0);
    for finding in &logged {
        assert!(
            !finding.to_string().contains("cccc3333dddd4444"),
            "{finding}"
        );
    }
    // `full` quotes the line, as for every rule, so it shows the value.
    assert!(
        stdout(&full).contains("cccc3333dddd4444"),
        "{}",
        stdout(&full)
    );
}

#[test]
fn the_fingerprint_follows_the_literal_and_not_the_name() {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track("src/a.rs", &format!("const API_KEY: &str = \"{VALUE}\";\n"));
    repo.track(
        "src/b.rs",
        &format!("const API_KEY: &str = \"{VALUE}x\";\n"),
    );

    let output = repo.check(&["--format", "jsonl"]);

    let fingerprints: Vec<String> = stdout(&output)
        .lines()
        .map(|line| {
            let finding: serde_json::Value = serde_json::from_str(line).unwrap();
            finding["fingerprint"].as_str().unwrap().to_owned()
        })
        .collect();
    assert_eq!(fingerprints.len(), 2);
    assert_ne!(fingerprints[0], fingerprints[1]);
    assert!(fingerprints.iter().all(|print| print.len() == 64));
}

#[test]
fn an_allow_on_the_line_above_the_literal_covers_the_finding() {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!(
            "// proctor: allow no-hardcoded-secret: a key that is public by design\nconst API_KEY: &str = \"{VALUE}\";\n"
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_finding_that_starts_on_a_later_line_than_its_name_takes_the_allow_above_the_literal() {
    let source = format!(
        "class A {{\n    String apiKey =\n        // proctor: allow no-hardcoded-secret: a key that is public by design\n        \"{VALUE}\";\n}}\n"
    );

    assert_clean("src/A.java", &source);
}

// Literals that the example files cannot hold, because the marker would end up inside them.

#[test]
fn a_java_text_block_is_a_finding_at_its_opening_quotes() {
    assert_findings(
        "src/Keys.java",
        &format!(
            "class Keys {{\n    String password = \"\"\"\n        {VALUE}\n        \"\"\";\n}}\n"
        ),
        &[(2, 23)],
    );
}

#[test]
fn a_java_text_block_that_holds_a_placeholder_or_a_label_is_not_a_finding() {
    assert_clean(
        "src/Keys.java",
        "class Keys {\n    String password = \"\"\"\n        Password\n        \"\"\";\n    String token = \"\"\"\n        Shown once per session\n        \"\"\";\n}\n",
    );
}

#[test]
fn a_csharp_raw_string_over_several_lines_is_a_finding_at_its_opening_quotes() {
    assert_findings(
        "src/Keys.cs",
        &format!(
            "class Keys\n{{\n    string secret = \"\"\"\n        {VALUE}\n        \"\"\";\n}}\n"
        ),
        &[(3, 21)],
    );
}

#[test]
fn a_csharp_raw_string_over_several_lines_that_holds_a_placeholder_is_not_a_finding() {
    assert_clean(
        "src/Keys.cs",
        "class Keys\n{\n    string secret = \"\"\"\n        Password\n        \"\"\";\n}\n",
    );
}

#[test]
fn a_typescript_template_with_a_substitution_is_not_a_literal_and_one_without_is() {
    assert_findings(
        "src/keys.ts",
        &format!(
            "const prefix = \"p\";\nconst apiKey = `{VALUE}`;\nconst token = `${{prefix}}-{VALUE}`;\n"
        ),
        &[(2, 16)],
    );
}

#[test]
fn a_string_with_an_escape_in_it_is_read_as_text() {
    // `\"` stays in the value: it is no placeholder, so the value is a finding.
    assert_findings(
        "src/Keys.java",
        &format!("class Keys {{\n    String password = \"{VALUE}\\\"x\";\n}}\n"),
        &[(2, 23)],
    );
}

// The private key form and the header form: the literals that the example files cannot hold
// because their line breaks are real ones, and the edges of both forms.

#[test]
fn a_pem_private_key_over_several_lines_is_a_finding_at_its_opening_quotes() {
    // Java text block, under no name that says secret.
    assert_findings(
        "src/Keys.java",
        "class Keys {\n    String pem = \"\"\"\n        -----BEGIN PRIVATE KEY-----\n        aaaa1111bbbb2222\n        -----END PRIVATE KEY-----\n        \"\"\";\n}\n",
        &[(2, 18)],
    );
    // C# raw string and verbatim string.
    assert_findings(
        "src/Keys.cs",
        "class Keys\n{\n    string raw = \"\"\"\n        -----BEGIN PRIVATE KEY-----\n        aaaa1111bbbb2222\n        -----END PRIVATE KEY-----\n        \"\"\";\n    string verbatim = @\"-----BEGIN RSA PRIVATE KEY-----\naaaa1111bbbb2222\n-----END RSA PRIVATE KEY-----\";\n}\n",
        &[(3, 18), (8, 23)],
    );
    // TypeScript template with no substitution, and a string with a continued line.
    assert_findings(
        "src/keys.ts",
        "const pem = `\n-----BEGIN EC PRIVATE KEY-----\naaaa1111bbbb2222\n-----END EC PRIVATE KEY-----\n`;\n",
        &[(1, 13)],
    );
    // Rust string and raw string over several lines.
    assert_findings(
        "src/lib.rs",
        "const PEM: &str = \"-----BEGIN PRIVATE KEY-----\naaaa1111bbbb2222\n-----END PRIVATE KEY-----\n\";\nconst RAW: &str = r#\"-----BEGIN OPENSSH PRIVATE KEY-----\naaaa1111bbbb2222\n-----END OPENSSH PRIVATE KEY-----\"#;\n",
        &[(1, 19), (5, 19)],
    );
}

#[test]
fn a_pem_private_key_with_windows_line_breaks_or_an_encrypted_key_with_headers_is_a_finding() {
    assert_findings(
        "src/keys.ts",
        "const pem = `-----BEGIN PRIVATE KEY-----\r\naaaa1111bbbb2222\r\n-----END PRIVATE KEY-----\r\n`;\n",
        &[(1, 13)],
    );
    assert_findings(
        "src/Keys.java",
        "class Keys {\n    String pem = \"-----BEGIN ENCRYPTED PRIVATE KEY-----\\nProc-Type: 4,ENCRYPTED\\n\\naaaa1111bbbb2222\\n-----END ENCRYPTED PRIVATE KEY-----\";\n}\n",
        &[(2, 18)],
    );
}

#[test]
fn a_pem_header_with_no_line_of_key_or_no_footer_or_a_footer_of_another_kind_is_not_a_finding() {
    for (path, source) in [
        // The header and the footer, and nothing between: a real break, an escaped one, two of them.
        (
            "src/Keys.java",
            "class Keys {\n    String a = \"\"\"\n        -----BEGIN PRIVATE KEY-----\n        -----END PRIVATE KEY-----\n        \"\"\";\n}\n",
        ),
        (
            "src/Keys.java",
            "class Keys {\n    String a = \"-----BEGIN PRIVATE KEY-----\\n-----END PRIVATE KEY-----\\n\";\n    String b = \"-----BEGIN PRIVATE KEY-----\\n\\n-----END PRIVATE KEY-----\\n\";\n}\n",
        ),
        // The header and a line of key, and no footer.
        (
            "src/keys.ts",
            "const a = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n\";\n",
        ),
        // A key of another kind, and a footer of another kind.
        (
            "src/Keys.cs",
            "class Keys\n{\n    string a = \"-----BEGIN PUBLIC KEY-----\\naaaa1111bbbb2222\\n-----END PUBLIC KEY-----\\n\";\n    string b = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PUBLIC KEY-----\\n\";\n    string c = \"-----BEGIN CERTIFICATE-----\\naaaa1111bbbb2222\\n-----END CERTIFICATE-----\\n\";\n}\n",
        ),
        // The header, then a line of key on the same line: it is not a line.
        (
            "src/lib.rs",
            "const A: &str = \"-----BEGIN PRIVATE KEY----- aaaa1111bbbb2222 -----END PRIVATE KEY-----\";\n",
        ),
        // A template with a substitution is not a literal.
        (
            "src/keys.ts",
            "const a = `-----BEGIN PRIVATE KEY-----\\n${body}\\n-----END PRIVATE KEY-----\\n`;\n",
        ),
    ] {
        assert_clean(path, source);
    }
}

#[test]
fn a_header_value_is_a_finding_at_the_edge_of_sixteen_characters_and_a_letter_and_a_digit() {
    // 16 characters of credential, with a letter and a digit: a finding. In each language.
    assert_findings(
        "src/Keys.java",
        "class Keys {\n    String a = \"Bearer aaaaaaaaaaaaaaa1\";\n    String b = \"Basic 1aaaaaaaaaaaaaaa\";\n}\n",
        &[(2, 16), (3, 16)],
    );
    assert_findings(
        "src/lib.rs",
        "const A: &str = r#\"bearer aaaaaaaaaaaaaaa1\"#;\n",
        &[(1, 17)],
    );
    // 15 characters, or no digit, or no letter, or one more word: not a finding.
    for source in [
        "const a = \"Bearer aaaaaaaaaaaaaa1\";\n",
        "const a = \"Bearer aaaaaaaaaaaaaaaa\";\n",
        "const a = \"Bearer 1111111111111111\";\n",
        "const a = \"Bearer aaaaaaaaaaaaaaa1 more\";\n",
        "const a = \"Bearer  aaaaaaaaaaaaaaa1\";\n",
        "const a = \"Bearer aaaaaaaaaaaaaaa1:\";\n",
        "const a = \"A Bearer aaaaaaaaaaaaaaa1\";\n",
        "const a = \"Bearer \";\n",
    ] {
        assert_clean("src/keys.ts", source);
    }
}

#[test]
fn a_header_credential_with_a_word_that_says_it_is_not_real_is_not_a_finding_in_each_language() {
    assert_clean(
        "src/Keys.java",
        "class Keys {\n    String a = \"Bearer test-aaaa1111bbbb2222\";\n    String b = \"Bearer aaaa1111-example-bbbb2222\";\n}\n",
    );
    assert_clean(
        "src/lib.rs",
        "const A: &str = \"Bearer your-aaaa1111bbbb2222\";\nconst B: &str = \"Bearer aaaa1111_changeme_2222\";\n",
    );
}

#[test]
fn a_header_value_that_documents_an_example_is_not_a_finding_and_another_key_is() {
    let value = "Bearer aaaa1111bbbb2222";
    assert_clean(
        "src/Keys.java",
        &format!(
            "class Keys {{\n    @Parameter(name = \"Authorization\", example = \"{value}\")\n    void a() {{}}\n    @Parameter(examples = {{\"{value}\"}})\n    void b() {{}}\n}}\n"
        ),
    );
    assert_findings(
        "src/Keys.java",
        &format!(
            "class Keys {{\n    @Parameter(name = \"Authorization\", description = \"{value}\")\n    void a() {{}}\n}}\n"
        ),
        &[(2, 54)],
    );
    assert_clean(
        "src/keys.ts",
        &format!(
            "const a = {{ example: \"{value}\" }};\nconst b = {{ 'examples': ['{value}'] }};\n@ApiHeader({{ example: '{value}' }})\nclass C {{}}\n"
        ),
    );
    assert_clean(
        "src/Keys.cs",
        &format!(
            "class Keys\n{{\n    [Parameter(Example = \"{value}\")]\n    void A()\n    {{\n        Describe(example: \"{value}\");\n        var o = new Options {{ Examples = \"{value}\" }};\n    }}\n}}\n"
        ),
    );
    assert_clean(
        "src/lib.rs",
        &format!(
            "fn a() -> Header {{\n    Header {{ example: \"{value}\" }}\n}}\n#[param(example = \"{value}\")]\nfn b() {{}}\n"
        ),
    );
    assert_findings(
        "src/lib.rs",
        &format!("fn a() -> Header {{\n    Header {{ sample_text: \"{value}\" }}\n}}\n"),
        &[(2, 27)],
    );
}

#[test]
fn a_pem_or_a_header_in_a_rust_test_item_is_skipped_and_one_behind_not_test_is_not() {
    let pem = "\"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\"";
    assert_clean(
        "src/lib.rs",
        &format!(
            "#[cfg(test)]\nmod tests {{\n    const A: &str = {pem};\n    const B: &str = \"Bearer aaaa1111bbbb2222\";\n}}\n"
        ),
    );
    assert_findings(
        "src/lib.rs",
        &format!("#[cfg(not(test))]\nconst A: &str = {pem};\n"),
        &[(2, 17)],
    );
}

#[test]
fn an_allow_on_the_line_above_a_pem_or_a_header_covers_the_finding() {
    assert_clean(
        "src/keys.ts",
        "// proctor: allow no-hardcoded-secret: a key of a test account that expires\nconst pem = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\";\n// proctor: allow no-hardcoded-secret: a documented sample\nconst header = \"Bearer aaaa1111bbbb2222\";\n",
    );
}

#[test]
fn the_log_jsonl_and_sarif_hold_a_hash_of_a_pem_or_a_header_and_never_the_value() {
    let repo = Repo::with_core_reviewed(15, "");
    repo.track(
        "src/lib.rs",
        "const PEM: &str = \"-----BEGIN PRIVATE KEY-----\\ncccc3333dddd4444\\n-----END PRIVATE KEY-----\\n\";\nconst HEADER: &str = \"Bearer cccc3333dddd4444\";\n",
    );

    let jsonl = repo.check(&["--include-report-only", "--format", "jsonl"]);
    let sarif = repo.check(&["--include-report-only", "--format", "sarif"]);

    assert_eq!(stdout(&jsonl).lines().count(), 2, "{}", stdout(&jsonl));
    for output in [stdout(&jsonl), stdout(&sarif)] {
        assert!(!output.contains("cccc3333dddd4444"), "{output}");
    }
    let logged = repo.logged_findings();
    // Two findings in each of the two runs.
    assert_eq!(logged.len(), 4);
    for finding in &logged {
        assert!(
            !finding.to_string().contains("cccc3333dddd4444"),
            "{finding}"
        );
    }
}

// The test paths (test 4).

const RUST_SOURCE: &str = "const API_KEY: &str = \"aaaa1111bbbb2222\";\n\nfn drop_it(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n";
const JAVA_SOURCE: &str = "class Keys {\n    String apiKey = \"aaaa1111bbbb2222\";\n\n    void run() {\n        try {\n            work();\n        } catch (Exception e) {\n        }\n    }\n}\n";
const TS_SOURCE: &str = "export const apiKey = \"aaaa1111bbbb2222\";\n\nexport function run() {\n    try {\n        work();\n    } catch (e) {}\n}\n";
const CS_SOURCE: &str = "class Keys\n{\n    string apiKey = \"aaaa1111bbbb2222\";\n\n    void Run()\n    {\n        try { Work(); }\n        catch (Exception e) { }\n    }\n}\n";

/// The source for a path, from its extension.
fn source_of(path: &str) -> &'static str {
    match path.rsplit_once('.').unwrap().1 {
        "rs" => RUST_SOURCE,
        "java" => JAVA_SOURCE,
        "ts" | "tsx" => TS_SOURCE,
        "cs" => CS_SOURCE,
        other => unreachable!("no source for {other}"),
    }
}

/// The paths of the findings of rule `code` in a concise output, in order.
fn paths_of(code: &str, output: &str) -> Vec<String> {
    output
        .lines()
        .filter(|line| line.contains(&format!(" {code}[")))
        .map(|line| line.split(':').next().unwrap().to_owned())
        .collect()
}

/// One path of each kind in the default list of test paths (docs/design/values-and-secrets.md,
/// "The default list").
const TEST_PATHS: [&str; 34] = [
    "src/test/java/com/example/KeysTest.java",
    "src/testFixtures/java/com/example/Keys.java",
    "src/integrationTest/java/com/example/Keys.java",
    "src/it/java/com/example/Keys.java",
    "test/Keys.ts",
    "tests/keys.rs",
    "app/Test/Keys.cs",
    "lib/Tests/Keys.cs",
    "src/__tests__/keys.ts",
    "src/__mocks__/keys.ts",
    "mocks/handlers.ts",
    "e2e/login.ts",
    "fixtures/keys.ts",
    "src/__fixtures__/keys.ts",
    "testdata/keys.ts",
    "src/test-utils/keys.ts",
    "src/keys.test.ts",
    "src/keys.spec.ts",
    "src/keys.mock.ts",
    "src/keys.fixture.ts",
    "src/Button.stories.tsx",
    "Shop.UnitTests/Keys.cs",
    "Shop.IntegrationTests/Keys.cs",
    "Shop.Tests/Keys.cs",
    "Shop.Test/Keys.cs",
    "src/tests.rs",
    "src/test.rs",
    "src/keys_test.rs",
    "src/keys_tests.rs",
    "web/e2e/login.ts",
    "services/orders/src/test/java/OrdersTest.java",
    "src/deep/tests/keys.rs",
    "src/deep/Shop.Tests/Keys.cs",
    "src/Button.stories.ts",
];

/// Paths that no glob of the default list may meet: a production name that holds a test word.
const PRODUCTION_PATHS: [&str; 10] = [
    "src/main/java/com/example/billing/Credit.java",
    "src/main/java/com/example/Contest.java",
    "src/main/java/com/example/Latest.java",
    "src/main/java/com/example/billing/PaymentIT.java",
    "src/latest/keys.ts",
    "Contests/Keys.cs",
    "src/Shop/Keys.cs",
    "src/keys.rs",
    "src/contest.rs",
    "src/testing/keys.ts",
];

#[test]
fn a_file_under_a_path_of_each_kind_of_the_default_list_gets_no_c15_finding_and_still_gets_the_others()
 {
    let repo = Repo::with_rules(C15_AND_R1);
    for path in TEST_PATHS {
        repo.track(path, source_of(path));
    }

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(paths_of("C15", &stdout(&output)), Vec::<String>::new());
    let mut with_r1 = paths_of("R1", &stdout(&output));
    with_r1.sort();
    let mut expected: Vec<String> = TEST_PATHS.iter().map(|path| (*path).to_owned()).collect();
    expected.sort();
    assert_eq!(with_r1, expected);
}

#[test]
fn a_file_under_src_main_or_at_a_name_that_no_test_glob_may_meet_gets_every_c15_finding() {
    let repo = Repo::with_rules(C15_REQUIRED);
    for path in PRODUCTION_PATHS {
        repo.track(path, source_of_secret_only(path));
    }

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let mut found = paths_of("C15", &stdout(&output));
    found.sort();
    let mut expected: Vec<String> = PRODUCTION_PATHS
        .iter()
        .map(|path| (*path).to_owned())
        .collect();
    expected.sort();
    assert_eq!(found, expected);
}

/// The source of a path with the secret only.
fn source_of_secret_only(path: &str) -> &'static str {
    match path.rsplit_once('.').unwrap().1 {
        "rs" => "const API_KEY: &str = \"aaaa1111bbbb2222\";\n",
        "java" => "class Keys {\n    String apiKey = \"aaaa1111bbbb2222\";\n}\n",
        "ts" | "tsx" => "export const apiKey = \"aaaa1111bbbb2222\";\n",
        "cs" => "class Keys\n{\n    string apiKey = \"aaaa1111bbbb2222\";\n}\n",
        other => unreachable!("no source for {other}"),
    }
}

#[test]
fn the_same_bad_example_copied_under_a_test_path_gives_no_finding_and_under_src_main_gives_all() {
    let skipped = Repo::with_rules(C15_REQUIRED);
    skipped.track("src/test/java/com/example/Bad.java", &example(BAD_JAVA));
    let kept = Repo::with_rules(C15_REQUIRED);
    kept.track("src/main/java/com/example/Bad.java", &example(BAD_JAVA));

    let skipped_output = skipped.check(&[]);
    let kept_output = kept.check(&[]);

    assert_eq!(skipped_output.status.code(), Some(0));
    assert_eq!(stdout(&skipped_output), "");
    assert_eq!(kept_output.status.code(), Some(1));
    assert_eq!(
        stdout(&kept_output),
        concise_at(
            "required",
            "src/main/java/com/example/Bad.java",
            &BAD_JAVA_PLACES
        )
    );
}

#[test]
fn check_test_paths_adds_a_glob_and_the_default_list_stays() {
    let repo = Repo::with_rules_and_check(C15_REQUIRED, "test-paths = [\"spec/**\"]");
    repo.track("spec/keys.rs", RUST_SOURCE);
    repo.track("src/test/Keys.java", JAVA_SOURCE);
    repo.track("src/keys.rs", RUST_SOURCE);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(paths_of("C15", &stdout(&output)), ["src/keys.rs"]);
}

#[test]
fn check_drop_test_paths_takes_a_glob_of_the_default_list_away() {
    let repo = Repo::with_rules_and_check(C15_REQUIRED, "drop-test-paths = [\"**/fixtures/**\"]");
    repo.track("fixtures/keys.rs", RUST_SOURCE);
    repo.track("src/test/Keys.java", JAVA_SOURCE);
    repo.track("e2e/keys.ts", TS_SOURCE);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(paths_of("C15", &stdout(&output)), ["fixtures/keys.rs"]);
}

#[test]
fn empty_lists_of_test_paths_change_nothing() {
    let with_lists =
        Repo::with_rules_and_check(C15_REQUIRED, "test-paths = []\ndrop-test-paths = []");
    let without = Repo::with_rules(C15_REQUIRED);
    for repo in [&with_lists, &without] {
        repo.track("tests/keys.rs", RUST_SOURCE);
        repo.track("src/keys.rs", RUST_SOURCE);
    }

    let with_output = with_lists.check(&["--format", "concise"]);
    let without_output = without.check(&["--format", "concise"]);

    assert_eq!(with_output.status.code(), Some(1));
    assert_eq!(paths_of("C15", &stdout(&with_output)), ["src/keys.rs"]);
    assert_eq!(stdout(&with_output), stdout(&without_output));
}

#[test]
fn a_glob_of_drop_test_paths_that_the_default_list_lacks_stops_the_run_with_exit_2_and_names_the_key()
 {
    let repo = Repo::with_rules_and_check(C15_REQUIRED, "drop-test-paths = [\"**/fixture/**\"]");
    repo.track("src/keys.rs", RUST_SOURCE);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("check.drop-test-paths"),
        "{}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "");
}

#[test]
fn a_bad_glob_in_test_paths_stops_the_run_with_exit_2_and_names_the_key() {
    let repo = Repo::with_rules_and_check(C15_REQUIRED, "test-paths = [\"[\"]");
    repo.track("src/keys.rs", RUST_SOURCE);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        stderr(&output).contains("check.test-paths"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn an_allow_for_c15_in_a_skipped_file_suppresses_nothing_and_is_an_a3_finding() {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(
        "tests/keys.rs",
        &format!(
            "// proctor: allow no-hardcoded-secret: a key that is public by design\nconst API_KEY: &str = \"{VALUE}\";\n"
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        "tests/keys.rs:1:1: required A3[allow-suppresses-nothing] this `proctor: allow` comment covers no finding of the rule it names; fix: remove the comment, or put it on the line before the finding or at the end of the line where the finding starts\n"
    );
}

// The Rust test attributes (the examples hold the full list; these are the ones that the path
// does not cover, through the binary).

#[test]
fn rust_code_behind_a_test_attribute_is_skipped_and_code_behind_not_test_is_not() {
    assert_findings(
        "src/lib.rs",
        &format!(
            "#[cfg(test)]\n#[allow(dead_code)]\nmod tests {{\n    const API_KEY: &str = \"{VALUE}\";\n}}\n\n#[cfg(not(test))]\nconst TOKEN: &str = \"{VALUE}\";\n"
        ),
        &[(8, 21)],
    );
}

// The levels, the trial and the packs (test 7).

#[test]
fn with_core_reviewed_at_15_a_rust_file_puts_the_rule_on_trial_and_the_note_names_it() {
    let repo = Repo::with_core_reviewed(15, "");
    repo.track(
        "src/lib.rs",
        &format!("const API_KEY: &str = \"{VALUE}\";\n"),
    );

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c15_line("report-only", "src/lib.rs", 1, 23));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

/// The note when `reviewed` is `reviewed`, which is past the edition of C15, and a Rust file is
/// checked: C17 `no-float-literal-equality` (edition 18) is on trial alone.
fn later_rule_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

/// The note when `reviewed` is 15 and a file in any language of the rule is checked.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 15. On trial, running report-only: no-hardcoded-secret, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn a_file_of_each_language_of_the_rule_puts_it_on_trial() {
    for (path, text) in [
        ("src/lib.rs", "fn f() {}\n"),
        ("src/Order.java", "class Order {}\n"),
        ("src/view.ts", "export const order = 1;\n"),
        ("src/view.tsx", "export const order = 1;\n"),
        ("src/Order.cs", "class Order {}\n"),
    ] {
        let repo = Repo::with_core_reviewed(15, "");
        repo.track(path, text);

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stderr(&output));
        // C16 `no-return-null-collection` (edition 17) is on trial too in each language but Rust.
        let expected = if extension_is(path, &["rs"]) {
            TRIAL_NOTE.to_owned()
        } else {
            let with_c16 = TRIAL_NOTE.replace(
                ", no-float-literal-equality. See its",
                ", no-return-null-collection, no-float-literal-equality. See its",
            );
            // C18 `no-assertion-side-effects` (edition 19) is on trial in Java and C# only.
            if extension_is(path, &["java", "cs"]) {
                with_c16.replace(". See its", ", no-assertion-side-effects. See its")
            } else {
                with_c16
            }
        };
        assert_eq!(notes(&output), expected, "{path}");
    }
}

#[test]
fn with_core_reviewed_at_16_the_secret_is_a_required_finding_and_the_note_names_only_the_later_rule()
 {
    let repo = Repo::with_core_reviewed(16, "");
    repo.track(
        "src/lib.rs",
        &format!("const API_KEY: &str = \"{VALUE}\";\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), c15_line("required", "src/lib.rs", 1, 23));
    assert_eq!(notes(&output), later_rule_note(16));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(15, C15_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("const API_KEY: &str = \"{VALUE}\";\n"),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c15_line("required", "src/lib.rs", 1, 23));
    assert_eq!(notes(&output), later_rule_note(15));
}

#[test]
fn a_repository_with_no_file_in_a_language_of_the_rule_has_no_note() {
    let repo = Repo::with_core_reviewed(15, "");
    repo.track("scripts/build.py", "password = \"aaaa1111bbbb2222\"\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(notes(&output), "");
}

#[test]
fn proctor_packs_lists_the_rule_on_trial_when_a_file_of_its_languages_is_there() {
    let repo = Repo::with_core_reviewed(15, "");
    repo.track("src/lib.rs", "fn f() {}\n");

    let packs = repo.run("packs", &[]);

    assert!(
        stdout(&packs)
            .contains("  here: on, level required, reviewed 15; on trial: no-hardcoded-secret, no-float-literal-equality\n"),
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
fn explain_prints_the_pack_line_the_skips_test_code_line_and_the_explanation() {
    let text = explain("no-hardcoded-secret");

    let lines: Vec<&str> = text.lines().take(4).collect();
    assert_eq!(
        lines[0],
        "pack: core (edition 16); recommended level: required; languages: Rust, Java, TypeScript, TSX, C#"
    );
    assert!(
        lines[1].starts_with(
            "skips test code: the default test paths, with check.test-paths added and check.drop-test-paths taken away; by default **/test/**, **/tests/**,"
        ),
        "{}",
        lines[1]
    );
    assert!(lines[1].ends_with("**/*.stories.*"), "{}", lines[1]);
    assert_eq!(lines[2], "");
    assert_eq!(lines[3], "# no-hardcoded-secret (C15)");
}

#[test]
fn explain_core_lists_the_rule_at_edition_16_with_all_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C15 no-hardcoded-secret: recommended level required, edition 16; languages: Rust, Java, TypeScript, TSX, C#\n"
        ),
        "{text}"
    );
}

#[test]
fn the_sarif_help_of_the_rule_holds_the_skips_test_code_line() {
    let repo = Repo::with_rules(C15_REQUIRED);
    repo.track(
        "src/lib.rs",
        &format!("const API_KEY: &str = \"{VALUE}\";\n"),
    );

    let output = repo.check(&["--format", "sarif"]);

    let sarif: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let rules = sarif["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let rule = rules
        .iter()
        .find(|rule| rule["id"] == "no-hardcoded-secret")
        .unwrap();
    let help = rule["help"]["text"].as_str().unwrap();
    assert!(
        help.contains("skips test code: the default test paths"),
        "{help}"
    );
}
