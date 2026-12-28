//! Black-box tests of X1 `no-long-parameter-list` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/size-limits.md, "How we'll know it works"). Each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout, stderr and the exit
//! code.
//!
//! The example test (`tests/rule_examples.rs`) runs the count on the examples (tests 1 to 3), and
//! `tests/rule_speed.rs` holds the speed guard (test 10). These tests check what a user sees: the
//! examples through the binary, the place of a finding, the words with the count and the limit,
//! `allow`, the fingerprint, the pack and the explanation.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;

const SLUG: &str = "no-long-parameter-list";

/// X1 at `required`, so a finding exits 1.
const X1_REQUIRED: &str = "[rules]\nno-long-parameter-list = \"required\"\n";

/// A Rust function with eight parameters, one past the default of seven: one finding, at the
/// name, line 1, column 4.
const RUST_EIGHT: &str =
    "fn ship(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32) {}\n";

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

#[test]
fn a_rust_function_with_eight_parameters_is_a_finding_at_its_name_with_the_count_and_the_limit() {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track("src/lib.rs", RUST_EIGHT);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "src/lib.rs:1:4: required X1[{SLUG}] this function takes 8 parameters, past the limit of 7; fix: group the parameters that travel together into one type, or split the function\n"
        )
    );
}

const MESSAGE_START: &str = "this function takes ";
const FIX: &str = "group the parameters that travel together into one type, or split the function";

const BAD_RUST: &str = "src/rules/no_long_parameter_list/examples/rust/bad.rs";
const GOOD_RUST: &str = "src/rules/no_long_parameter_list/examples/rust/good.rs";
const BAD_JAVA: &str = "src/rules/no_long_parameter_list/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_long_parameter_list/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_long_parameter_list/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_long_parameter_list/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_long_parameter_list/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_long_parameter_list/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_long_parameter_list/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_long_parameter_list/examples/csharp/good.cs";

fn example(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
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

/// The `(line, column, count)` of each finding of a `check` of `source` at `path` with X1 on,
/// from the `concise` lines.
fn findings_of(path: &str, source: &str) -> Vec<(usize, usize, u32)> {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track(path, source);

    let output = repo.check(&["--format", "concise"]);

    stdout(&output)
        .lines()
        .map(|line| {
            let mut parts = line.splitn(4, ':');
            let _path = parts.next().unwrap();
            let line_number = parts.next().unwrap().parse().unwrap();
            let column = parts.next().unwrap().parse().unwrap();
            let rest = parts.next().unwrap();
            let count = rest
                .split_once(MESSAGE_START)
                .unwrap()
                .1
                .split_once(' ')
                .unwrap()
                .0
                .parse()
                .unwrap();
            (line_number, column, count)
        })
        .collect()
}

// The examples through the binary (tests 1 to 3).

/// A copy of the `bad` example at `path` gives a finding at the line of each marker, each with
/// the words of the rule, the limit of 7 and a count above it, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str) {
    let source = example(example_file);
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track(path, &source);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let found: Vec<usize> = stdout(&output)
        .lines()
        .map(|line| line.split(':').nth(1).unwrap().parse().unwrap())
        .collect();
    assert_eq!(found, marked_lines(&source), "{}", stdout(&output));
    for line in stdout(&output).lines() {
        // A line without the head gives empty words, and the assertion below fails on it.
        let (_, words) = line
            .split_once(&format!(": required X1[{SLUG}] {MESSAGE_START}"))
            .unwrap_or_default();
        assert!(
            words.ends_with(&format!(" parameters, past the limit of 7; fix: {FIX}")),
            "{line}"
        );
    }
}

#[test]
fn a_copy_of_the_rust_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_RUST, "src/hotel.rs");
}

#[test]
fn a_copy_of_the_java_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_JAVA, "src/Hotel.java");
}

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TS, "src/hotel.ts");
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/hotel.tsx");
}

#[test]
fn a_copy_of_the_csharp_bad_example_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/Hotel.cs");
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_and_exits_0() {
    for (example_file, path) in [
        (GOOD_RUST, "src/hotel.rs"),
        (GOOD_JAVA, "src/Hotel.java"),
        (GOOD_TS, "src/hotel.ts"),
        (GOOD_TSX, "src/hotel.tsx"),
        (GOOD_CS, "src/Hotel.cs"),
    ] {
        let repo = Repo::with_config(X1_REQUIRED);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
    }
}

// The count and the place of a finding ("What one parameter is", "Where a finding is").

#[test]
fn the_count_in_the_words_is_the_number_of_parameters_without_the_receiver() {
    let nine = "fn ship(&self, a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8, i: u8) {}\n";
    let pinned = "fn ship(self: Pin<&mut Self>, a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}\n";

    assert_eq!(findings_of("src/a.rs", nine), [(1, 4, 9)]);
    assert_eq!(findings_of("src/a.rs", pinned), [(1, 4, 8)]);
}

#[test]
fn a_java_method_with_an_annotation_other_than_override_is_counted() {
    let deprecated = "class Hotel {\n    @Deprecated\n    void ship(int a, int b, int c, int d, int e, int f, int g, int h) {}\n}\n";
    let overriding = deprecated.replace("@Deprecated", "@Override");

    assert_eq!(findings_of("src/Hotel.java", deprecated), [(3, 10, 8)]);
    assert_eq!(findings_of("src/Hotel.java", &overriding), []);
}

#[test]
fn a_finding_starts_at_the_name_of_the_function_the_class_or_the_variable() {
    // Java: a constructor starts at the class's name.
    let java = "class Hotel {\n    public Hotel(int a, int b, int c, int d, int e, int f, int g, int h) {}\n}\n";
    assert_eq!(findings_of("src/Hotel.java", java), [(2, 12, 8)]);
    // C#: a primary constructor starts at the class's name, and a lambda at its variable.
    let csharp = "public class Desk(int a, int b, int c, int d, int e, int f, int g, int h)\n{\n    void Run()\n    {\n        var total = (int a, int b, int c, int d, int e, int f, int g, int h) => a;\n    }\n}\n";
    assert_eq!(findings_of("src/Desk.cs", csharp), [(1, 14, 8), (5, 13, 8)]);
    // TypeScript and TSX: a constructor starts at the word `constructor`, and a field's arrow
    // function at the field.
    let ts = "class Hotel {\n  constructor(a: A, b: B, c: C, d: D, e: E, f: F, g: G, h: H) {}\n  total = (a, b, c, d, e, f, g, h) => a;\n}\n";
    assert_eq!(findings_of("src/hotel.ts", ts), [(2, 3, 8), (3, 3, 8)]);
    assert_eq!(findings_of("src/hotel.tsx", ts), [(2, 3, 8), (3, 3, 8)]);
    // Rust: a closure in a `let` starts at the name it is bound to.
    let rust = "fn outer() {\n    let total = |a, b, c, d, e, f, g, h| a;\n}\n";
    assert_eq!(findings_of("src/a.rs", rust), [(2, 9, 8)]);
}

// The level and the pack.

#[test]
fn the_complexity_pack_at_edition_2_runs_the_rule_at_flagged_so_a_finding_fails_only_under_strict()
{
    let repo = Repo::with_config("[packs]\ncomplexity = { level = \"required\", reviewed = 2 }\n");
    repo.track("src/lib.rs", RUST_EIGHT);

    let plain = repo.check(&["--format", "concise"]);
    let strict = repo.check(&["--format", "concise", "--strict"]);

    // The pack's level is a ceiling: the rule's recommended level, `flagged`, applies.
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(
        stdout(&plain),
        format!(
            "src/lib.rs:1:4: flagged X1[{SLUG}] this function takes 8 parameters, past the limit of 7; fix: {FIX}\n"
        )
    );
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
    // A repository that reviewed edition 2 has nothing on trial, so no note.
    assert!(!stderr(&plain).contains("on trial"), "{}", stderr(&plain));
}

#[test]
fn the_rule_is_off_until_the_repository_switches_the_pack_on_or_names_the_rule() {
    let repo = Repo::with_config("[packs]\ncore = { level = \"required\", reviewed = 1 }\n");
    repo.track("src/lib.rs", RUST_EIGHT);

    let output = repo.check(&["--format", "concise"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// `allow`.

#[test]
fn an_allow_on_the_line_before_the_name_covers_the_finding_and_one_for_another_rule_does_not() {
    let allowed = format!(
        "// proctor: allow no-long-parameter-list: the parser must not depend on the request type\n{RUST_EIGHT}"
    );
    let other = allowed.replace("allow no-long-parameter-list", "allow no-catch-all");

    let covered = Repo::with_config(X1_REQUIRED);
    covered.track("src/lib.rs", &allowed);
    let kept = Repo::with_config(X1_REQUIRED);
    kept.track("src/lib.rs", &other);

    let covered = covered.check(&["--format", "concise"]);
    let kept = kept.check(&["--format", "concise"]);

    assert_eq!(covered.status.code(), Some(0), "{}", stderr(&covered));
    assert_eq!(stdout(&covered), "");
    assert_eq!(kept.status.code(), Some(1), "{}", stderr(&kept));
    assert!(
        stdout(&kept).contains(&format!("src/lib.rs:2:4: required X1[{SLUG}]")),
        "{}",
        stdout(&kept)
    );
}

// The agent format (test 9).

#[test]
fn the_agent_format_gives_the_agent_words_with_the_count_and_the_limit_and_never_names_where_the_limit_is_set()
 {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track("src/lib.rs", RUST_EIGHT);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let text = stdout(&output);
    assert_eq!(
        text,
        format!(
            "X1 {SLUG} (required) at src/lib.rs:1:4\nfact: this function takes 8 parameters, and the limit is 7\ncode: {RUST_EIGHT}fix: group the parameters that travel together into one type, or split the function; if the signature is fixed by code you can't change, say so in your report\n"
        )
    );
    assert!(!text.contains("thresholds"), "{text}");
    assert!(!text.contains(".proctor"), "{text}");
}

// Fingerprints (test 7, without its threshold clause).

/// The fingerprints of a `check` of `source` at `src/lib.rs` with X1 on.
fn fingerprints(source: &str) -> Vec<String> {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track("src/lib.rs", source);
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
fn a_finding_keeps_its_fingerprint_when_ten_lines_are_added_above_it_or_its_body_changes() {
    let source =
        "fn ship(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {\n    run();\n}\n";
    let moved = format!("{}{source}", "// a line\n".repeat(10));
    let new_body = source.replace("run();", "run();\n    stop();");
    let new_spacing = source.replace("a: u8, b: u8", "a: u8,\n    b: u8");

    let before = fingerprints(source);

    assert_eq!(before.len(), 1);
    assert_eq!(fingerprints(&moved), before);
    assert_eq!(fingerprints(&new_body), before);
    assert_eq!(fingerprints(&new_spacing), before);
}

#[test]
fn a_changed_name_or_a_changed_list_changes_the_fingerprint() {
    let source = "fn ship(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8, h: u8) {}\n";
    let renamed = source.replace("ship", "send");
    let added = source.replace("h: u8", "h: u8, i: u8");
    let parameter_renamed = source.replace("h: u8", "z: u8");

    let before = fingerprints(source);

    assert_ne!(fingerprints(&renamed), before);
    assert_ne!(fingerprints(&added), before);
    assert_ne!(fingerprints(&parameter_renamed), before);
}

// The explanation and the pack (test 8).

fn explain(name: &str) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap()
}

#[test]
fn explain_prints_the_pack_edition_level_languages_and_the_default_threshold_of_the_rule() {
    let output = explain(SLUG);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    let text = stdout(&output);
    assert!(
        text.starts_with(
            "pack: complexity (edition 1); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#\nthreshold: 7 by default, from 1 to 14; a repository sets it with thresholds.no-long-parameter-list\n\n# no-long-parameter-list (X1)\n"
        ),
        "{text}"
    );
    // The default is one fact in one place: the threshold line, not the prose.
    assert_eq!(text.matches("by default").count(), 1, "{text}");
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
}

#[test]
fn explain_complexity_prints_the_pack_with_its_two_rules() {
    let output = explain("complexity");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        "complexity (edition 2): any code in a supported language, where a team wants a limit on how big a function grows\n  needs: nothing\n\nrules:\n  X1 no-long-parameter-list: recommended level flagged, edition 1; languages: Rust, Java, TypeScript, TSX, C#\n  X2 no-deep-nesting: recommended level flagged, edition 2; languages: Rust, Java, TypeScript, TSX, C#\n"
    );
}

/// The block of `complexity` in the output of `proctor packs` for a repository with `config`.
fn complexity_block(config: &str) -> String {
    let output = Repo::with_config(config).run("packs", &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = stdout(&output);
    let start = text.find("complexity (edition 2)").unwrap();
    let block = &text[start..];
    let end = block.find("\n\n").unwrap();
    block[..end].to_owned() + "\n"
}

#[test]
fn packs_prints_the_complexity_block_off_and_on() {
    let head = "complexity (edition 2): any code in a supported language, where a team wants a limit on how big a function grows\n  needs: nothing\n";

    assert_eq!(
        complexity_block(""),
        format!("{head}  here: off\n  found: nothing to set up\n")
    );
    assert_eq!(
        complexity_block("[packs]\ncomplexity = { level = \"flagged\", reviewed = 2 }\n"),
        format!("{head}  here: on, level flagged, reviewed 2\n  found: nothing to set up\n")
    );
}

#[test]
fn the_sarif_help_of_the_rule_holds_its_threshold_line() {
    let repo = Repo::with_config(X1_REQUIRED);
    repo.track("src/lib.rs", RUST_EIGHT);

    let output = repo.check(&["--format", "sarif"]);

    let log: serde_json::Value = serde_json::from_str(&stdout(&output)).unwrap();
    let rule = log["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == SLUG)
        .unwrap();
    let help = rule["help"]["text"].as_str().unwrap();
    assert!(help.contains("\nthreshold: 7 by default, from 1 to 14; a repository sets it with thresholds.no-long-parameter-list\n"), "{help}");
}
