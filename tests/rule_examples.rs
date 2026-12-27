//! The example test of the pattern rules (docs/design/pattern-rules.md, "What
//! a rule is made of") and of the measure rules (docs/design/size-limits.md, "How a rule
//! with a number is built"). The YAML is the rule and the example files are its
//! tests: each rule's YAML runs on its `bad` and `good` examples, in each
//! language that the rule claims. A measure rule counts on its examples at its default
//! threshold in the same way.
//!
//! - The `bad` and `good` files exist.
//! - The lines that the rule flags in `bad` are exactly the lines that end
//!   with the expect marker.
//! - The rule flags nothing in `good`.
//!
//! It also checks that each rule folder has a registry entry, and each entry a
//! folder. The other tests break a copy of the rules, to show that each check
//! can fail.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use assert_fs::TempDir;
use assert_fs::prelude::*;
use proctor::language::Language;
use proctor::pattern::{LanguagePattern, OffendingCode, SharedUtils};
use proctor::rules::{Measure, REGISTRY, RuleKind, RuleSpec};

/// The comment that ends each line a `bad` example must flag.
const EXPECT: &str = "// proctor: expect";

fn rules_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("rules")
}

/// The folder of a rule: its slug with `_` for `-`.
fn folder(rule: &RuleSpec) -> String {
    rule.id.replace('-', "_")
}

/// Every problem that the examples show, one sentence each. No problem means
/// every rule passes.
fn example_problems(registry: &[RuleSpec], rules_dir: &Path) -> Vec<String> {
    let mut problems = registry_problems(registry, rules_dir);
    problems.extend(rule_problems(registry, rules_dir));
    problems
}

/// The problems of the rules in `registry`, each on its examples. Unlike
/// [`example_problems`], it does not compare the registry with the folders, so a
/// test of one rule's examples does not depend on the other rules.
fn rule_problems(registry: &[RuleSpec], rules_dir: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for rule in registry {
        let patterns = match rule.kind {
            RuleKind::Pattern(patterns) => patterns,
            RuleKind::Measure(measure) => {
                for &language in measure.languages {
                    problems.extend(measure_problems(rule, measure, language, rules_dir));
                }
                continue;
            }
            // The examples of a boundary rule are example repositories, which its own test file
            // runs through `proctor check` (docs/design/layers.md, "How boundary rules are tested").
            RuleKind::Boundary(_) => continue,
            RuleKind::Allow => {
                problems.push(format!(
                    "{}: the registry holds pattern, measure and boundary rules only",
                    rule.id
                ));
                continue;
            }
        };
        for language_pattern in patterns {
            problems.extend(pattern_problems(rule, language_pattern, rules_dir));
        }
    }
    problems
}

fn registry_problems(registry: &[RuleSpec], rules_dir: &Path) -> Vec<String> {
    let folders: BTreeSet<String> = fs::read_dir(rules_dir)
        .unwrap()
        .map(Result::unwrap)
        .filter(|entry| entry.file_type().unwrap().is_dir())
        .map(|entry| entry.file_name().into_string().unwrap())
        .collect();
    let entries: BTreeSet<String> = registry.iter().map(folder).collect();
    let mut problems: Vec<String> = folders
        .difference(&entries)
        .map(|name| format!("the folder src/rules/{name} has no registry entry"))
        .collect();
    problems.extend(
        registry
            .iter()
            .filter(|rule| !folders.contains(&folder(rule)))
            .map(|rule| {
                format!(
                    "{}: the folder src/rules/{} is missing",
                    rule.id,
                    folder(rule)
                )
            }),
    );
    problems
}

/// The problems of one rule in one language. The YAML is parsed once, then
/// used for both examples.
fn pattern_problems(
    rule: &RuleSpec,
    language_pattern: &LanguagePattern,
    rules_dir: &Path,
) -> Vec<String> {
    let pattern = match language_pattern.compile() {
        Ok(pattern) => pattern,
        Err(error) => return vec![format!("{}: {error}", rule.id)],
    };
    flag_problems(rule, language_pattern.language, rules_dir, |source| {
        pattern
            .find(source)
            .into_iter()
            .map(|found| found.line)
            .collect()
    })
}

/// The problems of one measure rule in one language, counted at its default threshold.
fn measure_problems(
    rule: &RuleSpec,
    measure: Measure,
    language: Language,
    rules_dir: &Path,
) -> Vec<String> {
    flag_problems(rule, language, rules_dir, |source| {
        (measure.find)(language, source, measure.default_threshold)
            .into_iter()
            .map(|measured| measured.at.line)
            .collect()
    })
}

/// The problems of the `bad` and `good` examples of `rule` in `language`, where `flagged` gives
/// the lines that the rule flags in a source.
fn flag_problems(
    rule: &RuleSpec,
    language: Language,
    rules_dir: &Path,
    flagged: impl Fn(&str) -> BTreeSet<usize>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for (name, must_flag) in [("bad", true), ("good", false)] {
        let file = example_file(rule, language, name);
        let source = match fs::read_to_string(rules_dir.join(&file)) {
            Ok(source) => source,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                problems.push(format!(
                    "{}: the rule claims {} but has no {file}",
                    rule.id,
                    language.name()
                ));
                continue;
            }
            Err(error) => {
                problems.push(format!("{}: cannot read {file}: {error}", rule.id));
                continue;
            }
        };
        let expected: BTreeSet<usize> = if must_flag {
            marked_lines(&source)
        } else {
            BTreeSet::new()
        };
        if must_flag && expected.is_empty() {
            problems.push(format!("{}: {file} has no line marked `{EXPECT}`", rule.id));
        }
        let flagged = flagged(&source);
        problems.extend(
            expected
                .difference(&flagged)
                .map(|line| format!("{}: {file}:{line} is marked but not flagged", rule.id)),
        );
        problems.extend(
            flagged
                .difference(&expected)
                .map(|line| format!("{}: {file}:{line} is flagged but not marked", rule.id)),
        );
    }
    problems
}

fn example_file(rule: &RuleSpec, language: Language, name: &str) -> String {
    format!(
        "{}/examples/{}/{name}.{}",
        folder(rule),
        language.name(),
        // The first extension of a language is the one its example files use.
        language.extensions()[0]
    )
}

/// The numbers, from 1, of the lines that end with the expect marker.
fn marked_lines(source: &str) -> BTreeSet<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.trim_end().ends_with(EXPECT))
        .map(|(index, _)| index + 1)
        .collect()
}

/// A copy of the rules folder, to break without a change to the real one.
fn copy_of_rules() -> TempDir {
    let copy = TempDir::new().unwrap();
    copy.copy_from(rules_dir(), &["**"]).unwrap();
    copy
}

const R1_BAD: &str = "no_swallowed_error/examples/rust/bad.rs";
const R1_GOOD: &str = "no_swallowed_error/examples/rust/good.rs";

#[test]
fn every_rule_flags_exactly_the_marked_lines_of_its_examples() {
    let problems = example_problems(REGISTRY, &rules_dir());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn a_rule_that_claims_a_language_with_no_bad_example_fails() {
    let copy = copy_of_rules();
    fs::remove_file(copy.child(R1_BAD)).unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        [
            "no-swallowed-error: the rule claims rust but has no no_swallowed_error/examples/rust/bad.rs"
        ]
    );
}

#[test]
fn a_rule_that_claims_a_language_with_no_good_example_fails() {
    let copy = copy_of_rules();
    fs::remove_file(copy.child(R1_GOOD)).unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        [
            "no-swallowed-error: the rule claims rust but has no no_swallowed_error/examples/rust/good.rs"
        ]
    );
}

#[test]
fn an_example_that_cannot_be_read_fails_with_the_read_error_not_a_missing_file() {
    let copy = copy_of_rules();
    // A file that is not UTF-8 exists, so the error is not "not found".
    fs::write(copy.child(R1_BAD).path(), [0xff, 0xfe, b'\n']).unwrap();

    let problems = example_problems(REGISTRY, copy.path());

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with(
            "no-swallowed-error: cannot read no_swallowed_error/examples/rust/bad.rs: "
        ),
        "{problems:?}"
    );
    assert!(problems[0].contains("UTF-8"), "{problems:?}");
}

#[test]
fn a_bad_example_with_no_marked_line_fails() {
    let copy = copy_of_rules();
    copy.child(R1_BAD).write_str("fn fine() {}\n").unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        [
            "no-swallowed-error: no_swallowed_error/examples/rust/bad.rs has no line marked `// proctor: expect`"
        ]
    );
}

#[test]
fn a_finding_on_an_unmarked_line_of_the_bad_example_fails() {
    let copy = copy_of_rules();
    copy.child(R1_BAD)
        .write_str(
            "fn one(r: Result<(), E>) {\n    if let Err(_) = r {} // proctor: expect\n}\n\
             fn two(r: Result<(), E>) {\n    if let Err(_) = r {}\n}\n",
        )
        .unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        ["no-swallowed-error: no_swallowed_error/examples/rust/bad.rs:5 is flagged but not marked"]
    );
}

#[test]
fn a_marked_line_of_the_bad_example_with_no_finding_fails() {
    let copy = copy_of_rules();
    copy.child(R1_BAD)
        .write_str(
            "fn one(r: Result<(), E>) {\n    if let Err(_) = r {} // proctor: expect\n}\n\
             fn two(r: Result<(), E>) -> Result<(), E> {\n    r?; // proctor: expect\n    Ok(())\n}\n",
        )
        .unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        ["no-swallowed-error: no_swallowed_error/examples/rust/bad.rs:5 is marked but not flagged"]
    );
}

#[test]
fn a_finding_in_the_good_example_fails() {
    let copy = copy_of_rules();
    copy.child(R1_GOOD)
        .write_str("fn fine() {}\nfn swallows(r: Result<(), E>) {\n    r.ok();\n}\n")
        .unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        [
            "no-swallowed-error: no_swallowed_error/examples/rust/good.rs:3 is flagged but not marked"
        ]
    );
}

#[test]
fn a_rule_folder_with_no_registry_entry_fails() {
    let copy = copy_of_rules();
    copy.child("stray_rule").create_dir_all().unwrap();

    assert_eq!(
        example_problems(REGISTRY, copy.path()),
        ["the folder src/rules/stray_rule has no registry entry"]
    );
}

#[test]
fn a_registry_entry_with_no_rule_folder_fails() {
    let registry = [RuleSpec {
        id: "ghost-rule",
        kind: RuleKind::Pattern(&[]),
        ..REGISTRY[0]
    }];
    // A rules folder that holds the folder of R1 only, so a later rule does not change the answer.
    let only_r1 = TempDir::new().unwrap();
    only_r1
        .child("no_swallowed_error")
        .copy_from(rules_dir().join("no_swallowed_error"), &["**"])
        .unwrap();

    assert_eq!(
        registry_problems(&registry, only_r1.path()),
        [
            "the folder src/rules/no_swallowed_error has no registry entry",
            "ghost-rule: the folder src/rules/ghost_rule is missing",
        ]
    );
}

#[test]
fn a_registry_entry_that_is_not_a_pattern_rule_fails() {
    let registry = [RuleSpec {
        kind: RuleKind::Allow,
        ..REGISTRY[0]
    }];

    assert_eq!(
        rule_problems(&registry, &rules_dir()),
        ["no-swallowed-error: the registry holds pattern, measure and boundary rules only"]
    );
}

/// The problems of R1 with its Rust YAML replaced by `yaml`.
fn problems_with_rust_yaml(yaml: &'static str) -> Vec<String> {
    problems_with_yaml(Language::Rust, yaml)
}

/// The problems of R1 when `yaml` is its only pattern, for `language`.
fn problems_with_yaml(language: Language, yaml: &'static str) -> Vec<String> {
    let patterns: &'static [LanguagePattern] = Box::leak(Box::new([LanguagePattern {
        language,
        yaml,
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }]));
    let registry = [RuleSpec {
        kind: RuleKind::Pattern(patterns),
        ..REGISTRY[0]
    }];
    rule_problems(&registry, &rules_dir())
}

#[test]
fn a_yaml_that_is_not_yaml_fails() {
    let problems = problems_with_rust_yaml("rule: { kind: [");

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("no-swallowed-error: the rust pattern does not parse: "),
        "{problems:?}"
    );
}

#[test]
fn a_yaml_with_a_key_that_is_not_part_of_a_shape_fails() {
    let problems =
        problems_with_rust_yaml("message: words belong in rule.rs\nrule:\n  kind: match_arm\n");

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("no-swallowed-error: the rust pattern does not parse: ")
            && problems[0].contains("message"),
        "{problems:?}"
    );
}

#[test]
fn a_yaml_with_a_rule_that_ast_grep_refuses_fails() {
    let problems = problems_with_rust_yaml("rule:\n  kind: no_such_node_kind\n");

    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(
        problems[0].starts_with("no-swallowed-error: the rust pattern does not parse: ")
            && problems[0].contains("no_such_node_kind"),
        "{problems:?}"
    );
}

#[test]
fn a_java_pattern_that_finds_nothing_leaves_every_marked_line_of_the_java_bad_example_unflagged() {
    let problems = problems_with_yaml(
        Language::Java,
        "rule:\n  kind: catch_clause\n  regex: '^never$'\n",
    );

    assert_eq!(problems.len(), 11, "{problems:?}");
    assert_eq!(
        problems[0],
        "no-swallowed-error: no_swallowed_error/examples/java/bad.java:12 is marked but not flagged"
    );
    assert!(
        problems
            .iter()
            .all(|problem| problem.ends_with("is marked but not flagged")),
        "{problems:?}"
    );
}

#[test]
fn a_typescript_pattern_that_finds_nothing_leaves_every_marked_line_of_the_typescript_bad_example_unflagged()
 {
    let problems = problems_with_yaml(
        Language::TypeScript,
        "rule:\n  kind: catch_clause\n  regex: '^never$'\n",
    );

    assert_eq!(problems.len(), 18, "{problems:?}");
    assert_eq!(
        problems[0],
        "no-swallowed-error: no_swallowed_error/examples/typescript/bad.ts:14 is marked but not flagged"
    );
    assert!(
        problems
            .iter()
            .all(|problem| problem.ends_with("is marked but not flagged")),
        "{problems:?}"
    );
}

#[test]
fn a_tsx_pattern_that_finds_nothing_leaves_every_marked_line_of_the_tsx_bad_example_unflagged() {
    let problems = problems_with_yaml(
        Language::Tsx,
        "rule:\n  kind: catch_clause\n  regex: '^never$'\n",
    );

    assert_eq!(problems.len(), 3, "{problems:?}");
    assert_eq!(
        problems[0],
        "no-swallowed-error: no_swallowed_error/examples/tsx/bad.tsx:18 is marked but not flagged"
    );
}

#[test]
fn a_csharp_pattern_that_finds_nothing_leaves_every_marked_line_of_the_csharp_bad_example_unflagged()
 {
    let problems = problems_with_yaml(
        Language::CSharp,
        "rule:\n  kind: catch_clause\n  regex: '^never$'\n",
    );

    assert_eq!(problems.len(), 14, "{problems:?}");
    assert_eq!(
        problems[0],
        "no-swallowed-error: no_swallowed_error/examples/csharp/bad.cs:17 is marked but not flagged"
    );
    assert!(
        problems
            .iter()
            .all(|problem| problem.ends_with("is marked but not flagged")),
        "{problems:?}"
    );
}

#[test]
fn a_csharp_pattern_that_flags_every_catch_flags_the_csharp_good_example() {
    let problems = problems_with_yaml(Language::CSharp, "rule:\n  kind: catch_clause\n");

    assert!(
        problems.contains(
            &"no-swallowed-error: no_swallowed_error/examples/csharp/good.cs:15 is flagged but not marked"
                .to_owned()
        ),
        "{problems:?}"
    );
}

#[test]
fn a_typescript_pattern_that_flags_every_catch_flags_the_typescript_good_example() {
    let problems = problems_with_yaml(Language::TypeScript, "rule:\n  kind: catch_clause\n");

    assert!(
        problems.contains(
            &"no-swallowed-error: no_swallowed_error/examples/typescript/good.ts:12 is flagged but not marked"
                .to_owned()
        ),
        "{problems:?}"
    );
}

#[test]
fn a_java_pattern_that_flags_every_catch_flags_the_java_good_example() {
    let problems = problems_with_yaml(Language::Java, "rule:\n  kind: catch_clause\n");

    assert!(
        problems.contains(
            &"no-swallowed-error: no_swallowed_error/examples/java/good.java:14 is flagged but not marked"
                .to_owned()
        ),
        "{problems:?}"
    );
}

/// R1's TypeScript YAML with the block that does nothing (`drops-the-error`)
/// cut down to a block with no child but its braces: an empty body, and not a
/// body that holds only comments or logging.
fn typescript_yaml_for_empty_bodies_only() -> &'static str {
    let yaml = include_str!("../src/rules/no_swallowed_error/typescript.yml");
    let start = yaml.find("        not:\n          any:\n").unwrap();
    let end = yaml.find("  # A function that does nothing").unwrap();
    let cut = format!(
        "{}        not:\n          regex: '^[{{}}]$'\n{}",
        &yaml[..start],
        &yaml[end..]
    );
    Box::leak(cut.into_boxed_str())
}

#[test]
fn the_typescript_examples_hold_a_catch_with_a_truly_empty_body() {
    // A truly empty body is the only body that this YAML flags. A marker that
    // sits inside the braces is a comment in the body, and the body is no longer empty.
    let pattern = LanguagePattern {
        language: Language::TypeScript,
        yaml: typescript_yaml_for_empty_bodies_only(),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }
    .compile()
    .unwrap();
    let tsx_pattern = LanguagePattern {
        language: Language::Tsx,
        yaml: typescript_yaml_for_empty_bodies_only(),
        offending_code: OffendingCode::Matched,
        shared_utils: None,
    }
    .compile()
    .unwrap();

    for (file, pattern, empty_catches) in [
        ("typescript/bad.ts", &pattern, 3),
        ("tsx/bad.tsx", &tsx_pattern, 1),
    ] {
        let source =
            fs::read_to_string(rules_dir().join("no_swallowed_error/examples").join(file)).unwrap();
        let flagged: BTreeSet<usize> = pattern
            .find(&source)
            .into_iter()
            .filter(|found| {
                source
                    .lines()
                    .nth(found.line - 1)
                    .unwrap()
                    .contains("catch (")
            })
            .map(|found| found.line)
            .collect();
        let marked = marked_lines(&source);

        assert!(flagged.is_subset(&marked), "{file}: {flagged:?}");
        assert_eq!(flagged.len(), empty_catches, "{file}: {flagged:?}");
    }
}

/// The shared file of import gates `shared`, with the entry `gate` turned off: the entry stays,
/// and matches nothing, so each rule that uses it still compiles.
fn shared_with_gate_off(shared: SharedUtils, gate: &str) -> SharedUtils {
    let key = format!("  {gate}:");
    let mut yaml = String::new();
    let mut in_entry = false;
    for line in shared.yaml.lines() {
        if in_entry && line.starts_with("    ") {
            continue;
        }
        in_entry = line == key;
        yaml.push_str(line);
        yaml.push('\n');
        if in_entry {
            yaml.push_str("    not:\n      pattern: $A\n");
        }
    }
    assert!(
        yaml != shared.yaml,
        "the shared file of {} has no entry {gate}",
        shared.path
    );
    SharedUtils {
        path: shared.path,
        yaml: Box::leak(yaml.into_boxed_str()),
    }
}

/// The problems of the examples of the rule `rule_id` in `language` when the gate `gate` of its
/// shared file of import gates is turned off.
fn problems_with_gate_off(rule_id: &str, language: Language, gate: &str) -> Vec<String> {
    let rule = REGISTRY.iter().find(|rule| rule.id == rule_id).unwrap();
    assert!(
        matches!(rule.kind, RuleKind::Pattern(_)),
        "{rule_id} is not a pattern rule"
    );
    let RuleKind::Pattern(patterns) = rule.kind else {
        unreachable!("the assertion above holds")
    };
    let own = patterns
        .iter()
        .find(|pattern| pattern.language == language)
        .unwrap();
    let shared = own.shared_utils.unwrap();
    let changed = LanguagePattern {
        shared_utils: Some(shared_with_gate_off(shared, gate)),
        ..*own
    };
    pattern_problems(rule, &changed, &rules_dir())
}

#[test]
fn a_library_that_the_shared_gates_lose_fails_the_examples_of_both_rules_that_use_them() {
    // "One list": D1 `no-query-in-loop` and D2 `no-sql-string-concatenation` read the same gate
    // of the same file (docs/design/data-access.md, "How we'll know it works", test 8). A library
    // that the file stops counting is a library whose marked lines no rule flags any more.
    for (language, gate) in [
        (Language::Java, "gate-neo4j-driver"),
        (Language::CSharp, "gate-dapper"),
        (Language::TypeScript, "gate-knex"),
        (Language::Rust, "gate-diesel"),
    ] {
        for rule_id in ["no-query-in-loop", "no-sql-string-concatenation"] {
            let problems = problems_with_gate_off(rule_id, language, gate);

            assert!(
                !problems.is_empty()
                    && problems
                        .iter()
                        .all(|problem| problem.ends_with(" is marked but not flagged")),
                "{rule_id} in {} with {gate} off: {problems:?}",
                language.name()
            );
        }
    }
}
