//! The name, words, default threshold and count of X1 `no-long-parameter-list`
//! (docs/design/size-limits.md, "X1 `no-long-parameter-list`"). It is a measure rule: it has no
//! YAML. The tables below name, for each language, the declarations that are counted, and the
//! code under them counts the parameters of each one, as "What one parameter is" says.

use std::collections::HashSet;

use ast_grep_core::{Doc, Node};
use ast_grep_language::LanguageExt;

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{Match, first_line_width};
use crate::rules::{AgentWords, COMPLEXITY, Measure, Measured, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-long-parameter-list",
    code: "X1",
    summary: "a function with more parameters than the limit is hard to call correctly, and changes each time it needs more data",
    message: "this function takes {count} parameters, past the limit of {limit}",
    fix: "group the parameters that travel together into one type, or split the function",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "this function takes {count} parameters, and the limit is {limit}",
        fix: "group the parameters that travel together into one type, or split the function; if the signature is fixed by code you can't change, say so in your report",
    },
    membership: Some(Membership {
        pack: COMPLEXITY,
        edition: 1,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Measure(Measure {
        // From Code Complete: "Limit the number of a routine's parameters to about seven."
        default_threshold: 7,
        limit_is: "the most parameters a function may take",
        count_gap: "count",
        languages: Language::ALL,
        find,
    }),
};

/// Where a declaration of a kind is counted.
#[derive(Debug, Clone, Copy)]
enum Place {
    /// Wherever it is.
    Anywhere,
    /// Only as a child of a node of one of these kinds: a lambda that is the value of a
    /// variable or a field, or a method of a class and not of an object literal.
    In(&'static [&'static str]),
    /// Only the first of its name among the children of a node of one of these kinds: the
    /// overloads of an interface's method are counted once, at the first.
    FirstOfNameIn(&'static [&'static str]),
}

/// The node that names a declaration, where its finding starts.
#[derive(Debug, Clone, Copy)]
enum Named {
    /// The declaration's own `name` field.
    Itself,
    /// The field of this name of the declaration's parent: the variable or the field that
    /// holds a lambda.
    ByHolder(&'static str),
}

/// One kind of declaration that the rule counts, the place where it counts, and its name.
#[derive(Debug, Clone, Copy)]
struct Declaration {
    kind: &'static str,
    place: Place,
    named: Named,
}

const fn anywhere(kind: &'static str) -> Declaration {
    Declaration {
        kind,
        place: Place::Anywhere,
        named: Named::Itself,
    }
}

/// A lambda in a node of one of the kinds `holders`, named by the holder's field `name`.
const fn held(
    kind: &'static str,
    holders: &'static [&'static str],
    name: &'static str,
) -> Declaration {
    Declaration {
        kind,
        place: Place::In(holders),
        named: Named::ByHolder(name),
    }
}

/// The declarations counted in Rust: a `fn` anywhere, a trait's method with no body, and a
/// closure that is the value of a `let`. [`not_counted`] takes out a `fn` of a trait's `impl`,
/// of an `extern` block, and an `extern` `fn`.
const RUST: &[Declaration] = &[
    anywhere("function_item"),
    anywhere("function_signature_item"),
    held("closure_expression", &["let_declaration"], "pattern"),
];

/// The declarations counted in Java: a method, a constructor, and a lambda that is the value
/// of a variable or a field. [`not_counted`] takes out a method marked `@Override` and a
/// `native` method.
const JAVA: &[Declaration] = &[
    anywhere("method_declaration"),
    anywhere("constructor_declaration"),
    held("lambda_expression", &["variable_declarator"], "name"),
];

/// The declarations counted in C#: a method, a constructor, a local function, a delegate, the
/// primary constructor of a class or a struct, and a lambda that is the value of a variable or
/// a field. A class or a struct with no parameter list is no declaration of a list.
/// [`not_counted`] takes out an `override`, an `extern` and an explicit interface
/// implementation, and the body of a `partial` method.
const CSHARP: &[Declaration] = &[
    anywhere("method_declaration"),
    anywhere("constructor_declaration"),
    anywhere("local_function_statement"),
    anywhere("delegate_declaration"),
    anywhere("class_declaration"),
    anywhere("struct_declaration"),
    held("lambda_expression", &["variable_declarator"], "name"),
];

/// The holders of a TypeScript lambda that is counted: a variable and a class field.
const TYPESCRIPT_HOLDERS: &[&str] = &["variable_declarator", "public_field_definition"];

/// The declarations counted in TypeScript and TSX: a function, a generator function, a method of
/// a class, the first method of each name of an interface or an object type, an abstract method,
/// and an arrow function or a function expression that is the value of a variable or a class
/// field. An overload signature of a function or of a class's method is another kind of node,
/// so it is not counted. [`not_counted`] takes out an `override` method and anything under
/// `declare`.
const TYPESCRIPT: &[Declaration] = &[
    anywhere("function_declaration"),
    anywhere("generator_function_declaration"),
    Declaration {
        kind: "method_definition",
        place: Place::In(&["class_body"]),
        named: Named::Itself,
    },
    Declaration {
        kind: "method_signature",
        place: Place::FirstOfNameIn(&["interface_body", "object_type"]),
        named: Named::Itself,
    },
    anywhere("abstract_method_signature"),
    held("arrow_function", TYPESCRIPT_HOLDERS, "name"),
    held("function_expression", TYPESCRIPT_HOLDERS, "name"),
];

/// The declarations that the rule counts in `language`.
fn declarations(language: Language) -> &'static [Declaration] {
    match language {
        Language::Rust => RUST,
        Language::Java => JAVA,
        Language::CSharp => CSHARP,
        Language::TypeScript | Language::Tsx => TYPESCRIPT,
    }
}

/// Each declaration of `source` that takes more parameters than `threshold`, in source order.
fn find(language: Language, source: &str, threshold: u32) -> Vec<Measured> {
    find_with(declarations(language), language, source, threshold)
}

/// As [`find`], with `declarations` as the table of the language, so a test can take one kind
/// out of it.
fn find_with(
    declarations: &[Declaration],
    language: Language,
    source: &str,
    threshold: u32,
) -> Vec<Measured> {
    let root = language.grammar().ast_grep(source);
    // The names of the interface methods seen so far, with the node that holds them.
    let mut seen: HashSet<(usize, String)> = HashSet::new();
    root.root()
        .dfs()
        .filter_map(|node| {
            let kind = node.kind();
            let declaration = declarations.iter().find(|entry| entry.kind == kind)?;
            let parent = node.parent()?;
            match declaration.place {
                Place::Anywhere => {}
                Place::In(holders) => {
                    if !holders.contains(&&*parent.kind()) {
                        return None;
                    }
                }
                Place::FirstOfNameIn(holders) => {
                    if !holders.contains(&&*parent.kind()) {
                        return None;
                    }
                    let name = node.field("name")?.text().into_owned();
                    if !seen.insert((parent.node_id(), name)) {
                        return None;
                    }
                }
            }
            if not_counted(language, &node) {
                return None;
            }
            let (list, count) = parameters(language, &node)?;
            if count <= threshold {
                return None;
            }
            let name = match declaration.named {
                Named::Itself => node.field("name")?,
                Named::ByHolder(field) => parent.field(field)?,
            };
            let start = name.start_pos();
            let text = name.text();
            Some(Measured {
                at: Match {
                    line: start.line() + 1,
                    column: start.column(&name) + 1,
                    width: first_line_width(&text),
                    // The fingerprint holds the name and the list: a new threshold keeps it, and a
                    // changed list changes it (docs/design/size-limits.md, X1, "Where a finding is").
                    code: format!("{text} {list}"),
                    function: language.enclosing_function(&name),
                },
                count,
            })
        })
        .collect()
}

/// True for a declaration whose list someone else fixed, or that describes a function written
/// elsewhere (docs/design/size-limits.md, X1, "Declarations not counted").
fn not_counted<D: Doc>(language: Language, node: &Node<'_, D>) -> bool {
    match language {
        Language::Rust => {
            let container = node
                .parent()
                .filter(|parent| parent.kind() == "declaration_list")
                .and_then(|list| list.parent());
            let in_trait_impl = container
                .as_ref()
                .is_some_and(|item| item.kind() == "impl_item" && item.field("trait").is_some());
            let in_extern_block = container
                .as_ref()
                .is_some_and(|item| item.kind() == "foreign_mod_item");
            let extern_fn = node
                .children()
                .filter(|child| child.kind() == "function_modifiers")
                .flat_map(|modifiers| modifiers.children().collect::<Vec<_>>())
                .any(|modifier| modifier.kind() == "extern_modifier");
            in_trait_impl || in_extern_block || extern_fn
        }
        Language::Java => node
            .children()
            .filter(|child| child.kind() == "modifiers")
            .flat_map(|modifiers| modifiers.children().collect::<Vec<_>>())
            .any(|modifier| {
                let annotation = matches!(&*modifier.kind(), "marker_annotation" | "annotation");
                let overrides = annotation
                    && modifier.field("name").is_some_and(|name| {
                        matches!(&*name.text(), "Override" | "java.lang.Override")
                    });
                overrides || modifier.kind() == "native"
            }),
        Language::CSharp => {
            let modifier = |word: &str| {
                node.children()
                    .any(|child| child.kind() == "modifier" && child.text() == word)
            };
            let explicit = node
                .children()
                .any(|child| child.kind() == "explicit_interface_specifier");
            // Only a method has a declaration with no body beside one with a body. A `partial`
            // class or struct with a body is counted at its primary constructor.
            let partial_body = node.kind() == "method_declaration"
                && modifier("partial")
                && node.field("body").is_some();
            modifier("override") || modifier("extern") || explicit || partial_body
        }
        Language::TypeScript | Language::Tsx => {
            node.children()
                .any(|child| child.kind() == "override_modifier")
                || node
                    .ancestors()
                    .any(|ancestor| ancestor.kind() == "ambient_declaration")
        }
    }
}

/// The parameter list of a declaration as text, and the number of its parameters, or `None`
/// for a declaration with no list: a C# class with no primary constructor.
fn parameters<D: Doc>(language: Language, node: &Node<'_, D>) -> Option<(String, u32)> {
    let list = match (language, &*node.kind()) {
        (Language::CSharp, "class_declaration" | "struct_declaration") => node
            .children()
            .find(|child| child.kind() == "parameter_list")?,
        // `x => x`: one bare name, in the field `parameter`.
        (Language::TypeScript | Language::Tsx, "arrow_function")
            if node.field("parameter").is_some() =>
        {
            let single = node.field("parameter")?;
            return Some((single.text().into_owned(), 1));
        }
        _ => node.field("parameters")?,
    };
    let count = match (language, &*list.kind()) {
        // Java's `x -> x` and C#'s `x => x`: one bare name.
        (Language::Java, "identifier") | (Language::CSharp, "implicit_parameter") => 1,
        (Language::Java, "inferred_parameters") => {
            count(&list, |child| child.kind() == "identifier")
        }
        // Each pattern between the bars, typed or not. The wildcard `_` is a token, not a named
        // node, so the count skips the punctuation and the comments, not the unnamed nodes.
        (Language::Rust, "closure_parameters") => count(&list, |child| {
            !matches!(&*child.kind(), "|" | "," | "line_comment" | "block_comment")
        }),
        // A receiver `self`, also typed as `self: Pin<&mut Self>`, is not a parameter.
        (Language::Rust, _) => count(&list, |child| {
            child.kind() == "parameter"
                && child
                    .field("pattern")
                    .is_none_or(|pattern| pattern.kind() != "self")
        }),
        // A receiver parameter `Foo this` is another kind of node.
        (Language::Java, _) => count(&list, |child| {
            matches!(&*child.kind(), "formal_parameter" | "spread_parameter")
        }),
        // The `this` of an extension method is not a parameter. Grammar 0.23 does not wrap a
        // `params` array in a `parameter` node: its keyword counts as the one parameter.
        (Language::CSharp, _) => count(&list, |child| match &*child.kind() {
            "parameter" => !child
                .children()
                .any(|part| part.kind() == "modifier" && part.text() == "this"),
            "params" => true,
            _ => false,
        }),
        // A `this: Foo` annotation is not a parameter.
        (Language::TypeScript | Language::Tsx, _) => count(&list, |child| {
            matches!(&*child.kind(), "required_parameter" | "optional_parameter")
                && child
                    .field("pattern")
                    .is_none_or(|pattern| pattern.kind() != "this")
        }),
    };
    Some((list.text().into_owned(), count))
}

/// The number of children of `list` that `counts` keeps.
fn count<D: Doc>(list: &Node<'_, D>, counts: impl Fn(&Node<'_, D>) -> bool) -> u32 {
    let kept = list.children().filter(|child| counts(child)).count();
    u32::try_from(kept).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    //! A unit test of a pure function: the count takes its table as an argument, so a test can
    //! take one kind of declaration out of the table and show that the `bad` example of the
    //! language then loses a marked line (docs/design/size-limits.md, "How we'll know it works",
    //! test 1). The example test and the tests of the binary use the whole table.

    use std::collections::BTreeSet;

    use super::*;

    /// The `bad` example of each language.
    const BAD: [(Language, &str); 5] = [
        (Language::Rust, include_str!("examples/rust/bad.rs")),
        (Language::Java, include_str!("examples/java/bad.java")),
        (
            Language::TypeScript,
            include_str!("examples/typescript/bad.ts"),
        ),
        (Language::Tsx, include_str!("examples/tsx/bad.tsx")),
        (Language::CSharp, include_str!("examples/csharp/bad.cs")),
    ];

    /// The numbers, from 1, of the lines of `source` that end with the expect marker.
    fn marked(source: &str) -> BTreeSet<usize> {
        source
            .lines()
            .enumerate()
            .filter(|(_, line)| line.trim_end().ends_with("// proctor: expect"))
            .map(|(index, _)| index + 1)
            .collect()
    }

    /// The lines that the count with `table` flags in `source` at the default threshold.
    fn flagged(table: &[Declaration], language: Language, source: &str) -> BTreeSet<usize> {
        find_with(table, language, source, 7)
            .into_iter()
            .map(|measured| measured.at.line)
            .collect()
    }

    #[test]
    fn each_kind_of_declaration_in_each_table_flags_a_marked_line_that_no_other_kind_flags() {
        for (language, source) in BAD {
            let table = declarations(language);
            let marked = marked(source);
            assert_eq!(flagged(table, language, source), marked, "{language:?}");
            for (index, kind) in table.iter().enumerate() {
                let without: Vec<Declaration> = table
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != index)
                    .map(|(_, entry)| *entry)
                    .collect();

                let lost: Vec<usize> = marked
                    .difference(&flagged(&without, language, source))
                    .copied()
                    .collect();

                assert!(
                    !lost.is_empty(),
                    "{language:?}: without {} the bad example loses no marked line",
                    kind.kind
                );
            }
        }
    }

    #[test]
    fn a_count_above_the_threshold_is_a_finding_and_a_count_at_it_is_not() {
        let source = "fn seven(a: u8, b: u8, c: u8, d: u8, e: u8, f: u8, g: u8) {}\n";

        let at_seven = find(Language::Rust, source, 7);
        let at_six = find(Language::Rust, source, 6);

        assert!(at_seven.is_empty(), "{at_seven:?}");
        assert_eq!(at_six.len(), 1, "{at_six:?}");
        assert_eq!(at_six[0].count, 7);
    }
}
