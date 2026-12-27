//! Black-box tests of M1 `no-public-setter-on-value-equal-class` through `proctor check`,
//! `proctor packs` and `proctor explain` (docs/design/layer-keyed-rules.md, "How we'll know it
//! works", tests 1 to 7). Each test makes a throwaway git repository, runs the built binary in
//! it, and reads stdout, stderr and the exit code.
//!
//! The example test (`tests/rule_examples.rs`) runs the pattern files on the examples (tests 1
//! and 2), and `tests/rule_speed.rs` holds the speed guard (test 10). These tests check what a
//! user sees: the example copies in the domain layer, the place of each finding, the layer that
//! decides, the map, a rule that would see nothing, the words, `allow`, the fingerprint, the
//! pack and the explanation.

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

const SLUG: &str = "no-public-setter-on-value-equal-class";

const MESSAGE: &str =
    "this class compares by value, and this setter or field lets other code change it";
const FIX: &str =
    "set every field in the constructor, and return a new value instead of changing this one";

const BAD_JAVA: &str = "src/rules/no_public_setter_on_value_equal_class/examples/java/bad.java";
const GOOD_JAVA: &str = "src/rules/no_public_setter_on_value_equal_class/examples/java/good.java";
const BAD_TS: &str = "src/rules/no_public_setter_on_value_equal_class/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_public_setter_on_value_equal_class/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_public_setter_on_value_equal_class/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_public_setter_on_value_equal_class/examples/tsx/good.tsx";
const BAD_CS: &str = "src/rules/no_public_setter_on_value_equal_class/examples/csharp/bad.cs";
const GOOD_CS: &str = "src/rules/no_public_setter_on_value_equal_class/examples/csharp/good.cs";

/// M1 at `required`, so a finding exits 1.
const M1_REQUIRED: &str = "[rules]\nno-public-setter-on-value-equal-class = \"required\"\n";

/// A layer `domain` that holds the files under `src/domain/`.
const DOMAIN: &str = "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n";

/// A layer `domain` that holds the files under `src/domain/`, and a layer `web` that holds the
/// files under `src/web/`. A map holds no glob that matches no file, so a test that uses it
/// tracks a file of each layer.
const DOMAIN_AND_WEB: &str = "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n";

/// A value class in Java with one setter, so one finding, at line 2 and column 5.
const JAVA_ONE_SETTER: &str = "class Money {\n    public void setAmount(int amount) {}\n\n    @Override\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n";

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

    /// A repository with M1 at `required` and the layers `layers`.
    fn with_layers(layers: &str) -> Self {
        Self::with_config(&format!("{M1_REQUIRED}{layers}"))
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

    fn packs(&self) -> Output {
        self.run("packs", &[])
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

/// The lines of `source` that end with the marker of an example.
fn marked_lines(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_end().ends_with("// proctor: expect"))
        .map(|(index, _)| index + 1)
        .collect()
}

/// The line of a finding of M1 at `level`.
fn m1_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} M1[{SLUG}] {MESSAGE}; fix: {FIX}\n")
}

/// The `(line, column)` of each finding in a `check` of `source` at `path`, in a repository whose
/// domain layer holds `path`.
fn places_of(path: &str, source: &str) -> Vec<(usize, usize)> {
    let repo = Repo::with_layers(DOMAIN);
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

// The examples, through the binary, in the domain layer (test 3).

/// A copy of the `bad` example at `path`, in the domain layer, gives a finding at the line of
/// each marker, with the words of the rule, and exit 1.
fn assert_bad_copy(example_file: &str, path: &str) {
    let source = example(example_file);
    let lines = marked_lines(&source);
    let repo = Repo::with_layers(DOMAIN);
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
                && line.ends_with(&format!(": required M1[{SLUG}] {MESSAGE}; fix: {FIX}")),
            "{line}"
        );
    }
}

#[test]
fn a_copy_of_the_java_bad_example_in_the_domain_layer_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_JAVA, "src/domain/Money.java");
}

#[test]
fn a_copy_of_the_typescript_bad_example_in_the_domain_layer_reports_every_marked_line_and_exits_1()
{
    assert_bad_copy(BAD_TS, "src/domain/money.ts");
}

#[test]
fn a_copy_of_the_tsx_bad_example_in_the_domain_layer_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_TSX, "src/domain/money.tsx");
}

#[test]
fn a_copy_of_the_csharp_bad_example_in_the_domain_layer_reports_every_marked_line_and_exits_1() {
    assert_bad_copy(BAD_CS, "src/domain/Money.cs");
}

#[test]
fn a_copy_of_each_good_example_in_the_domain_layer_gives_no_finding_no_note_and_exits_0() {
    for (example_file, path) in [
        (GOOD_JAVA, "src/domain/Money.java"),
        (GOOD_TS, "src/domain/money.ts"),
        (GOOD_TSX, "src/domain/money.tsx"),
        (GOOD_CS, "src/domain/Money.cs"),
    ] {
        let repo = Repo::with_layers(DOMAIN);
        repo.track(path, &example(example_file));

        let output = repo.check(&[]);

        assert_eq!(output.status.code(), Some(0), "{path}: {}", stdout(&output));
        assert_eq!(stdout(&output), "", "{path}");
        assert_eq!(notes(&output), "", "{path}");
    }
}

// The place of a finding (the design's "Where a finding starts").

#[test]
fn a_finding_starts_at_the_setter_the_field_the_property_or_the_annotation() {
    // Java: the start of the member, with its modifiers; Lombok: the annotation, one for a class
    // that gets many setters, and the field for the `@Setter` of a field.
    assert_eq!(
        places_of("src/domain/Money.java", JAVA_ONE_SETTER),
        [(2, 5)]
    );
    assert_eq!(
        places_of(
            "src/domain/Price.java",
            "@Data\nclass Price {\n    private int amount;\n    private int scale;\n}\n"
        ),
        [(1, 1)]
    );
    assert_eq!(
        places_of(
            "src/domain/Weight.java",
            "@EqualsAndHashCode\nclass Weight {\n    @Setter\n    private int grams;\n    public int kilos;\n}\n"
        ),
        [(3, 5), (5, 5)]
    );
    // TypeScript and TSX: the member, and the parameter of a constructor parameter property.
    let ts = "export class Money {\n  amount = 0;\n  constructor(public scale: number) {}\n  equals(o: Money): boolean {\n    return true;\n  }\n}\n";
    assert_eq!(places_of("src/domain/money.ts", ts), [(2, 3), (3, 15)]);
    assert_eq!(places_of("src/domain/money.tsx", ts), [(2, 3), (3, 15)]);
    // C#: the property, and the declaration of a positional `record struct`.
    let cs = "public class Money\n{\n    public int Amount { get; set; }\n    public override bool Equals(object o) => true;\n}\n\npublic record struct Point(int X, int Y);\n";
    assert_eq!(places_of("src/domain/Money.cs", cs), [(3, 5), (7, 1)]);
}

#[test]
fn a_setter_with_an_annotation_on_the_line_above_starts_at_the_annotation() {
    let source = "class Money {\n    @Deprecated\n    public void setAmount(int amount) {}\n\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n";

    assert_eq!(places_of("src/domain/Money.java", source), [(2, 5)]);
}

#[test]
fn two_unsafe_members_of_one_class_are_two_findings_and_a_data_annotation_over_two_fields_is_one() {
    let two = "class Money {\n    public int a;\n    public int b;\n\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n";
    let data = "@Data\nclass Money {\n    private int a;\n    private int b;\n}\n";

    assert_eq!(places_of("src/domain/Money.java", two), [(2, 5), (3, 5)]);
    assert_eq!(places_of("src/domain/Money.java", data), [(1, 1)]);
}

// The layer decides (test 3).

const MONEY_JAVA: &str = JAVA_ONE_SETTER;

#[test]
fn the_same_class_is_a_finding_in_the_domain_layer_and_none_in_the_web_layer() {
    let repo = Repo::with_layers(DOMAIN_AND_WEB);
    repo.track("src/domain/Money.java", MONEY_JAVA);
    repo.track("src/web/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        m1_line("required", "src/domain/Money.java", 2, 5)
    );
}

#[test]
fn the_exit_code_follows_the_level_of_the_rule() {
    // M1 at `flagged` by the rule line: a finding exits 0, and `--strict` exits 1.
    let repo = Repo::with_config(&format!("[rules]\n{SLUG} = \"flagged\"\n{DOMAIN}"));
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(
        stdout(&plain),
        m1_line("flagged", "src/domain/Money.java", 2, 5)
    );
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
}

#[test]
fn a_layer_renamed_model_with_the_role_domain_keeps_the_finding() {
    let repo = Repo::with_layers(
        "\n[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n",
    );
    repo.track("src/model/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        m1_line("required", "src/model/Money.java", 2, 5)
    );
}

#[test]
fn a_layer_named_domain_and_a_layer_named_model_with_the_role_are_both_checked() {
    let repo = Repo::with_layers(
        "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\", \"model\"]\n",
    );
    repo.track("src/domain/Money.java", MONEY_JAVA);
    repo.track("src/model/Money.java", MONEY_JAVA);
    repo.track("src/web/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "{}{}",
            m1_line("required", "src/domain/Money.java", 2, 5),
            m1_line("required", "src/model/Money.java", 2, 5)
        )
    );
}

#[test]
fn a_layer_named_domain_in_any_letter_case_is_checked() {
    let repo =
        Repo::with_layers("\n[layers.Domain]\npaths = [\"src/Domain/**\"]\nmay-import = []\n");
    repo.track("src/Domain/Money.cs", "public class Money\n{\n    public int Amount { get; set; }\n    public override bool Equals(object o) => true;\n}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        m1_line("required", "src/Domain/Money.cs", 3, 5)
    );
}

#[test]
fn a_file_in_no_layer_and_a_file_under_check_exclude_give_no_finding() {
    let repo = Repo::with_config(&format!(
        "{M1_REQUIRED}\n[check]\nexclude = [\"src/domain/generated/**\"]\n{DOMAIN}"
    ));
    repo.track("src/domain/Money.java", MONEY_JAVA);
    repo.track("src/domain/generated/Money.java", MONEY_JAVA);
    repo.track("src/other/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        m1_line("required", "src/domain/Money.java", 2, 5)
    );
}

#[test]
fn a_domain_layer_of_rust_files_only_gives_nothing_and_is_no_error() {
    let repo = Repo::with_layers(DOMAIN);
    repo.track(
        "src/domain/money.rs",
        "#[derive(PartialEq)]\npub struct Money {\n    pub amount: i64,\n}\n",
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The map, with M1 on (test 4).

/// The configuration file as a message prints it: the native path, with `\` between folders on
/// Windows.
fn config_file() -> String {
    Path::new(".proctor")
        .join("config.toml")
        .display()
        .to_string()
}

/// `proctor check` exits 2 with nothing on stdout, and its message names the configuration file
/// and each of `fragments`. No message tells the reader to switch a rule off.
fn assert_map_error(layers: &str, fragments: &[&str]) {
    let repo = Repo::with_layers(layers);
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(message.contains(&config_file()), "{message}");
    for fragment in fragments {
        assert!(message.contains(fragment), "{fragment} missing: {message}");
    }
    for word in ["switch", "turn off", "disable", "allow"] {
        assert!(!message.to_lowercase().contains(word), "{word}: {message}");
    }
}

#[test]
fn a_role_that_proctor_does_not_know_exits_2_with_m1_on_and_names_the_key() {
    assert_map_error(
        "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nrole = \"domian\"\n",
        &["layers.domain.role", "\"domian\" is not a role"],
    );
}

#[test]
fn a_role_that_is_not_text_exits_2_with_m1_on_and_names_the_key() {
    assert_map_error(
        "\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nrole = 1\n",
        &["layers.domain.role", "must be text"],
    );
}

// A rule that would see nothing (test 5).

/// `proctor check` exits 2 with nothing on stdout, and its message names the configuration file,
/// the rule and the role, and each of `fragments`.
fn assert_sees_nothing(config: &str, fragments: &[&str]) {
    let repo = Repo::with_config(config);
    repo.track("src/domain/Money.java", MONEY_JAVA);
    repo.track("src/web/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(message.contains(&config_file()), "{message}");
    assert!(message.contains(SLUG), "{message}");
    assert!(message.contains("domain"), "{message}");
    for fragment in fragments {
        assert!(message.contains(fragment), "{fragment} missing: {message}");
    }
}

const PACK_ON: &str = "[packs]\ndomain-model = { level = \"required\", reviewed = 1 }\n";

const NO_DOMAIN_FRAGMENT: &str =
    "no layer is the domain: name a layer domain, or give one role = \"domain\"";

#[test]
fn the_pack_on_with_no_layers_exits_2_and_says_what_meets_the_need() {
    assert_sees_nothing(PACK_ON, &[NO_DOMAIN_FRAGMENT]);
}

#[test]
fn the_pack_on_with_a_map_that_has_no_domain_exits_2_and_says_what_meets_the_need() {
    assert_sees_nothing(
        &format!(
            "{PACK_ON}\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n\n[layers.model]\npaths = [\"src/domain/**\"]\nmay-import = []\n"
        ),
        &[NO_DOMAIN_FRAGMENT],
    );
}

#[test]
fn the_rule_named_in_rules_with_a_map_that_has_no_domain_exits_2() {
    assert_sees_nothing(
        &format!("{M1_REQUIRED}\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n"),
        &[NO_DOMAIN_FRAGMENT],
    );
}

#[test]
fn a_domain_whose_every_file_check_exclude_skips_exits_2_and_names_check_exclude() {
    assert_sees_nothing(
        &format!("{M1_REQUIRED}\n[check]\nexclude = [\"src/domain/**\"]\n{DOMAIN_AND_WEB}"),
        &[
            "check.exclude",
            "it skips every file of the layers that are the domain (domain)",
        ],
    );
}

#[test]
fn with_the_rule_off_in_rules_none_of_the_rows_is_an_error() {
    for config in [
        format!("{PACK_ON}\n[rules]\n{SLUG} = \"off\"\n"),
        format!("[rules]\n{SLUG} = \"off\"\n"),
        format!(
            "[rules]\n{SLUG} = \"off\"\n\n[check]\nexclude = [\"src/domain/**\"]\n{DOMAIN_AND_WEB}"
        ),
    ] {
        let repo = Repo::with_config(&config);
        repo.track("src/domain/Money.java", MONEY_JAVA);
        repo.track("src/web/Money.java", MONEY_JAVA);

        let output = repo.check(&[]);

        assert_eq!(
            output.status.code(),
            Some(0),
            "{config}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), "", "{config}");
    }
}

#[test]
fn a_repository_that_asks_for_no_domain_rule_needs_no_domain_layer() {
    let repo = Repo::with_config("[packs]\nhttp = { level = \"required\", reviewed = 1 }\n");
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// The pack: its level, and `allow` (the design's "Turning it on").

#[test]
fn the_domain_model_pack_at_edition_1_asks_for_the_rule_at_once_at_its_recommended_level() {
    let repo = Repo::with_config(&format!("{PACK_ON}{DOMAIN}"));
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let plain = repo.check(&[]);
    let strict = repo.check(&["--strict"]);

    // The pack line is a ceiling of `required`, and the rule recommends `flagged`.
    assert_eq!(plain.status.code(), Some(0), "{}", stderr(&plain));
    assert_eq!(
        stdout(&plain),
        m1_line("flagged", "src/domain/Money.java", 2, 5)
    );
    assert_eq!(notes(&plain), "");
    assert_eq!(strict.status.code(), Some(1), "{}", stderr(&strict));
}

#[test]
fn a_pack_at_report_only_prints_the_finding_only_when_asked() {
    let repo = Repo::with_config(&format!(
        "[packs]\ndomain-model = {{ level = \"report-only\", reviewed = 1 }}\n{DOMAIN}"
    ));
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let quiet = repo.check(&[]);
    let asked = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0), "{}", stderr(&quiet));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(asked.status.code(), Some(0), "{}", stderr(&asked));
    assert_eq!(
        stdout(&asked),
        m1_line("report-only", "src/domain/Money.java", 2, 5)
    );
}

#[test]
fn the_rule_is_off_until_the_repository_switches_the_pack_on_or_names_the_rule() {
    let repo = Repo::with_config(&format!(
        "[packs]\nhttp = {{ level = \"required\", reviewed = 1 }}\n{DOMAIN}"
    ));
    repo.track("src/domain/Money.java", MONEY_JAVA);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

#[test]
fn an_allow_on_the_line_before_the_member_covers_the_finding_and_one_for_another_rule_does_not() {
    let allowed = "class Money {\n    // proctor: allow no-public-setter-on-value-equal-class: it changes for speed, and it is never shared\n    public void setAmount(int amount) {}\n\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n";
    let other = allowed.replace(
        "allow no-public-setter-on-value-equal-class",
        "allow no-catch-all",
    );

    let covered = Repo::with_layers(DOMAIN);
    covered.track("src/domain/Money.java", allowed);
    let kept = Repo::with_config(&format!("{M1_REQUIRED}{DOMAIN}"));
    kept.track("src/domain/Money.java", &other);

    let covered = covered.check(&[]);
    let kept = kept.check(&[]);

    assert_eq!(covered.status.code(), Some(0), "{}", stderr(&covered));
    assert_eq!(stdout(&covered), "");
    // The comment for another rule covers nothing: M1 still reports, and the comment is stale.
    assert_eq!(kept.status.code(), Some(1), "{}", stderr(&kept));
    assert!(
        stdout(&kept).contains(&format!("M1[{SLUG}]")),
        "{}",
        stdout(&kept)
    );
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_layers(DOMAIN);
    repo.track("src/domain/Money.java", JAVA_ONE_SETTER);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!(
            "M1 {SLUG} (required) at src/domain/Money.java:2:5\nfact: this domain class compares by value, but code outside it can change it\ncode: public void setAmount(int amount) {{}}\nfix: make it immutable: set its fields in the constructor, and return a new instance from any change; if it's an entity compared by its identity, or it must change for speed, say so in your report\n"
        )
    );
}

#[test]
fn a_setter_that_moves_keeps_its_fingerprint() {
    let one = "class A {\n    public void setX(int x) {}\n\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n\nclass B {\n    public void setX(int x) {}\n\n    public boolean equals(Object o) {\n        return true;\n    }\n}\n";
    let moved = format!("// a comment\n\n{one}");

    let prints = |source: &str| -> Vec<String> {
        let repo = Repo::with_layers(DOMAIN);
        repo.track("src/domain/Money.java", source);
        let output = repo.check(&["--format", "jsonl"]);
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        stdout(&output)
            .lines()
            .map(|line| {
                let finding: serde_json::Value = serde_json::from_str(line).unwrap();
                finding["fingerprint"].as_str().unwrap().to_owned()
            })
            .collect()
    };

    let before = prints(one);
    let after = prints(&moved);

    assert_eq!(before.len(), 2);
    // The fingerprint holds the matched text and not the line, so a setter that moves keeps it
    // (docs/design/check-engine.md, "The fingerprint").
    assert_eq!(before, after);
}

#[test]
fn a_changed_setter_text_changes_the_fingerprint() {
    let prints = |name: &str| -> Vec<String> {
        let repo = Repo::with_layers(DOMAIN);
        repo.track(
            "src/domain/Money.java",
            &format!(
                "class A {{\n    public void {name}(int x) {{}}\n\n    public boolean equals(Object o) {{\n        return true;\n    }}\n}}\n"
            ),
        );
        let output = repo.check(&["--format", "jsonl"]);
        stdout(&output)
            .lines()
            .map(|line| {
                let finding: serde_json::Value = serde_json::from_str(line).unwrap();
                finding["fingerprint"].as_str().unwrap().to_owned()
            })
            .collect()
    };

    assert_ne!(prints("setX"), prints("setY"));
}

// A value is not an entity (the design's "An entity isn't a value"), through the binary.

#[test]
fn an_entity_that_is_compared_by_its_id_gives_no_finding_and_a_value_gives_findings() {
    let entity = "class Order {\n    public String note;\n\n    public boolean equals(Object o) {\n        return id == ((Order) o).id;\n    }\n\n    public int hashCode() {\n        return id.hashCode();\n    }\n}\n";
    let value = entity.replace("id.hashCode()", "Objects.hash(id, note)");

    let skipped = Repo::with_layers(DOMAIN);
    skipped.track("src/domain/Order.java", entity);
    let flagged = Repo::with_layers(DOMAIN);
    flagged.track("src/domain/Order.java", &value);

    let skipped = skipped.check(&[]);
    let flagged = flagged.check(&[]);

    assert_eq!(skipped.status.code(), Some(0), "{}", stderr(&skipped));
    assert_eq!(stdout(&skipped), "");
    assert_eq!(flagged.status.code(), Some(1), "{}", stderr(&flagged));
    assert_eq!(
        stdout(&flagged),
        m1_line("required", "src/domain/Order.java", 2, 5)
    );
}

/// An entity at `path` is skipped, and the same entity with `call` on the first line of its
/// `equals` gives one finding at `line:column`, at its writable member.
fn assert_a_call_with_an_argument_makes_a_value(
    path: &str,
    entity: &str,
    (before, call): (&str, &str),
    (line, column): (usize, usize),
) {
    let value = entity.replacen(before, &format!("{call}{before}"), 1);
    assert_ne!(value, entity, "the call goes into the equals of the entity");

    let skipped = Repo::with_layers(DOMAIN);
    skipped.track(path, entity);
    let flagged = Repo::with_layers(DOMAIN);
    flagged.track(path, &value);

    let skipped = skipped.check(&[]);
    let flagged = flagged.check(&[]);

    assert_eq!(skipped.status.code(), Some(0), "{}", stderr(&skipped));
    assert_eq!(stdout(&skipped), "");
    assert_eq!(flagged.status.code(), Some(1), "{}", stderr(&flagged));
    assert_eq!(stdout(&flagged), m1_line("required", path, line, column));
}

#[test]
fn any_call_with_an_argument_in_an_equals_of_id_names_makes_the_class_a_value() {
    // A pattern cannot tell if the arguments of a call are members of the two objects, so any
    // call with an argument counts as a comparison that is not of id names: a false alarm,
    // never a silent skip (docs/design/layer-keyed-rules.md, "Where the first implementation
    // differs from this text").
    assert_a_call_with_an_argument_makes_a_value(
        "src/domain/Order.java",
        "class Order {\n    public String note;\n\n    public boolean equals(Object o) {\n        return id == ((Order) o).id;\n    }\n\n    public int hashCode() {\n        return 31;\n    }\n}\n",
        (
            "        return id ==",
            "        Objects.requireNonNull(o);\n",
        ),
        (2, 5),
    );
    assert_a_call_with_an_argument_makes_a_value(
        "src/domain/order.ts",
        "class Order {\n  note = \"\";\n  readonly id = \"\";\n\n  equals(other: Order): boolean {\n    return this.id === other.id;\n  }\n}\n",
        ("    return this.id", "    assertDefined(other);\n"),
        (2, 3),
    );
    assert_a_call_with_an_argument_makes_a_value(
        "src/domain/Order.cs",
        "class Order\n{\n    public string Note { get; set; }\n    public Guid Id { get; }\n\n    public override bool Equals(object o)\n    {\n        return o is Order other && Id == other.Id;\n    }\n\n    public override int GetHashCode() => 31;\n}\n",
        (
            "        return o is",
            "        ArgumentNullException.ThrowIfNull(o);\n",
        ),
        (3, 5),
    );
}

// The explanation and the pack (tests 6 and 7).

fn explain(name: &str) -> Output {
    Command::cargo_bin("proctor")
        .unwrap()
        .args(["explain", name])
        .output()
        .unwrap()
}

#[test]
fn explain_prints_the_pack_edition_level_and_languages_of_the_rule_and_why_rust_has_no_pattern() {
    let output = explain(SLUG);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    let text = stdout(&output);
    assert!(
        text.starts_with(
            "pack: domain-model (edition 1); recommended level: flagged; languages: Java, TypeScript, TSX, C#\n\n# no-public-setter-on-value-equal-class (M1)\n"
        ),
        "{text}"
    );
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
    assert!(text.contains("## Why Rust has no pattern"), "{text}");
    assert!(text.contains("borrow checker"), "{text}");
    assert!(text.contains("## False alarms and what to do"), "{text}");
    assert!(text.contains("## What it misses, by design"), "{text}");
    // The explanation repeats the summary and the fix of the rule word for word.
    assert!(
        text.contains("A domain class that compares by value can be changed by other code, so a copy that someone holds, or a key in a hash map, changes under them.\n"),
        "{text}"
    );
    assert!(text.contains(&format!("**The fix:** {FIX}.")), "{text}");
}

#[test]
fn explain_domain_model_prints_the_pack_with_its_one_rule() {
    let output = explain("domain-model");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stderr(&output), "");
    assert_eq!(
        stdout(&output),
        "domain-model (edition 1): a repository that models its domain with value objects and entities\n  needs: [layers], with a layer that is the domain\n\nrules:\n  M1 no-public-setter-on-value-equal-class: recommended level flagged, edition 1; languages: Java, TypeScript, TSX, C#\n"
    );
}

/// The block of `domain-model` in the output of `proctor packs` for a repository with `config`:
/// its four lines.
fn domain_model_block(config: &str) -> String {
    let output = Repo::with_config(config).packs();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stderr(&output), "");
    let text = stdout(&output);
    let start = text.find("domain-model (edition 1)").unwrap();
    let block = &text[start..];
    let end = block.find("\n\n").unwrap();
    block[..end].to_owned() + "\n"
}

const HEAD: &str = "domain-model (edition 1): a repository that models its domain with value objects and entities\n  needs: [layers], with a layer that is the domain\n";

#[test]
fn packs_says_nothing_found_with_no_layers_or_no_layer_that_is_the_domain() {
    let nothing = format!("{HEAD}  here: off\n  found: nothing found\n");

    assert_eq!(domain_model_block(""), nothing);
    assert_eq!(
        domain_model_block("[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n"),
        nothing
    );
}

#[test]
fn packs_names_the_layer_that_is_the_domain_by_its_name_or_by_its_role() {
    assert_eq!(
        domain_model_block("[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n"),
        format!("{HEAD}  here: off\n  found: the domain is layer domain\n")
    );
    assert_eq!(
        domain_model_block(
            "[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n"
        ),
        format!("{HEAD}  here: off\n  found: the domain is layer model\n")
    );
    // A layer named `Domain`, in any letter case, is the domain.
    assert_eq!(
        domain_model_block("[layers.Domain]\npaths = [\"src/Domain/**\"]\nmay-import = []\n"),
        format!("{HEAD}  here: off\n  found: the domain is layer Domain\n")
    );
}

#[test]
fn packs_names_every_layer_that_is_the_domain_with_a_comma_in_the_order_of_their_names() {
    // The file names orders-domain before billing-domain; the found line names the layers in
    // the order of their names.
    let config = "[layers.orders-domain]\npaths = [\"src/orders/**\"]\nmay-import = []\nrole = \"domain\"\n\n[layers.billing-domain]\npaths = [\"src/billing/**\"]\nmay-import = []\nrole = \"domain\"\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = []\n\n[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n";

    assert_eq!(
        domain_model_block(config),
        format!(
            "{HEAD}  here: off\n  found: the domain is layers billing-domain, domain, orders-domain\n"
        )
    );
}

#[test]
fn packs_reads_the_names_and_the_role_keys_and_nothing_else_of_the_map() {
    // A layer with no `paths` and an unknown key stop `proctor check`, and do not stop
    // `proctor packs`; a layer that is not a table has no role.
    let config = "[layers]\nmodel = 1\n\n[layers.domain]\nmay-import = []\nspeed = 3\n";

    assert_eq!(
        domain_model_block(config),
        format!("{HEAD}  here: off\n  found: the domain is layer domain\n")
    );
    // A `layers` value that is not a table has no layer.
    assert_eq!(
        domain_model_block("layers = \"none\"\n"),
        format!("{HEAD}  here: off\n  found: nothing found\n")
    );
}

#[test]
fn packs_shows_the_pack_on_with_its_level_and_no_trial() {
    let config = format!("{PACK_ON}{DOMAIN}");

    assert_eq!(
        domain_model_block(&config),
        format!(
            "{HEAD}  here: on, level required, reviewed 1\n  found: the domain is layer domain\n"
        )
    );
}

#[test]
fn packs_exits_2_over_a_role_that_check_refuses() {
    for role in ["\"domian\"", "1"] {
        let repo = Repo::with_config(&format!(
            "[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\nrole = {role}\n"
        ));

        let output = repo.packs();

        assert_eq!(output.status.code(), Some(2), "{role}");
        assert_eq!(stdout(&output), "", "{role}");
        let message = stderr(&output);
        assert!(message.contains(&config_file()), "{message}");
        assert!(message.contains("layers.domain.role"), "{message}");
    }
}
