//! Black-box tests of `proctor check --format agent` and `--format sarif`
//! (docs/design/check-engine.md, "One finding, four readers"): each test makes a
//! throwaway git repository, runs the built binary in it, and reads stdout.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, Output};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;
use serde_json::Value;

/// A source file that R1 flags once, on line 2.
const SWALLOWS: &str = "fn drop_it(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n";

const R1_BAD: &str = "src/rules/no_swallowed_error/examples/rust/bad.rs";
const R1_REQUIRED: &str = "no-swallowed-error = \"required\"";

/// A throwaway git repository with its own state folder.
struct Repo {
    dir: TempDir,
    state: TempDir,
}

impl Repo {
    fn with_rules(rules: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        let init = Process::new("git")
            .args(["init", "--quiet"])
            .current_dir(repo.dir.path())
            .output()
            .unwrap();
        assert!(init.status.success(), "{init:?}");
        // Git for Windows refuses a path of more than 260 characters unless this is set, and some
        // tests here write such a path on purpose.
        let longpaths = Process::new("git")
            .args(["config", "core.longpaths", "true"])
            .current_dir(repo.dir.path())
            .output()
            .unwrap();
        assert!(longpaths.status.success(), "{longpaths:?}");
        repo.write(".proctor/config.toml", &format!("[rules]\n{rules}\n"));
        repo
    }

    fn write(&self, file: &str, text: &str) {
        self.dir.child(file).write_str(text).unwrap();
    }

    /// Write a file and stage it, so git tracks it.
    fn track(&self, file: &str, text: &str) {
        self.write(file, text);
        let add = Process::new("git")
            .args(["add", "--", file])
            .current_dir(self.dir.path())
            .output()
            .unwrap();
        assert!(add.status.success(), "{add:?}");
    }

    /// Stage every file, so git tracks them.
    fn add_all(&self) {
        let add = Process::new("git")
            .args(["add", "--all"])
            .current_dir(self.dir.path())
            .output()
            .unwrap();
        assert!(add.status.success(), "{add:?}");
    }

    fn check(&self, args: &[&str]) -> Output {
        Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .args(args)
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .output()
            .unwrap()
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).unwrap()
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

fn explain(slug: &str) -> String {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", slug])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "explain {slug}");
    stdout(&output)
}

// The agent format.

/// What `--format agent` prints for `SWALLOWS` at `src/lib.rs`: the rule, the place, the fact,
/// the offending line and the fix, worked out by hand from the design.
const SWALLOWS_AGENT: &str = "\
R1 no-swallowed-error (required) at src/lib.rs:2:5
fact: the error is dropped, not handled
code: if let Err(_) = r {}
fix: handle the error, or pass it to the caller so the caller sees it
";

#[test]
fn the_agent_format_gives_rule_place_fact_code_and_fix_for_a_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), SWALLOWS_AGENT);
}

#[test]
fn the_agent_format_names_a_flagged_finding_as_flagged() {
    let repo = Repo::with_rules("no-swallowed-error = \"flagged\"");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(0));
    assert!(
        stdout(&output).starts_with("R1 no-swallowed-error (flagged) at src/lib.rs:2:5\n"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn the_agent_format_separates_findings_with_a_blank_line_in_the_order_of_the_code() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/a.rs", SWALLOWS);
    repo.track("src/b.rs", SWALLOWS);

    let text = stdout(&repo.check(&["--format", "agent"]));

    let places: Vec<&str> = text
        .split("\n\n")
        .map(|block| block.lines().next().unwrap())
        .collect();
    assert_eq!(
        places,
        [
            "R1 no-swallowed-error (required) at src/a.rs:2:5",
            "R1 no-swallowed-error (required) at src/b.rs:2:5"
        ]
    );
}

#[test]
fn the_agent_format_prints_nothing_for_a_clean_repository() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", "fn fine() {}\n");

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_agent_format_is_silent_about_report_only_findings_even_when_asked_to_print_them() {
    let repo = Repo::with_rules("no-swallowed-error = \"report-only\"");
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "agent", "--include-report-only"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

#[test]
fn the_agent_format_prints_nothing_for_an_allowed_finding() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error: a missing entry is normal\n    if let Err(_) = r {}\n}\n",
    );

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "");
}

/// Every finding of R1's `bad.rs`, as the agent format shows it. The file is short enough
/// that no finding is left out.
#[test]
fn the_agent_format_shows_every_marked_case_of_the_rule_example() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));

    let output = repo.check(&["--format", "agent"]);
    let text = stdout(&output);

    assert_eq!(output.status.code(), Some(1));
    // Fourteen cases are marked in the example; the lines are those of `concise` in tests/check.rs.
    let first_lines: Vec<&str> = text
        .split("\n\n")
        .map(|block| block.lines().next().unwrap())
        .collect();
    let lines: Vec<&str> = first_lines
        .iter()
        .map(|line| line.rsplit_once("src/bad.rs:").unwrap().1)
        .collect();
    assert_eq!(
        lines,
        [
            "9:9", "16:9", "23:9", "33:9", "41:9", "46:5", "50:5", "59:9", "66:9", "75:9", "83:5",
            "90:5", "96:5", "100:5"
        ]
    );
    assert!(
        text.contains("code: Err(_) => {} // proctor: expect\n"),
        "{text}"
    );
    assert!(!text.contains("more finding"), "{text}");
}

/// An offending line far longer than the cap of one finding.
fn swallows_with_a_long_line() -> String {
    let long = "a".repeat(1500);
    format!("fn drop_it(r: Result<(), E>) {{\n    if let Err(_) = call({long}) {{}}\n}}\n")
}

#[test]
fn a_finding_in_the_agent_format_is_at_most_700_characters_and_keeps_its_fix() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", &swallows_with_a_long_line());

    let text = stdout(&repo.check(&["--format", "agent"]));

    assert!(
        text.chars().count() <= 700,
        "{} characters",
        text.chars().count()
    );
    assert!(text.starts_with("R1 no-swallowed-error (required) at src/lib.rs:2:5\n"));
    assert!(text.contains("\nfact: the error is dropped, not handled\n"));
    assert!(
        text.ends_with("\nfix: handle the error, or pass it to the caller so the caller sees it\n"),
        "{text}"
    );
    assert!(text.contains("code: if let Err(_) = call(aaaa"), "{text}");
    assert!(text.contains("…\n"), "the cut shows: {text}");
}

#[test]
fn a_finding_with_a_very_long_path_is_still_at_most_700_characters() {
    let repo = Repo::with_rules(R1_REQUIRED);
    let folder = "d".repeat(200);
    repo.track(&format!("{folder}/{folder}/{folder}/lib.rs"), SWALLOWS);

    let text = stdout(&repo.check(&["--format", "agent"]));

    assert!(
        text.chars().count() <= 700,
        "{} characters",
        text.chars().count()
    );
    assert!(
        text.starts_with("R1 no-swallowed-error (required) at ddd"),
        "{text}"
    );
    assert!(text.ends_with("…\n"), "the cut shows: {text}");
}

/// `count` source files, each with one finding.
fn many_findings(repo: &Repo, count: usize) {
    for number in 1..=count {
        repo.write(&format!("src/file_{number:03}.rs"), SWALLOWS);
    }
    repo.add_all();
}

#[test]
fn a_run_in_the_agent_format_is_at_most_4000_characters_and_says_how_many_findings_it_left_out() {
    let repo = Repo::with_rules(R1_REQUIRED);
    many_findings(&repo, 60);

    let text = stdout(&repo.check(&["--format", "agent"]));

    assert!(
        text.chars().count() <= 4000,
        "{} characters",
        text.chars().count()
    );
    let shown = text.matches("R1 no-swallowed-error").count();
    assert!(shown > 10 && shown < 60, "{shown} findings shown");
    let left_out = 60 - shown;
    let closing = format!(
        "{left_out} more findings not shown: fix the ones above, then run `proctor check` again\n"
    );
    assert!(text.ends_with(&format!("\n\n{closing}")), "{text}");
    // The findings shown are the first ones, in order.
    assert!(text.contains("at src/file_001.rs:2:5"));
    assert!(text.contains(&format!("at src/file_{shown:03}.rs:2:5")));
    assert!(!text.contains(&format!("at src/file_{:03}.rs:2:5", shown + 1)));
}

#[test]
fn the_agent_format_shows_as_many_findings_as_fit_in_4000_characters() {
    // One finding, then the number of findings that 4000 characters hold, with one character
    // (a blank line) between findings: n * one + (n - 1) <= 4000.
    let repo = Repo::with_rules(R1_REQUIRED);
    many_findings(&repo, 1);
    let one = stdout(&repo.check(&["--format", "agent"])).chars().count();
    let fit = (4000 + 1) / (one + 1);
    assert!(fit > 5, "{fit} findings fit");

    let repo = Repo::with_rules(R1_REQUIRED);
    many_findings(&repo, fit);
    let text = stdout(&repo.check(&["--format", "agent"]));
    assert_eq!(text.matches("R1 no-swallowed-error").count(), fit, "{text}");
    assert!(!text.contains("more finding"), "{text}");
    assert!(text.chars().count() <= 4000);

    // More findings than fit: the note takes room, so the findings shown are the most that fit
    // with it. The note is its own line, after a blank line.
    for total in [fit + 1, fit + 2, 60, 150] {
        let repo = Repo::with_rules(R1_REQUIRED);
        many_findings(&repo, total);
        let text = stdout(&repo.check(&["--format", "agent"]));
        let shown = most_that_fit(&vec![one; total]);
        assert_eq!(
            text.matches("R1 no-swallowed-error").count(),
            shown,
            "{total}"
        );
        assert!(
            text.ends_with(&format!("\n\n{}", note(total - shown))),
            "{text}"
        );
        assert!(text.chars().count() <= 4000);
    }
}

/// How many findings a run shows when the blocks have `lengths` (in characters): the most for
/// which the blocks, one blank line between blocks, and (when some are left out) a blank line
/// and the note come to 4000 characters or fewer.
fn most_that_fit(lengths: &[usize]) -> usize {
    let total = lengths.len();
    (1..=total)
        .rev()
        .find(|&shown| {
            let blocks = lengths[..shown].iter().sum::<usize>() + (shown - 1);
            let note_part = if shown < total {
                1 + note(total - shown).chars().count()
            } else {
                0
            };
            blocks + note_part <= 4000
        })
        .unwrap()
}

/// The note that says how many findings a run left out.
fn note(left_out: usize) -> String {
    let findings = if left_out == 1 { "finding" } else { "findings" };
    format!(
        "{left_out} more {findings} not shown: fix the ones above, then run `proctor check` again\n"
    )
}

/// `count` findings, each in its own file. The file with the number `tuned` has `pad` more
/// characters in its name, so its block is `pad` characters longer than the others.
fn findings_with_one_longer(repo: &Repo, count: usize, tuned: usize, pad: usize) {
    for number in 1..=count {
        let padding = if number == tuned {
            "p".repeat(pad)
        } else {
            String::new()
        };
        repo.write(&format!("src/file_{number:03}{padding}.rs"), SWALLOWS);
    }
    repo.add_all();
}

/// `whole` less `part`, which must leave at least `slack`, so that a boundary test can step
/// below the boundary. A boundary that is too small to step below fails the test with a message that says why, and
/// not with an underflow in a subtraction. This happens when the agent words of a rule grow
/// until a block of one finding is too long for the cap of a run.
fn boundary(whole: usize, part: usize, slack: usize, what: &str) -> usize {
    assert!(
        whole >= part + slack,
        "{what}: {part} of {whole} characters are used, so there is no room for the {slack} below the boundary; use fewer findings or shorter agent words"
    );
    whole - part
}

/// The characters of one block, found from a run of one finding.
fn one_block() -> usize {
    let repo = Repo::with_rules(R1_REQUIRED);
    many_findings(&repo, 1);
    stdout(&repo.check(&["--format", "agent"])).chars().count()
}

#[test]
fn a_run_of_exactly_4000_characters_shows_every_finding_and_one_more_character_leaves_one_out() {
    let one = one_block();
    // 20 blocks and the 19 blank lines between them come to 4000 characters
    // when the last block is `pad` characters longer.
    let exact = boundary(4000, 20 * one + 19, 1, "20 blocks and 19 blank lines");
    for pad in [exact - 1, exact, exact + 1] {
        let repo = Repo::with_rules(R1_REQUIRED);
        findings_with_one_longer(&repo, 20, 20, pad);
        let text = stdout(&repo.check(&["--format", "agent"]));

        let mut lengths = vec![one; 19];
        lengths.extend([one + pad]);
        assert_eq!(
            text.matches("R1 no-swallowed-error").count(),
            most_that_fit(&lengths),
            "pad {pad}"
        );
        assert!(text.chars().count() <= 4000);
    }
}

#[test]
fn the_note_about_the_findings_left_out_counts_in_the_cap_to_the_character() {
    let one = one_block();
    // 25 findings: the 20th block decides whether the first 20 fit with the note after them.
    let note_five = note(5).chars().count();
    let edge = boundary(
        4000,
        20 * one + 20 + note_five,
        2,
        "20 blocks, 20 blank lines and the note",
    );
    for pad in [edge - 2, edge - 1, edge, edge + 1, edge + 2] {
        let repo = Repo::with_rules(R1_REQUIRED);
        findings_with_one_longer(&repo, 25, 20, pad);
        let text = stdout(&repo.check(&["--format", "agent"]));

        let mut lengths = vec![one; 25];
        lengths[19] = one + pad;
        let shown = most_that_fit(&lengths);
        assert_eq!(
            text.matches("R1 no-swallowed-error").count(),
            shown,
            "pad {pad}"
        );
        assert!(
            text.ends_with(&format!("\n\n{}", note(25 - shown))),
            "{text}"
        );
        assert!(text.chars().count() <= 4000);
    }
}

/// Words that tell a reader how to switch a rule off or allow a finding.
const WAYS_OUT: [&str; 13] = [
    "allow",
    "suppress",
    "silence",
    "switch",
    "turn off",
    "turned off",
    "disable",
    "ignore",
    "waive",
    "exempt",
    "exception",
    "excuse",
    "config",
];

/// What a rule says: the fact and the fix. The slug in the first line names the rule, and the
/// `code:` line holds the agent's own code. No rule's words control either.
fn rule_text_only(text: &str) -> String {
    text.lines()
        .filter(|line| line.starts_with("fact: ") || line.starts_with("fix: "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The three rules about `allow` comments. They have no folder.
const ALLOW_SLUGS: [&str; 3] = [
    "allow-needs-reason",
    "allow-names-unknown-rule",
    "allow-suppresses-nothing",
];

/// The slug of every rule, from its folder: `no_swallowed_error` is `no-swallowed-error`.
fn rule_slugs() -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules");
    let mut slugs: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_str().unwrap().replace('_', "-"))
        .collect();
    slugs.sort();
    slugs
}

/// The lines that follow the `[rules]` lines of a repository for the rule `slug`: a layer
/// `domain` that holds every file of `src` for a rule keyed on the role `domain`
/// (docs/design/layer-keyed-rules.md, "The `role` key"), and nothing for another rule.
fn domain_layer(slug: &str) -> &'static str {
    let keyed = proctor::rules::REGISTRY
        .iter()
        .any(|rule| rule.id == slug && rule.role.is_some());
    if keyed {
        "\n\n[layers.domain]\npaths = [\"src/**\"]\nmay-import = []"
    } else {
        ""
    }
}

/// The `bad` example of the first language that the rule in `folder` has one for, and its file
/// extension. Rust comes first, but a rule can have no Rust pattern (C1).
fn first_bad_example(folder: &str) -> (String, &'static str) {
    [
        ("rust", "rs"),
        ("java", "java"),
        ("typescript", "ts"),
        ("tsx", "tsx"),
        ("csharp", "cs"),
    ]
    .into_iter()
    .map(|(language, extension)| {
        (
            format!("src/rules/{folder}/examples/{language}/bad.{extension}"),
            extension,
        )
    })
    .find(|(bad, _)| Path::new(env!("CARGO_MANIFEST_DIR")).join(bad).exists())
    .unwrap()
}

/// The example repository of the first language that the boundary rule in `folder` has one
/// for: a folder with a `config.toml` that holds its layer map. `None` for a pattern rule.
fn first_example_repository(folder: &str) -> Option<PathBuf> {
    ["rust", "typescript"]
        .into_iter()
        .map(|language| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src/rules")
                .join(folder)
                .join("examples")
                .join(language)
        })
        .find(|example| example.join("config.toml").exists())
}

#[test]
fn the_agent_format_never_says_how_to_switch_off_or_allow_a_rule_for_any_rule() {
    let slugs = rule_slugs();
    assert_ne!(slugs.len(), 0);
    // The agent text holds at most 4,000 characters, so the findings of one rule can push those of
    // the next out. Each rule therefore gets its own repository, with its own `bad` example.
    let mut texts: Vec<(String, String)> = Vec::new();
    for slug in &slugs {
        let folder = slug.replace('-', "_");
        let repo = Repo::with_rules(&format!("{slug} = \"required\"{}", domain_layer(slug)));
        if let Some(example) = first_example_repository(&folder) {
            // A boundary rule: a copy of its example repository, with its layer map.
            repo.dir.copy_from(&example, &["**/*"]).unwrap();
            fs::rename(
                repo.dir.child("config.toml").path(),
                repo.dir.child(".proctor/config.toml").path(),
            )
            .unwrap();
        } else {
            let (bad, extension) = first_bad_example(&folder);
            repo.track(&format!("src/{folder}.{extension}"), &example(&bad));
        }
        let output = repo.check(&["--format", "agent"]);
        assert_eq!(output.status.code(), Some(1), "{slug}");
        texts.push((slug.clone(), stdout(&output)));
    }
    // The three rules about `allow` comments: a comment with no reason, one that names no
    // rule, and one that covers nothing.
    // A boundary rule needs a layer map, so this repository holds the pattern rules only.
    let every_rule = slugs
        .iter()
        .filter(|slug| first_example_repository(&slug.replace('-', "_")).is_none())
        .map(|slug| format!("{slug} = \"required\""))
        .collect::<Vec<_>>()
        .join("\n");
    // A rule keyed on a role needs a layer that has the role: the one file is in it.
    let repo = Repo::with_rules(&format!(
        "{every_rule}\n\n[layers.domain]\npaths = [\"src/comments.rs\"]\nmay-import = []"
    ));
    repo.track(
        "src/comments.rs",
        "fn a() {\n    // proctor: allow no-swallowed-error\n    f();\n}\n\
         fn b() {\n    // proctor: allow no-such-rule: because\n    f();\n}\n\
         fn c() {\n    // proctor: allow no-swallowed-error: because\n    f();\n}\n",
    );
    let output = repo.check(&["--format", "agent"]);
    assert_eq!(output.status.code(), Some(1));
    let comments = stdout(&output);
    for slug in ALLOW_SLUGS {
        texts.push((slug.to_owned(), comments.clone()));
    }

    for (slug, text) in &texts {
        assert!(
            text.contains(&format!(" {slug} (required) at ")),
            "no finding of {slug} to read: {text}"
        );
        let rule_text = rule_text_only(text).to_lowercase();
        for word in WAYS_OUT {
            assert!(
                !rule_text.contains(word),
                "the agent text of {slug} holds `{word}`: {rule_text}"
            );
        }
    }
}

// The sarif format.

fn sarif(repo: &Repo, args: &[&str]) -> Value {
    let mut all = vec!["--format", "sarif"];
    all.extend_from_slice(args);
    let output = repo.check(&all);
    serde_json::from_str(&stdout(&output)).unwrap()
}

fn results(sarif: &Value) -> &Vec<Value> {
    sarif["runs"][0]["results"].as_array().unwrap()
}

fn driver_rules(sarif: &Value) -> &Vec<Value> {
    sarif["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap()
}

/// What `--format sarif` prints for `SWALLOWS` at `src/lib.rs`. The columns are those of
/// `if let Err(_) = r {}` (5 to 25, one past its end) and the fingerprint is the one of the
/// `jsonl` example in tests/check.rs. A `@explain:<slug>@` stands for the explanation of that
/// rule as JSON text: it is long, and `proctor explain` is its one source. The `@version@` stands
/// for the crate version, which the driver reports: a release changes it. The `"version": "2.1.0"`
/// at the end is the SARIF standard's version and stays literal.
const ONE_FINDING_SARIF: &str = r#"{
  "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
  "runs": [
    {
      "columnKind": "unicodeCodePoints",
      "results": [
        {
          "level": "error",
          "locations": [
            {
              "physicalLocation": {
                "artifactLocation": {
                  "uri": "src/lib.rs",
                  "uriBaseId": "%SRCROOT%"
                },
                "region": {
                  "endColumn": 25,
                  "endLine": 2,
                  "startColumn": 5,
                  "startLine": 2
                }
              }
            }
          ],
          "message": {
            "text": "the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore"
          },
          "partialFingerprints": {
            "proctorFingerprint/v1": "e5f32a27193d364c8c435bd36051db23173c0d0002aeef47de158dd718f629bc"
          },
          "ruleId": "no-swallowed-error"
        }
      ],
      "tool": {
        "driver": {
          "informationUri": "https://github.com/AlexanderNZ/proctor",
          "name": "proctor",
          "rules": [
            {
              "help": {
                "markdown": "@explain:no-swallowed-error@",
                "text": "@explain:no-swallowed-error@"
              },
              "id": "no-swallowed-error",
              "shortDescription": {
                "text": "an error is caught and then dropped, so nobody learns that it happened"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-sleep-to-wait@",
                "text": "@explain:no-sleep-to-wait@"
              },
              "id": "no-sleep-to-wait",
              "shortDescription": {
                "text": "a call pauses for a fixed time instead of waiting for the thing it needs"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-endless-loop@",
                "text": "@explain:no-endless-loop@"
              },
              "id": "no-endless-loop",
              "shortDescription": {
                "text": "a loop is written to run forever"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-flag-argument@",
                "text": "@explain:no-flag-argument@"
              },
              "id": "no-flag-argument",
              "shortDescription": {
                "text": "a public function is two functions picked by a boolean argument"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-call-without-timeout@",
                "text": "@explain:no-call-without-timeout@"
              },
              "id": "no-call-without-timeout",
              "shortDescription": {
                "text": "an HTTP client or call has no timeout, and its library waits for a reply forever"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-catch-all@",
                "text": "@explain:no-catch-all@"
              },
              "id": "no-catch-all",
              "shortDescription": {
                "text": "a `catch` takes every error, so a bug gets the same handling as the failure the code expected"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-wait-outside-loop@",
                "text": "@explain:no-wait-outside-loop@"
              },
              "id": "no-wait-outside-loop",
              "shortDescription": {
                "text": "a `wait` outside a loop can return before the condition it waits for holds"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-unsafe-double-checked-locking@",
                "text": "@explain:no-unsafe-double-checked-locking@"
              },
              "id": "no-unsafe-double-checked-locking",
              "shortDescription": {
                "text": "double-checked locking on a field that isn't `volatile` can hand out an object before it's built"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-interrupt-swallow@",
                "text": "@explain:no-interrupt-swallow@"
              },
              "id": "no-interrupt-swallow",
              "shortDescription": {
                "text": "a caught interrupt that isn't restored is lost, so the code that asked the thread to stop never learns it"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-lock-without-finally-unlock@",
                "text": "@explain:no-lock-without-finally-unlock@"
              },
              "id": "no-lock-without-finally-unlock",
              "shortDescription": {
                "text": "a lock released outside a `finally` stays held when the code it guards throws"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-equals-without-hashcode@",
                "text": "@explain:no-equals-without-hashcode@"
              },
              "id": "no-equals-without-hashcode",
              "shortDescription": {
                "text": "a class that overrides `equals` without `hashCode` breaks every hash-based collection"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-async-void@",
                "text": "@explain:no-async-void@"
              },
              "id": "no-async-void",
              "shortDescription": {
                "text": "an `async void` method can't be awaited, so its errors reach no caller"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-lock-on-public-object@",
                "text": "@explain:no-lock-on-public-object@"
              },
              "id": "no-lock-on-public-object",
              "shortDescription": {
                "text": "a `lock` on an object that other code can reach can deadlock with code you don't control"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-throw-ex@",
                "text": "@explain:no-throw-ex@"
              },
              "id": "no-throw-ex",
              "shortDescription": {
                "text": "rethrowing a caught exception by name replaces its stack trace with this line"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-throw-in-dispose-or-finalizer@",
                "text": "@explain:no-throw-in-dispose-or-finalizer@"
              },
              "id": "no-throw-in-dispose-or-finalizer",
              "shortDescription": {
                "text": "an exception thrown from `Dispose` or a finalizer hides the error that was already on its way, or ends the process"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-object-wrapper-types@",
                "text": "@explain:no-object-wrapper-types@"
              },
              "id": "no-object-wrapper-types",
              "shortDescription": {
                "text": "`String`, `Number` and the other wrapper types are object types, not the primitive types the code means"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-any-return-type@",
                "text": "@explain:no-any-return-type@"
              },
              "id": "no-any-return-type",
              "shortDescription": {
                "text": "a function that returns `any` turns off type checking in every caller"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-object-literal-assertion@",
                "text": "@explain:no-object-literal-assertion@"
              },
              "id": "no-object-literal-assertion",
              "shortDescription": {
                "text": "a type assertion on a literal stops the type checker from checking it"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-unsafe-without-safety-comment@",
                "text": "@explain:no-unsafe-without-safety-comment@"
              },
              "id": "no-unsafe-without-safety-comment",
              "shortDescription": {
                "text": "an `unsafe` block or `unsafe impl` with no comment that says why it is sound"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-hardcoded-secret@",
                "text": "@explain:no-hardcoded-secret@"
              },
              "id": "no-hardcoded-secret",
              "shortDescription": {
                "text": "a secret is written in the code, so everyone who can read the code can read the secret"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-return-null-collection@",
                "text": "@explain:no-return-null-collection@"
              },
              "id": "no-return-null-collection",
              "shortDescription": {
                "text": "a method that returns a collection returns `null`, so every caller needs a null check, and one of them will forget"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-float-literal-equality@",
                "text": "@explain:no-float-literal-equality@"
              },
              "id": "no-float-literal-equality",
              "shortDescription": {
                "text": "a floating-point value is compared to a literal with `==` or `!=`, and floating-point values that should be equal often aren't"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-assertion-side-effects@",
                "text": "@explain:no-assertion-side-effects@"
              },
              "id": "no-assertion-side-effects",
              "shortDescription": {
                "text": "an assertion changes state, so the program does something different when assertions are off"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-undeclared-layer-import@",
                "text": "@explain:no-undeclared-layer-import@"
              },
              "id": "no-undeclared-layer-import",
              "shortDescription": {
                "text": "a layer imports a layer that its `may-import` list doesn't name, or a file that is in no layer"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-layer-cycle@",
                "text": "@explain:no-layer-cycle@"
              },
              "id": "no-layer-cycle",
              "shortDescription": {
                "text": "layers import each other in a circle"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-banned-package-import@",
                "text": "@explain:no-banned-package-import@"
              },
              "id": "no-banned-package-import",
              "shortDescription": {
                "text": "a layer imports a package that its `banned-packages` list names"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-query-in-loop@",
                "text": "@explain:no-query-in-loop@"
              },
              "id": "no-query-in-loop",
              "shortDescription": {
                "text": "a database read inside a loop costs one round trip for each pass, where one query could load every row"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-sql-string-concatenation@",
                "text": "@explain:no-sql-string-concatenation@"
              },
              "id": "no-sql-string-concatenation",
              "shortDescription": {
                "text": "a query text built from values is compiled again on every call, and a value in it can change what the query does"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-unbounded-variable-length-path@",
                "text": "@explain:no-unbounded-variable-length-path@"
              },
              "id": "no-unbounded-variable-length-path",
              "shortDescription": {
                "text": "a variable-length path with no upper bound can walk the whole graph"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-stack-trace-in-response@",
                "text": "@explain:no-stack-trace-in-response@"
              },
              "id": "no-stack-trace-in-response",
              "shortDescription": {
                "text": "a response carries an error's stack trace or full text, which tells the caller how the server is built"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-public-setter-on-value-equal-class@",
                "text": "@explain:no-public-setter-on-value-equal-class@"
              },
              "id": "no-public-setter-on-value-equal-class",
              "shortDescription": {
                "text": "a domain class that compares by value can be changed by other code, so a copy that someone holds, or a key in a hash map, changes under them"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-long-parameter-list@",
                "text": "@explain:no-long-parameter-list@"
              },
              "id": "no-long-parameter-list",
              "shortDescription": {
                "text": "a function with more parameters than the limit is hard to call correctly, and changes each time it needs more data"
              }
            },
            {
              "help": {
                "markdown": "@explain:no-deep-nesting@",
                "text": "@explain:no-deep-nesting@"
              },
              "id": "no-deep-nesting",
              "shortDescription": {
                "text": "blocks nested deeper than the limit in one function are hard to follow; return early, or move the inner part out"
              }
            },
            {
              "help": {
                "markdown": "@explain:allow-needs-reason@",
                "text": "@explain:allow-needs-reason@"
              },
              "id": "allow-needs-reason",
              "shortDescription": {
                "text": "an `allow` comment gives no reason"
              }
            },
            {
              "help": {
                "markdown": "@explain:allow-names-unknown-rule@",
                "text": "@explain:allow-names-unknown-rule@"
              },
              "id": "allow-names-unknown-rule",
              "shortDescription": {
                "text": "an `allow` comment names no rule that proctor knows"
              }
            },
            {
              "help": {
                "markdown": "@explain:allow-suppresses-nothing@",
                "text": "@explain:allow-suppresses-nothing@"
              },
              "id": "allow-suppresses-nothing",
              "shortDescription": {
                "text": "an `allow` comment covers no finding of the rule it names"
              }
            }
          ],
          "version": "@version@"
        }
      }
    }
  ],
  "version": "2.1.0"
}
"#;

/// `ONE_FINDING_SARIF` with the crate version and each explanation filled in.
fn one_finding_sarif() -> String {
    let mut text = ONE_FINDING_SARIF.replace("@version@", env!("CARGO_PKG_VERSION"));
    for slug in rule_slugs().iter().map(String::as_str).chain(ALLOW_SLUGS) {
        let json = serde_json::to_string(&explain(slug)).unwrap();
        text = text.replace(&format!("\"@explain:{slug}@\""), &json);
    }
    text
}

#[test]
fn the_sarif_output_for_a_finding_matches_the_saved_example() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let output = repo.check(&["--format", "sarif"]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), one_finding_sarif());
}

#[test]
fn sarif_is_version_2_1_0_with_one_run_by_proctor() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    assert_eq!(log["version"], "2.1.0");
    assert_eq!(
        log["$schema"],
        "https://json.schemastore.org/sarif-2.1.0.json"
    );
    assert_eq!(log["runs"].as_array().unwrap().len(), 1);
    let driver = &log["runs"][0]["tool"]["driver"];
    assert_eq!(driver["name"], "proctor");
    assert_eq!(driver["version"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn sarif_places_a_finding_by_file_line_and_columns_counted_in_characters() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    assert_eq!(log["runs"][0]["columnKind"], "unicodeCodePoints");
    let result = &results(&log)[0];
    let location = &result["locations"][0]["physicalLocation"];
    assert_eq!(location["artifactLocation"]["uri"], "src/lib.rs");
    assert_eq!(location["artifactLocation"]["uriBaseId"], "%SRCROOT%");
    // `if let Err(_) = r {}` starts at column 5 and is 20 characters wide.
    assert_eq!(location["region"]["startLine"], 2);
    assert_eq!(location["region"]["startColumn"], 5);
    assert_eq!(location["region"]["endLine"], 2);
    assert_eq!(location["region"]["endColumn"], 25);
}

#[test]
fn sarif_counts_the_width_of_a_finding_in_characters_not_bytes() {
    let repo = Repo::with_rules(R1_REQUIRED);
    // The three two-byte letters in the matched code make it 34 bytes wide and 31 characters wide.
    repo.track(
        "src/lib.rs",
        "fn drop_it(r: Result<(), E>) {\n    if let Err(_) = r { /* \u{e9}\u{e9}\u{e9} */ }\n}\n",
    );

    let log = sarif(&repo, &[]);

    let region = &results(&log)[0]["locations"][0]["physicalLocation"]["region"];
    assert_eq!(region["startColumn"], 5);
    assert_eq!(region["endColumn"], 36, "{region}");
}

#[test]
fn sarif_writes_a_file_name_as_a_uri() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/my file#1.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    assert_eq!(
        results(&log)[0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "src/my%20file%231.rs"
    );
}

#[test]
fn a_sarif_result_names_a_rule_that_the_tool_lists() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);
    repo.track(
        "src/stale.rs",
        "fn f() {\n    // proctor: allow no-swallowed-error: because\n    g();\n}\n",
    );

    let log = sarif(&repo, &[]);

    let rules = driver_rules(&log);
    let results = results(&log);
    assert_eq!(results.len(), 2);
    for result in results {
        assert!(
            rules.iter().any(|rule| rule["id"] == result["ruleId"]),
            "{result}"
        );
    }
    let ids: Vec<&str> = results
        .iter()
        .map(|result| result["ruleId"].as_str().unwrap())
        .collect();
    // `src/lib.rs` comes before `src/stale.rs`.
    assert_eq!(ids, ["no-swallowed-error", "allow-suppresses-nothing"]);
}

#[test]
fn each_sarif_rule_help_is_the_explanation_that_proctor_explain_prints() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    let rules = driver_rules(&log);
    let ids: Vec<&str> = rules
        .iter()
        .map(|rule| rule["id"].as_str().unwrap())
        .collect();
    for slug in rule_slugs().iter().map(String::as_str).chain(ALLOW_SLUGS) {
        assert!(ids.contains(&slug), "{slug} is not among {ids:?}");
    }
    let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "each rule is listed once: {ids:?}");
    for rule in rules {
        let slug = rule["id"].as_str().unwrap();
        let explanation = explain(slug);
        assert_eq!(rule["help"]["text"], explanation, "{slug}");
        assert_eq!(rule["help"]["markdown"], explanation, "{slug}");
        assert_ne!(rule["shortDescription"]["text"].as_str().unwrap(), "");
    }
}

#[test]
fn a_sarif_message_holds_the_fact_and_the_fix() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    assert_eq!(
        results(&log)[0]["message"]["text"],
        "the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore"
    );
}

#[test]
fn sarif_levels_are_error_for_required_warning_for_flagged_and_note_for_report_only() {
    let repo = Repo::with_rules("no-swallowed-error = \"flagged\"");
    repo.track("src/lib.rs", SWALLOWS);
    assert_eq!(results(&sarif(&repo, &[]))[0]["level"], "warning");

    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);
    assert_eq!(results(&sarif(&repo, &[]))[0]["level"], "error");

    let repo = Repo::with_rules("no-swallowed-error = \"report-only\"");
    repo.track("src/lib.rs", SWALLOWS);
    assert_eq!(results(&sarif(&repo, &[])).len(), 0);
    let log = sarif(&repo, &["--include-report-only"]);
    assert_eq!(results(&log)[0]["level"], "note");
}

#[test]
fn a_sarif_result_carries_the_fingerprint_that_jsonl_writes() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", SWALLOWS);

    let log = sarif(&repo, &[]);
    let jsonl = stdout(&repo.check(&["--format", "jsonl"]));
    let line: Value = serde_json::from_str(jsonl.lines().next().unwrap()).unwrap();

    assert_eq!(
        results(&log)[0]["partialFingerprints"]["proctorFingerprint/v1"],
        line["fingerprint"]
    );
}

#[test]
fn an_allowed_finding_is_a_sarif_result_suppressed_in_source_with_its_reason() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track(
        "src/lib.rs",
        "fn f(r: Result<(), E>) {\n    // proctor: allow no-swallowed-error: a missing entry is normal\n    if let Err(_) = r {}\n}\n",
    );
    repo.track("src/other.rs", SWALLOWS);

    let log = sarif(&repo, &[]);

    let results = results(&log);
    assert_eq!(results.len(), 2);
    let allowed = &results[0];
    assert_eq!(
        allowed["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "src/lib.rs"
    );
    assert_eq!(allowed["suppressions"][0]["kind"], "inSource");
    assert_eq!(
        allowed["suppressions"][0]["justification"],
        "a missing entry is normal"
    );
    assert!(results[1].get("suppressions").is_none());
}

#[test]
fn sarif_for_a_clean_repository_is_a_valid_log_with_no_results() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/lib.rs", "fn fine() {}\n");

    let output = repo.check(&["--format", "sarif"]);
    let log: Value = serde_json::from_str(&stdout(&output)).unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(log["version"], "2.1.0");
    assert_eq!(log["runs"][0]["results"], Value::Array(Vec::new()));
}

#[test]
fn sarif_lists_the_findings_of_the_rule_example_in_the_order_of_the_code() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));

    let log = sarif(&repo, &[]);

    let lines: Vec<u64> = results(&log)
        .iter()
        .map(|result| {
            result["locations"][0]["physicalLocation"]["region"]["startLine"]
                .as_u64()
                .unwrap()
        })
        .collect();
    assert_eq!(
        lines,
        [9, 16, 23, 33, 41, 46, 50, 59, 66, 75, 83, 90, 96, 100]
    );
}

/// SARIF 2.1.0 (section 3, the properties that the standard marks as required) holds for
/// every result of a run that has all kinds of finding.
#[test]
fn every_sarif_object_has_the_properties_the_standard_requires() {
    let repo = Repo::with_rules(R1_REQUIRED);
    repo.track("src/bad.rs", &example(R1_BAD));
    repo.track(
        "src/comments.rs",
        "fn a() {\n    // proctor: allow no-swallowed-error\n    f();\n}\n",
    );

    let log = sarif(&repo, &["--include-report-only"]);

    // sarifLog: version and runs. run: tool. tool: driver. toolComponent: name.
    assert!(log["version"].is_string());
    let run = &log["runs"][0];
    assert!(run["tool"]["driver"]["name"].is_string());
    for rule in driver_rules(&log) {
        // reportingDescriptor: id.
        assert!(rule["id"].is_string());
    }
    for result in results(&log) {
        // result: message (with text). location: physicalLocation with an artifactLocation and a
        // region; a region starts at a line and a column that count from 1.
        assert!(result["message"]["text"].is_string());
        let place = &result["locations"][0]["physicalLocation"];
        assert!(place["artifactLocation"]["uri"].is_string());
        assert!(place["region"]["startLine"].as_u64().unwrap() >= 1);
        assert!(place["region"]["startColumn"].as_u64().unwrap() >= 1);
        assert!(
            place["region"]["endColumn"].as_u64().unwrap()
                >= place["region"]["startColumn"].as_u64().unwrap()
        );
        assert!(["error", "warning", "note"].contains(&result["level"].as_str().unwrap()));
    }
}
