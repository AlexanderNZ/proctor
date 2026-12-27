//! Black-box tests of C11 `no-object-wrapper-types` through `proctor check`, `proctor packs` and
//! `proctor explain` (docs/design/language-rules.md, "TS1 `no-object-wrapper-types`", and "How
//! we'll know it works", tests 2, 3, 4, 6 and 8; TS1 was the working name of the rule). Each test
//! makes a throwaway git repository, runs the built binary in it, and reads stdout, stderr, the
//! exit code and the findings log.
//!
//! The example test (`tests/rule_examples.rs`) checks the pattern file against the examples.
//! These tests check what a user sees, the shapes of the "Flagged" and "Not flagged" columns, and
//! the trial of a rule that joined `core` at edition 12.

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

const C11_REQUIRED: &str = "no-object-wrapper-types = \"required\"";

const MESSAGE: &str = "this type is an object wrapper, not the primitive it looks like";
const FIX: &str = "write the lowercase primitive type, such as `string`";

/// The five names of the wrapper types, and the lowercase type of each.
const WRAPPERS: [(&str, &str); 5] = [
    ("String", "string"),
    ("Number", "number"),
    ("Boolean", "boolean"),
    ("Symbol", "symbol"),
    ("BigInt", "bigint"),
];

const BAD_TS: &str = "src/rules/no_object_wrapper_types/examples/typescript/bad.ts";
const GOOD_TS: &str = "src/rules/no_object_wrapper_types/examples/typescript/good.ts";
const BAD_TSX: &str = "src/rules/no_object_wrapper_types/examples/tsx/bad.tsx";
const GOOD_TSX: &str = "src/rules/no_object_wrapper_types/examples/tsx/good.tsx";

// The line and column of each finding that a copy of a `bad` example gives. Each pair was worked
// out from the marked lines of the example, and not from the rule: the line of the marker, and
// the column of the first wrapper name before the marker, which the finding starts at. Each
// marked line holds one wrapper type.
const BAD_TS_PLACES: [(usize, usize); 58] = [
    (6, 21),
    (7, 21),
    (8, 21),
    (9, 19),
    (10, 19),
    (14, 10),
    (15, 12),
    (16, 12),
    (19, 36),
    (22, 34),
    (26, 49),
    (30, 26),
    (34, 9),
    (35, 19),
    (36, 26),
    (38, 29),
    (40, 11),
    (44, 17),
    (50, 27),
    (51, 26),
    (52, 31),
    (53, 32),
    (56, 22),
    (57, 22),
    (58, 21),
    (59, 31),
    (62, 21),
    (63, 31),
    (64, 20),
    (67, 21),
    (68, 22),
    (69, 22),
    (70, 19),
    (71, 21),
    (72, 40),
    (73, 26),
    (74, 33),
    (75, 42),
    (79, 7),
    (80, 14),
    (81, 18),
    (82, 20),
    (83, 15),
    (84, 17),
    (88, 32),
    (89, 30),
    (92, 32),
    (93, 50),
    (94, 24),
    (97, 39),
    (101, 31),
    (104, 50),
    (110, 14),
    (116, 16),
    (117, 20),
    (121, 27),
    (131, 19),
    (134, 33),
];

const BAD_TSX_PLACES: [(usize, usize); 18] = [
    (8, 10),
    (9, 11),
    (10, 20),
    (11, 8),
    (12, 10),
    (16, 36),
    (17, 16),
    (18, 23),
    (19, 16),
    (30, 35),
    (32, 25),
    (36, 47),
    (38, 36),
    (40, 52),
    (42, 21),
    (45, 7),
    (46, 15),
    (51, 14),
];

/// The concise line of C11 at `level`, at `line` and `column` in `path`.
fn c11_line(level: &str, path: &str, line: usize, column: usize) -> String {
    format!("{path}:{line}:{column}: {level} C11[no-object-wrapper-types] {MESSAGE}; fix: {FIX}\n")
}

/// The concise output of C11 at `level`, at each of `places` (line, column) in `path`.
fn concise_at(level: &str, path: &str, places: &[(usize, usize)]) -> String {
    places
        .iter()
        .map(|(line, column)| c11_line(level, path, *line, *column))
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

/// The note when `reviewed` is `reviewed` and a Rust file puts C14 `no-unsafe-without-safety-comment`
/// (edition 15) and C15 `no-hardcoded-secret` (edition 16) on trial: it names those two rules.
fn rust_trial_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-unsafe-without-safety-comment, no-hardcoded-secret, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

/// The note when `reviewed` is `reviewed` and a file in a language of C15 `no-hardcoded-secret`
/// (edition 16) puts it on trial: it names that rule alone.
fn secret_trial_note(reviewed: u32) -> String {
    format!(
        "proctor: core is at edition 19 and you reviewed edition {reviewed}. On trial, running report-only: no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n"
    )
}

fn example(file: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// One wrapper type in an annotation: one C11 finding, at line 4, column 21.
const ONE_WRAPPER: &str = "export function size(name: string): number {\n  return name.length;\n}\nexport const label: String = \"orders\";\n";

/// The line and column of the wrapper type in [`ONE_WRAPPER`].
const ONE_WRAPPER_PLACE: (usize, usize) = (4, 21);

/// Check one file, `path`, with the rule on, and give the output.
fn check_file(path: &str, source: &str) -> Output {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track(path, source);
    repo.check(&[])
}

/// Assert that `source`, as the file `path`, gives no finding.
fn assert_clean_as(path: &str, source: &str) {
    let output = check_file(path, source);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path}\n{source}\n{}",
        stdout(&output)
    );
    assert_eq!(stdout(&output), "", "{path}\n{source}");
}

/// Assert that `source`, as a TypeScript file and as a TSX file, gives no finding.
fn assert_clean(source: &str) {
    assert_clean_as("src/view.ts", source);
    assert_clean_as("src/view.tsx", source);
}

/// Assert that `source`, as the file `path`, gives one finding for each of `places`.
fn assert_findings_as(path: &str, source: &str, places: &[(usize, usize)]) {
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

/// Assert that `source`, as a TypeScript file and as a TSX file, gives one finding at `line` and
/// `column`.
fn assert_one_finding(source: &str, line: usize, column: usize) {
    assert_findings_as("src/view.ts", source, &[(line, column)]);
    assert_findings_as("src/view.tsx", source, &[(line, column)]);
}

// The examples, through the binary (test 3).

#[test]
fn a_copy_of_the_typescript_bad_example_reports_every_marked_type_and_exits_1() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/bad.ts", &example(BAD_TS));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.ts", &BAD_TS_PLACES)
    );
}

#[test]
fn a_copy_of_the_tsx_bad_example_reports_every_marked_type_and_exits_1() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/bad.tsx", &example(BAD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout(&output),
        concise_at("required", "src/bad.tsx", &BAD_TSX_PLACES)
    );
}

#[test]
fn a_copy_of_each_good_example_gives_no_finding_no_note_and_exits_0() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/good.ts", &example(GOOD_TS));
    repo.track("src/good.tsx", &example(GOOD_TSX));

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

#[test]
fn the_agent_format_gives_the_agent_words_of_the_rule() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/view.ts", ONE_WRAPPER);

    let output = repo.check(&["--format", "agent"]);

    assert_eq!(output.status.code(), Some(1));
    let text = stdout(&output);
    assert!(
        text.contains("this is a wrapper object type, not a primitive"),
        "{text}"
    );
    assert!(
        text.contains(
            "use the lowercase type: `string`, `number`, `boolean`, `symbol` or `bigint`"
        ),
        "{text}"
    );
    assert!(text.contains("src/view.ts:4"), "{text}");
}

#[test]
fn an_allow_on_the_line_above_the_type_covers_the_finding() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track(
        "src/view.ts",
        &ONE_WRAPPER.replacen(
            "export const label",
            "// proctor: allow no-object-wrapper-types: the library types it so\nexport const label",
            1,
        ),
    );

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "");
}

// The shapes of the table of the design.

#[test]
fn a_wrapper_type_is_a_finding_at_its_name_in_a_typescript_file_and_in_a_tsx_file() {
    assert_one_finding(ONE_WRAPPER, ONE_WRAPPER_PLACE.0, ONE_WRAPPER_PLACE.1);
}

/// Each place where a type can be written, with `{}` where the wrapper name goes. Each line holds
/// one type. The `<{}>x` form is not here: TSX reads it as JSX.
const PLACES: [&str; 17] = [
    "let a: {} = null;",
    "function f(a: {}) {}",
    "function f(a?: {}) {}",
    "function f(): {} { return null; }",
    "const f = (): {} => null;",
    "let a: Array<{}>;",
    "let a: {}[];",
    "let a: string | {};",
    "type T = {};",
    "interface I { m: {}; }",
    "interface I { m(): {}; }",
    "let a = b as {};",
    "class C { m: {} = null; }",
    "let a: Map<string, {}>;",
    "let a: () => {};",
    "let a: [{}, number];",
    "function f<T extends {}>() {}",
];

/// The source that holds [`PLACES`] with `name`, one in each line, and the place of each.
fn places_with(name: &str) -> (String, Vec<(usize, usize)>) {
    let lines: Vec<String> = PLACES
        .iter()
        .map(|place| place.replace("{}", name))
        .collect();
    let places = PLACES
        .iter()
        .enumerate()
        .map(|(index, place)| (index + 1, place.find("{}").unwrap() + 1))
        .collect();
    (lines.join("\n") + "\n", places)
}

#[test]
fn each_of_the_five_names_is_a_finding_in_each_place_a_type_can_be_written() {
    for (name, _) in WRAPPERS {
        let (source, places) = places_with(name);

        assert_findings_as("src/view.ts", &source, &places);
        assert_findings_as("src/view.tsx", &source, &places);
    }
}

#[test]
fn an_angle_bracket_assertion_of_a_wrapper_is_a_finding_in_a_typescript_file() {
    assert_findings_as("src/view.ts", "let a = <Boolean>b;\n", &[(1, 10)]);
}

#[test]
fn the_lowercase_primitive_types_give_no_finding() {
    for (_, primitive) in WRAPPERS {
        let (source, _) = places_with(primitive);

        assert_clean(&source);
    }
}

#[test]
fn a_value_that_calls_or_builds_a_wrapper_gives_no_finding() {
    for (name, _) in WRAPPERS {
        let source = [
            format!("const a = {name}(x);"),
            format!("const b = {{ id: {name}(i), size: {name}(j) }};"),
            format!("const c = new {name}(x);"),
            format!("const d = {name}.prototype;"),
            format!("const e = x instanceof {name};"),
            format!("const f = typeof {name};"),
            format!("const g: typeof {name} = {name};"),
            format!("const h = [{name}, {name}(x)];"),
        ]
        .join("\n")
            + "\n";

        assert_clean(&source);
    }
}

#[test]
fn the_members_of_the_wrapper_objects_used_as_values_give_no_finding() {
    assert_clean(
        "const a = String.raw`x`;\nconst b = Number.parseFloat(\"1.5\");\nconst c = Symbol.for(\"k\");\nconst d = BigInt.asUintN(64, 1n);\nconst e = Boolean.prototype;\n",
    );
}

#[test]
fn the_name_of_a_declaration_is_not_a_finding() {
    for (name, primitive) in WRAPPERS {
        let source = [
            format!("declare global {{ interface {name} {{ extra(): {primitive}; }} }}"),
            format!("class {name} {{}}"),
            format!("abstract class {name} {{}}"),
            format!("const c = class {name} {{}};"),
            format!("type {name} = {primitive};"),
            format!("enum {name} {{ A }}"),
            format!("declare class {name} {{}}"),
        ]
        .join("\n")
            + "\n";

        assert_clean(&source);
    }
}

#[test]
fn a_global_augmentation_of_a_built_in_type_is_a_finding_only_where_it_uses_a_wrapper_type() {
    let source = "declare global {\n  interface String {\n    shout(): string;\n    twice(): String;\n  }\n}\n";

    assert_one_finding(source, 4, 14);
}

#[test]
fn a_use_of_a_file_s_own_type_named_like_a_wrapper_is_a_finding_and_its_declaration_is_not() {
    let source = "interface Symbol {\n  glyph: string;\n}\nexport const own: Symbol = { glyph: \"x\" };\nfunction show(item: Symbol): void {}\n";

    assert_findings_as("src/view.ts", source, &[(4, 19), (5, 21)]);
}

#[test]
fn an_import_under_another_name_and_a_qualified_name_give_no_finding() {
    assert_clean(
        "import { Symbol as Glyph } from \"./glyphs\";\nlet a: Glyph;\nlet b: glyphs.Symbol;\nlet c: Intl.NumberFormat;\nlet d: ns.deep.String;\n",
    );
}

#[test]
fn a_wrapper_type_named_through_globalthis_is_a_finding_at_its_name() {
    // `globalThis.String` is the global wrapper interface, not another type.
    assert_one_finding("let a: globalThis.String;\n", 1, 19);
    assert_findings_as(
        "src/view.ts",
        "let a: globalThis.Number[];\nlet b: Array<globalThis.BigInt>;\n",
        &[(1, 19), (2, 25)],
    );
    // Only the bare `globalThis` is the global scope. A longer qualifier is another type.
    assert_clean("let a: globalThis.glyphs.Symbol;\nlet b: lib.String;\n");
}

#[test]
fn an_import_of_a_name_like_a_wrapper_is_not_a_finding_and_its_use_is() {
    assert_findings_as(
        "src/view.ts",
        "import { Symbol } from \"./glyphs\";\nlet a: Symbol;\n",
        &[(2, 8)],
    );
}

#[test]
fn a_name_that_holds_a_wrapper_name_as_a_part_gives_no_finding() {
    assert_clean(
        "let a: StringLike;\nlet b: MyNumber;\nlet c: Booleans;\nlet d: BigIntRange;\nlet e: string_;\nlet f: Number2;\n",
    );
}

#[test]
fn the_words_of_the_rule_in_a_comment_a_string_a_template_or_a_regex_give_no_finding() {
    assert_clean(
        "// a: String\n/* b: Number */\nconst a = \"x: Boolean\";\nconst b = `y: ${\"Symbol\"}`;\nconst c = /: BigInt/;\n",
    );
}

#[test]
fn two_wrapper_types_in_one_line_give_two_findings_at_their_names() {
    assert_findings_as(
        "src/view.ts",
        "let a: Map<String, Number>;\n",
        &[(1, 12), (1, 20)],
    );
}

#[test]
fn a_wrapper_type_in_a_file_that_is_not_typescript_is_not_read() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/view.js", "let a: String = \"x\";\n");
    repo.track("src/lib.rs", "pub fn f() {}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
}

// A repository with no TypeScript file (test 4), and the other languages. The rule holds in
// TypeScript and TSX only: C# and Rust have no wrapper types, and Java converts a boxed type and
// its primitive both ways.

#[test]
fn a_rules_line_in_a_repository_with_no_typescript_file_gives_exit_0_no_error_and_no_note() {
    let repo = Repo::with_rules(C11_REQUIRED);
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track(
        "src/Order.java",
        "class Order {\n    Integer count;\n    String name;\n}\n",
    );
    repo.track("src/Order.cs", "class Order\n{\n    String Name;\n}\n");

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(notes(&output), "");
}

// The trial of a rule that joined `core` at edition 12.

/// The note when `reviewed` is 11: C11, C12 and C13 are on trial, and `reviewed` moves to 14. A
/// TypeScript file puts both on trial.
const TRIAL_NOTE: &str = "proctor: core is at edition 19 and you reviewed edition 11. On trial, running report-only: no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

/// The note when `reviewed` is 11 and a `[rules]` line names C11: C12 and C13 are on trial.
const TRIAL_NOTE_C12_AND_C13: &str = "proctor: core is at edition 19 and you reviewed edition 11. On trial, running report-only: no-any-return-type, no-object-literal-assertion, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 19\n";

#[test]
fn with_core_reviewed_at_11_the_type_is_not_printed_the_note_names_the_rule_and_include_report_only_prints_it()
 {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/view.ts", ONE_WRAPPER);

    let quiet = repo.check(&[]);
    let loud = repo.check(&["--include-report-only"]);

    assert_eq!(quiet.status.code(), Some(0));
    assert_eq!(stdout(&quiet), "");
    assert_eq!(notes(&quiet), TRIAL_NOTE);
    assert_eq!(loud.status.code(), Some(0));
    assert_eq!(stdout(&loud), c11_line("report-only", "src/view.ts", 4, 21));
    assert_eq!(notes(&loud), TRIAL_NOTE);
    assert_eq!(repo.logged_findings().len(), 2);
}

#[test]
fn with_core_reviewed_at_14_the_type_is_a_finding_at_the_level_of_the_pack_and_there_is_no_note() {
    let repo = Repo::with_core_reviewed(14, "");
    repo.track("src/view.tsx", ONE_WRAPPER);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c11_line("required", "src/view.tsx", 4, 21));
    assert_eq!(notes(&output), secret_trial_note(14));
}

#[test]
fn a_rules_line_beats_the_trial_and_the_note_stops_listing_the_rule() {
    let repo = Repo::with_core_reviewed(11, C11_REQUIRED);
    repo.track("src/view.ts", ONE_WRAPPER);

    let output = repo.check(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), c11_line("required", "src/view.ts", 4, 21));
    assert_eq!(notes(&output), TRIAL_NOTE_C12_AND_C13);
}

#[test]
fn in_a_repository_with_only_rust_java_and_csharp_files_the_rule_is_not_on_trial_and_no_note_names_it()
 {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    repo.track("src/Order.java", "class Order {}\n");
    repo.track("src/Order.cs", "class Order {}\n");

    let check = repo.check(&[]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        rust_trial_note(11).replace(
            ", no-float-literal-equality. See its",
            ", no-return-null-collection, no-float-literal-equality, no-assertion-side-effects. See its"
        )
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 11; on trial: no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality, no-assertion-side-effects\n"
        ),
        "{}",
        stdout(&packs)
    );
}

#[test]
fn the_first_committable_typescript_file_puts_the_rule_on_trial_on_the_next_run() {
    let repo = Repo::with_core_reviewed(11, "");
    repo.track("src/lib.rs", "pub fn f() {}\n");
    assert_eq!(notes(&repo.check(&[])), rust_trial_note(11));

    repo.dir
        .child("src/view.ts")
        .write_str(ONE_WRAPPER)
        .unwrap();
    let check = repo.check(&["--include-report-only"]);
    let packs = repo.run("packs", &[]);

    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    assert_eq!(
        notes(&check),
        TRIAL_NOTE.replace(
            ", no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its",
            ", no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality. See its"
        )
    );
    assert_eq!(
        stdout(&check),
        c11_line("report-only", "src/view.ts", 4, 21)
    );
    assert!(
        stdout(&packs).contains(
            "  here: on, level required, reviewed 11; on trial: no-object-wrapper-types, no-any-return-type, no-object-literal-assertion, no-unsafe-without-safety-comment, no-hardcoded-secret, no-return-null-collection, no-float-literal-equality\n"
        ),
        "{}",
        stdout(&packs)
    );
}

// The explanation (test 6, and docs/design/language-rules.md, "The policy").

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
fn explain_prints_the_pack_edition_level_and_languages_and_names_each_language_it_leaves_out() {
    let text = explain("no-object-wrapper-types");

    assert!(
        text.starts_with(
            "pack: core (edition 12); recommended level: required; languages: TypeScript, TSX\n\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("\n# no-object-wrapper-types (C11)\n"),
        "{text}"
    );
    for language in ["Java", "Rust", "C#"] {
        assert!(text.contains(language), "{language}: {text}");
    }
    // The facts line is the one place for the level (docs/design/packs.md).
    assert_eq!(text.to_lowercase().matches("recommended level").count(), 1);
}

#[test]
fn explain_core_lists_the_rule_at_edition_12_with_its_languages() {
    let text = explain("core");

    assert!(text.starts_with("core (edition 19): "), "{text}");
    assert!(
        text.contains(
            "  C11 no-object-wrapper-types: recommended level required, edition 12; languages: TypeScript, TSX\n"
        ),
        "{text}"
    );
}
