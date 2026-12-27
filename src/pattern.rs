//! Pattern rules: the shape of a rule in one language, written in ast-grep's
//! YAML, and its matches in a source file (docs/design/pattern-rules.md).
//!
//! A YAML is parsed once, by [`LanguagePattern::compile`]. The [`Pattern`] it
//! gives is then used for each file.

use std::collections::{HashMap, HashSet};
use std::fmt;

use ast_grep_config::{DeserializeEnv, RuleCore, SerializableRule, SerializableRuleCore};
use ast_grep_core::matcher::MatcherExt;
use ast_grep_core::{Doc, Node, NodeMatch};
use ast_grep_language::LanguageExt;
use serde::Deserialize;

use crate::language::Language;

/// What a finding's fingerprint holds as the offending code of a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OffendingCode {
    /// The text of the matched node.
    Matched,
    /// The text of the call that the matched node is the method word of, when
    /// it is one: the finding starts at the word, as the word `catch` of a
    /// promise `.catch(..)`, but the fingerprint holds the whole call, with its
    /// receiver and its arguments (docs/design/check-engine.md, "The
    /// fingerprint"). A match that is not the method word of a call, and a
    /// language with no such call shape, keep the matched text.
    EnclosingCall,
}

/// The shape of a rule in one language: ast-grep YAML, built into the binary.
#[derive(Debug, Clone, Copy)]
pub struct LanguagePattern {
    pub language: Language,
    pub yaml: &'static str,
    /// What the fingerprint holds as the offending code. The rule decides: no
    /// language and no word makes a match fingerprint a whole call by itself.
    pub offending_code: OffendingCode,
    /// A file of `utils` that more than one pattern uses, such as the import gates of the
    /// database libraries (docs/design/data-access.md, "One list in one place"). Its entries
    /// join the pattern's own `utils`. `None` for a pattern that uses only its own.
    pub shared_utils: Option<SharedUtils>,
}

/// A YAML file that holds only `utils`, built into the binary, and the path of that file in
/// the repository. `include_str!` gives only the text, so the rule writes the path beside it,
/// and an error in the file names the file.
#[derive(Debug, Clone, Copy)]
pub struct SharedUtils {
    pub path: &'static str,
    pub yaml: &'static str,
}

/// The keys that a pattern YAML can hold. The language comes from the
/// [`LanguagePattern`], and the words of a finding come from the rule, so the
/// YAML holds the shape only. Any other key is an error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Shape {
    /// The shape to find.
    rule: SerializableRule,
    /// Named parts of the shape, which `rule` and `imported` use with `matches`.
    utils: Option<HashMap<String, SerializableRule>>,
    /// Calls of a name that the file gives, such as an import's local name.
    imported: Option<Imported>,
}

/// A shape that depends on names that the file itself gives, such as the
/// local name of an import. The names are read once for each file, so a rule
/// that depends on an import costs the size of the file, not the size of the
/// file for each call.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Imported {
    /// Matches the nodes whose text is a name that the file gives. It is
    /// matched once for each file.
    names: SerializableRule,
    /// Matches a use of a name, and captures that name as `$NAME`. A match
    /// counts only when the text of `$NAME` is one of the names found.
    uses: SerializableRule,
}

/// The keys that a file of [`SharedUtils`] can hold: `utils` only, because the
/// rules that use the file give their own shapes. Any other key is an error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SharedShape {
    utils: HashMap<String, SerializableRule>,
}

impl SharedUtils {
    /// The entries of the file and `own`, the entries of a pattern's own YAML, in one
    /// map.
    ///
    /// The file is checked alone against the grammar of `language` first, so an error
    /// in it names the file, also for an entry that no rule uses. The file cannot use
    /// an entry of a rule.
    fn joined_with(
        self,
        own: Option<HashMap<String, SerializableRule>>,
        language: Language,
    ) -> Result<HashMap<String, SerializableRule>, String> {
        let in_file = |reason: String| format!("{}: {reason}", self.path);
        let shape: SharedShape =
            ast_grep_config::from_str(self.yaml).map_err(|e| in_file(e.to_string()))?;
        DeserializeEnv::new(language.grammar())
            .with_utils(&shape.utils)
            .map(drop)
            .map_err(|e| in_file(error_chain(&e)))?;
        let own = own.unwrap_or_default();
        let mut both: Vec<&String> = own
            .keys()
            .filter(|name| shape.utils.contains_key(*name))
            .collect();
        if !both.is_empty() {
            both.sort();
            let names: Vec<String> = both.iter().map(|name| format!("`{name}`")).collect();
            return Err(format!(
                "{} and the pattern both define {}",
                self.path,
                names.join(", ")
            ));
        }
        let mut utils = shape.utils;
        utils.extend(own);
        Ok(utils)
    }
}

/// A YAML that ast-grep cannot parse. This is a defect in proctor, not in the
/// code under check.
#[derive(Debug)]
pub struct PatternError {
    language: Language,
    reason: String,
}

impl fmt::Display for PatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the {} pattern does not parse: {}",
            self.language.name(),
            self.reason
        )
    }
}

impl std::error::Error for PatternError {}

/// A parsed pattern, ready to find its matches in source files.
#[expect(
    missing_debug_implementations,
    reason = "ast-grep's RuleCore has no Debug, and no reader needs the text of a pattern"
)]
pub struct Pattern {
    language: Language,
    offending_code: OffendingCode,
    matcher: RuleCore,
    imported: Option<ImportedMatchers>,
}

/// The parsed [`Imported`].
struct ImportedMatchers {
    names: RuleCore,
    uses: RuleCore,
}

/// Where a match starts in a source file, and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The line, counted from 1.
    pub line: usize,
    /// The column, counted from 1 in characters.
    pub column: usize,
    /// How many characters of the first line the match covers. At least 1.
    pub width: usize,
    /// The text of the offending code, for the fingerprint. It is the matched
    /// code, or the whole call when the pattern asks for it
    /// ([`OffendingCode::EnclosingCall`]).
    pub code: String,
    /// The name of the innermost function that holds the match, or `None` when
    /// no function holds it.
    pub function: Option<String>,
}

impl LanguagePattern {
    /// Parse the YAML into a pattern.
    ///
    /// # Errors
    ///
    /// A [`PatternError`] when the YAML is not valid YAML, holds a key that is
    /// not part of a shape, or holds a rule that ast-grep refuses; and when the
    /// shared file has the same faults, or defines an entry that the YAML also
    /// defines. An error in the shared file names its path.
    pub fn compile(&self) -> Result<Pattern, PatternError> {
        let error = |reason: String| PatternError {
            language: self.language,
            reason,
        };
        let shape: Shape =
            ast_grep_config::from_str(self.yaml).map_err(|e| error(e.to_string()))?;
        let utils = match self.shared_utils {
            None => shape.utils,
            Some(shared) => Some(
                shared
                    .joined_with(shape.utils, self.language)
                    .map_err(error)?,
            ),
        };
        let matcher_of = |rule: SerializableRule| -> Result<RuleCore, PatternError> {
            SerializableRuleCore {
                rule,
                constraints: None,
                utils: utils.clone(),
                transform: None,
            }
            .get_matcher(DeserializeEnv::new(self.language.grammar()))
            .map_err(|e| error(error_chain(&e)))
        };
        let matcher = matcher_of(shape.rule)?;
        let imported = shape
            .imported
            .map(|imported| -> Result<ImportedMatchers, PatternError> {
                Ok(ImportedMatchers {
                    names: matcher_of(imported.names)?,
                    uses: matcher_of(imported.uses)?,
                })
            })
            .transpose()?;
        Ok(Pattern {
            language: self.language,
            offending_code: self.offending_code,
            matcher,
            imported,
        })
    }
}

impl Pattern {
    /// Every place in `source` where the shape starts, in source order.
    #[must_use]
    pub fn find(&self, source: &str) -> Vec<Match> {
        let root = self.language.grammar().ast_grep(source);
        let top = root.root();
        let names = self.imported.as_ref().map(|imported| {
            top.find_all(&imported.names)
                .map(|found| found.text().into_owned())
                .collect::<HashSet<String>>()
        });
        top.dfs()
            .filter_map(|node| {
                self.matcher
                    .match_node(node.clone())
                    .or_else(|| self.use_of_name(node, names.as_ref()))
            })
            .map(|found| {
                let start = found.start_pos();
                let function = self.language.enclosing_function(found.get_node());
                Match {
                    line: start.line() + 1,
                    column: start.column(found.get_node()) + 1,
                    width: first_line_width(&found.text()),
                    code: self.code_of(found.get_node()),
                    function,
                }
            })
            .collect()
    }
}

impl Pattern {
    /// `node` as a match of `uses`, when it uses one of `names`.
    fn use_of_name<'tree, D: Doc>(
        &self,
        node: Node<'tree, D>,
        names: Option<&HashSet<String>>,
    ) -> Option<NodeMatch<'tree, D>> {
        let found = self.imported.as_ref()?.uses.match_node(node)?;
        let used = found.get_env().get_match("NAME")?.text();
        names?.contains(used.as_ref()).then_some(found)
    }

    /// The offending code of a match that starts at `node`.
    fn code_of<D: Doc>(&self, node: &Node<'_, D>) -> String {
        let call = match self.offending_code {
            OffendingCode::Matched => None,
            OffendingCode::EnclosingCall => self.language.call_of_method_word(node),
        };
        call.as_ref().unwrap_or(node).text().into_owned()
    }
}

/// The characters of the first line of `code`, and at least 1, so that a span is never empty.
pub(crate) fn first_line_width(code: &str) -> usize {
    code.lines()
        .next()
        .map_or(0, |line| line.chars().count())
        .max(1)
}

/// The error and each of its causes, joined, because ast-grep puts the detail
/// of a rule error in its source.
fn error_chain(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(inner) = cause {
        text.push_str(": ");
        text.push_str(&inner.to_string());
        cause = inner.source();
    }
    text
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: `Pattern::find` reads a source text and
    //! returns matches. The fingerprint code of a match has no output of its own
    //! that a test of the binary can reach with a second rule.

    use super::*;

    /// The word of a method call, as a shape that a later rule can have.
    const METHOD_WORD: &str = "rule:\n  kind: property_identifier\n  regex: '^then$'\n  inside:\n    kind: member_expression\n    inside:\n      kind: call_expression\n";

    #[test]
    fn a_typescript_method_call_word_fingerprints_the_word_unless_its_rule_asks_for_the_call() {
        let source = "job.then(() => done());\n";

        for language in [Language::TypeScript, Language::Tsx] {
            let pattern = LanguagePattern {
                language,
                yaml: METHOD_WORD,
                offending_code: OffendingCode::Matched,
                shared_utils: None,
            }
            .compile()
            .unwrap();

            let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

            assert_eq!(codes, ["then"], "{language:?}");
        }
    }

    /// Calls of a name that the file imports from `lib` with `as`, and nothing else.
    const IMPORTED_CALLS: &str = "rule:\n  kind: call_expression\n  pattern: only()\nimported:\n  names:\n    kind: identifier\n    inside:\n      field: alias\n      kind: import_specifier\n  uses:\n    kind: call_expression\n    pattern: $NAME($$$)\n";

    #[test]
    fn a_call_of_an_imported_alias_matches_and_a_call_of_another_name_does_not() {
        let source = "import { a as nap } from \"lib\";\nnap(1);\nother(2);\nonly();\n";
        let pattern = LanguagePattern {
            language: Language::TypeScript,
            yaml: IMPORTED_CALLS,
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        }
        .compile()
        .unwrap();

        let lines: Vec<usize> = pattern.find(source).into_iter().map(|m| m.line).collect();

        assert_eq!(lines, [2, 4]);
    }

    #[test]
    fn a_file_with_no_imported_name_matches_no_use() {
        let source = "nap(1);\nonly();\n";
        let pattern = LanguagePattern {
            language: Language::TypeScript,
            yaml: IMPORTED_CALLS,
            offending_code: OffendingCode::Matched,
            shared_utils: None,
        }
        .compile()
        .unwrap();

        let lines: Vec<usize> = pattern.find(source).into_iter().map(|m| m.line).collect();

        assert_eq!(lines, [2]);
    }

    #[test]
    fn a_pattern_that_asks_for_the_call_fingerprints_the_whole_call_of_a_method_word() {
        let source = "job.then(() => done());\n";

        for language in [Language::TypeScript, Language::Tsx] {
            let pattern = LanguagePattern {
                language,
                yaml: METHOD_WORD,
                offending_code: OffendingCode::EnclosingCall,
                shared_utils: None,
            }
            .compile()
            .unwrap();

            let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

            assert_eq!(codes, ["job.then(() => done())"], "{language:?}");
        }
    }

    /// The codes of the matches of `yaml` in `source`, with the fingerprint of the whole call.
    fn call_codes(language: Language, yaml: &'static str, source: &str) -> Vec<String> {
        LanguagePattern {
            language,
            yaml,
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        }
        .compile()
        .unwrap()
        .find(source)
        .into_iter()
        .map(|m| m.code)
        .collect()
    }

    #[test]
    fn a_java_method_name_fingerprints_the_whole_method_invocation_and_a_declared_name_or_receiver_does_not()
     {
        // The method is named as the call is, so a name that is not the name of a method
        // invocation is in the source too.
        let source = "class A { void findById() { orders.findById(id); int n = orders.size; } }\n";

        let name = call_codes(
            Language::Java,
            "rule:\n  kind: identifier\n  regex: '^findById$'\n",
            source,
        );
        let receiver = call_codes(
            Language::Java,
            "rule:\n  kind: identifier\n  regex: '^orders$'\n",
            source,
        );
        let field = call_codes(
            Language::Java,
            "rule:\n  kind: identifier\n  regex: '^size$'\n",
            source,
        );

        assert_eq!(name, ["findById", "orders.findById(id)"]);
        assert_eq!(receiver, ["orders", "orders"]);
        assert_eq!(field, ["size"]);
    }

    #[test]
    fn a_csharp_member_name_fingerprints_the_whole_invocation_only_when_the_member_is_called() {
        let source = "class A { void F() { orders.FindById(id); var n = orders.Count; Run(orders.Count); } }\n";

        let called = call_codes(
            Language::CSharp,
            "rule:\n  kind: identifier\n  regex: '^FindById$'\n",
            source,
        );
        let read = call_codes(
            Language::CSharp,
            "rule:\n  kind: identifier\n  regex: '^Count$'\n",
            source,
        );
        let receiver = call_codes(
            Language::CSharp,
            "rule:\n  kind: identifier\n  regex: '^orders$'\n",
            source,
        );

        assert_eq!(called, ["orders.FindById(id)"]);
        assert_eq!(read, ["Count", "Count"]);
        assert_eq!(receiver, ["orders", "orders", "orders"]);
    }

    #[test]
    fn a_rust_method_name_fingerprints_the_whole_call_and_a_field_read_does_not() {
        let source = "fn f() { pool.fetch_one(x); let n = pool.size; run(pool.size); }\n";

        let called = call_codes(
            Language::Rust,
            "rule:\n  kind: field_identifier\n  regex: '^fetch_one$'\n",
            source,
        );
        let read = call_codes(
            Language::Rust,
            "rule:\n  kind: field_identifier\n  regex: '^size$'\n",
            source,
        );

        assert_eq!(called, ["pool.fetch_one(x)"]);
        assert_eq!(read, ["size", "size"]);
    }

    #[test]
    fn a_match_that_is_not_a_method_word_keeps_its_own_text_even_when_the_call_is_asked_for() {
        let source = "try { run(); } catch (e) {}\n";
        let pattern = LanguagePattern {
            language: Language::TypeScript,
            yaml: "rule:\n  kind: catch_clause\n",
            offending_code: OffendingCode::EnclosingCall,
            shared_utils: None,
        }
        .compile()
        .unwrap();

        let codes: Vec<String> = pattern.find(source).into_iter().map(|m| m.code).collect();

        assert_eq!(codes, ["catch (e) {}"]);
    }

    /// The path that the shared files of these tests give. No file is read from it.
    const SHARED_PATH: &str = "src/rules/example/imports/typescript.yml";

    /// A shared file with one entry: the word `then` of a method call.
    const SHARED_THEN: &str =
        "utils:\n  then-word:\n    kind: property_identifier\n    regex: '^then$'\n";

    /// A pattern in TypeScript with `yaml` as its own YAML and `shared` as its shared file.
    fn with_shared(yaml: &'static str, shared: &'static str) -> LanguagePattern {
        LanguagePattern {
            language: Language::TypeScript,
            yaml,
            offending_code: OffendingCode::Matched,
            shared_utils: Some(SharedUtils {
                path: SHARED_PATH,
                yaml: shared,
            }),
        }
    }

    /// The text of the error of a pattern that must not compile.
    fn compile_error(pattern: LanguagePattern) -> String {
        match pattern.compile() {
            Ok(_) => panic!("the pattern compiles"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_rule_finds_what_a_shared_entry_matches_together_with_an_entry_of_its_own() {
        let source = "job.then(a);\njob.done(b);\nother.then(c);\n";
        let yaml = "rule:\n  all:\n    - matches: then-word\n    - matches: on-job\nutils:\n  on-job:\n    inside:\n      kind: member_expression\n      has:\n        field: object\n        regex: '^job$'\n";

        let lines: Vec<usize> = with_shared(yaml, SHARED_THEN)
            .compile()
            .unwrap()
            .find(source)
            .into_iter()
            .map(|m| m.line)
            .collect();

        assert_eq!(lines, [1]);
    }

    #[test]
    fn a_rule_with_no_utils_of_its_own_finds_what_a_shared_entry_matches() {
        let source = "job.then(a);\njob.done(b);\n";

        let lines: Vec<usize> = with_shared("rule:\n  matches: then-word\n", SHARED_THEN)
            .compile()
            .unwrap()
            .find(source)
            .into_iter()
            .map(|m| m.line)
            .collect();

        assert_eq!(lines, [1]);
    }

    #[test]
    fn an_entry_that_the_rule_and_the_shared_file_both_define_is_an_error_that_names_the_file_and_the_entry()
     {
        let yaml = "rule:\n  matches: then-word\nutils:\n  then-word:\n    kind: identifier\n";

        assert_eq!(
            compile_error(with_shared(yaml, SHARED_THEN)),
            "the typescript pattern does not parse: \
             src/rules/example/imports/typescript.yml and the pattern both define `then-word`"
        );
    }

    #[test]
    fn a_shared_file_that_is_not_yaml_is_an_error_that_names_the_file() {
        let error = compile_error(with_shared(
            "rule:\n  kind: identifier\n",
            "utils: { then-word: [",
        ));

        assert!(
            error.starts_with(
                "the typescript pattern does not parse: src/rules/example/imports/typescript.yml: "
            ),
            "{error}"
        );
    }

    #[test]
    fn a_shared_file_with_a_key_other_than_utils_is_an_error_that_names_the_file_and_the_key() {
        let error = compile_error(with_shared(
            "rule:\n  kind: identifier\n",
            "rule:\n  kind: identifier\nutils:\n  then-word:\n    kind: identifier\n",
        ));

        assert!(
            error.starts_with(
                "the typescript pattern does not parse: src/rules/example/imports/typescript.yml: "
            ) && error.contains("unknown field `rule`"),
            "{error}"
        );
    }

    #[test]
    fn a_shared_entry_that_ast_grep_refuses_is_an_error_that_names_the_file_even_when_no_rule_uses_it()
     {
        let error = compile_error(with_shared(
            "rule:\n  kind: identifier\n",
            "utils:\n  broken:\n    kind: no_such_node_kind\n",
        ));

        assert!(
            error.starts_with(
                "the typescript pattern does not parse: src/rules/example/imports/typescript.yml: "
            ) && error.contains("no_such_node_kind"),
            "{error}"
        );
    }
}
