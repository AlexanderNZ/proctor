//! The name, words, default threshold and count of X2 `no-deep-nesting`
//! (docs/design/size-limits.md, "X2 `no-deep-nesting`"). It is a measure rule: it has no YAML.
//! The tables below name, for each language, the blocks that add a level and the code that
//! starts the count again at 0, as "What one level is" says. The walk under them counts the
//! levels of each function.

use ast_grep_core::{Doc, Node};
use ast_grep_language::LanguageExt;

use crate::finding::Level;
use crate::language::Language;
use crate::pattern::{Match, first_line_width};
use crate::rules::{AgentWords, COMPLEXITY, Measure, Measured, Membership, RuleKind, RuleSpec};

pub const RULE: RuleSpec = RuleSpec {
    id: "no-deep-nesting",
    code: "X2",
    summary: "blocks nested deeper than the limit in one function are hard to follow; return early, or move the inner part out",
    message: "this block takes its function to {depth} levels of nesting, past the limit of {limit}",
    fix: "return early, or move the inner part into a function of its own",
    explain: include_str!("explain.md"),
    agent: AgentWords {
        message: "the code from this block on is nested {depth} levels deep in its function, and the limit is {limit}",
        fix: "return early so the rest needs no `else`, or move the inner part into a function whose name says what it does; if the nesting is the shape of the problem, such as a parser or a state machine, say so in your report",
    },
    membership: Some(Membership {
        pack: COMPLEXITY,
        edition: 2,
        recommended: Level::Flagged,
        later_languages: &[],
    }),
    skips_test_code: false,
    role: None,
    kind: RuleKind::Measure(Measure {
        // The book says three, of a loop, and calls four levels "adequate"
        // (docs/design/size-limits.md, "The problem"): the default is the safer four.
        default_threshold: 4,
        limit_is: "the most levels of nesting a function may have",
        count_gap: "depth",
        languages: Language::ALL,
        find,
    }),
};

/// The node kinds that decide the count in one language.
#[derive(Debug, Clone, Copy)]
struct Shape<'a> {
    /// A block that adds a level. An `else if` is no new level: [`continues_a_chain`] takes it out.
    adds: &'a [&'a str],
    /// Code that is a function of its own: the count starts again at 0 inside it.
    restarts: &'a [&'a str],
}

/// Rust. The `else` block of a `let … else` adds a level too: [`let_else_declaration`] finds it.
const RUST: Shape<'static> = Shape {
    adds: &[
        "if_expression",
        "match_expression",
        "for_expression",
        "while_expression",
        "loop_expression",
    ],
    restarts: &["function_item", "closure_expression", "async_block"],
};

/// Java. The grammar uses `switch_expression` for the statement as well. A `class_body` starts
/// the count again: a field initialiser of a local or an anonymous class can hold a `switch`
/// expression, and no method stands between it and the method around the class.
const JAVA: Shape<'static> = Shape {
    adds: &[
        "if_statement",
        "for_statement",
        "enhanced_for_statement",
        "while_statement",
        "do_statement",
        "switch_expression",
        "try_statement",
        "try_with_resources_statement",
    ],
    restarts: &[
        "method_declaration",
        "constructor_declaration",
        "compact_constructor_declaration",
        "lambda_expression",
        "static_initializer",
        "class_body",
    ],
};

/// C#. A `switch` expression is in no list: its arms hold only an expression, as `?:` does.
const CSHARP: Shape<'static> = Shape {
    adds: &[
        "if_statement",
        "for_statement",
        "foreach_statement",
        "while_statement",
        "do_statement",
        "switch_statement",
        "try_statement",
    ],
    restarts: &[
        "method_declaration",
        "constructor_declaration",
        "destructor_declaration",
        "operator_declaration",
        "conversion_operator_declaration",
        "property_declaration",
        "indexer_declaration",
        "accessor_declaration",
        "local_function_statement",
        "lambda_expression",
        "anonymous_method_expression",
    ],
};

/// TypeScript and TSX. A `class_body` is in no list: it holds only methods, fields and `static`
/// blocks, and each of those restarts the count already.
const TYPESCRIPT: Shape<'static> = Shape {
    adds: &[
        "if_statement",
        "for_statement",
        "for_in_statement",
        "while_statement",
        "do_statement",
        "switch_statement",
        "try_statement",
    ],
    restarts: &[
        "function_declaration",
        "generator_function_declaration",
        "function_expression",
        "generator_function",
        "arrow_function",
        "method_definition",
        "class_static_block",
    ],
};

/// The tables of `language`.
fn shape(language: Language) -> Shape<'static> {
    match language {
        Language::Rust => RUST,
        Language::Java => JAVA,
        Language::CSharp => CSHARP,
        Language::TypeScript | Language::Tsx => TYPESCRIPT,
    }
}

/// Each region of `source` whose nesting is deeper than `threshold`, in the order of the walk.
fn find(language: Language, source: &str, threshold: u32) -> Vec<Measured> {
    find_with(shape(language), language, source, threshold)
}

/// As [`find`], with `shape` as the tables of the language, so a test can take one kind out of
/// them.
fn find_with(shape: Shape<'_>, language: Language, source: &str, threshold: u32) -> Vec<Measured> {
    let root = language.grammar().ast_grep(source);
    walk(language, shape, root.root(), threshold)
}

/// What a node does to the count.
enum Role<'r, D: Doc> {
    /// It is a block that adds a level. The finding of a region starts at `anchor`, and its head
    /// ends where `body` starts.
    Opens {
        anchor: Node<'r, D>,
        body: Option<Node<'r, D>>,
    },
    /// It is a function of its own: the count starts again at 0 inside it.
    Restarts,
    /// It adds nothing.
    Plain,
}

/// A node of the walk, the number of levels that hold it, and the region past the limit that
/// holds it, as an index in the findings.
struct Frame<'r, D: Doc> {
    node: Node<'r, D>,
    level: u32,
    region: Option<usize>,
}

/// The walk: each node once, with the levels that hold it. A region starts at the first block on
/// a path whose level is above `threshold`. The blocks inside it join it, and its count is the
/// deepest level that it reaches. A node that restarts the count ends the region around it, and
/// what is inside it is counted from 0, with regions of its own. The stack is explicit, so a
/// deeply nested source cannot overflow the stack of a thread.
fn walk<'r, D: Doc>(
    language: Language,
    shape: Shape<'_>,
    root: Node<'r, D>,
    threshold: u32,
) -> Vec<Measured> {
    let mut found: Vec<Measured> = Vec::new();
    let mut stack = vec![Frame {
        node: root,
        level: 0,
        region: None,
    }];
    while let Some(Frame {
        node,
        level,
        region,
    }) = stack.pop()
    {
        let (level, region) = match role(language, shape, &node) {
            Role::Restarts => (0, None),
            Role::Plain => (level, region),
            Role::Opens { anchor, body } => {
                let level = level + 1;
                match region {
                    Some(index) => {
                        found[index].count = found[index].count.max(level);
                        (level, region)
                    }
                    None if level > threshold => {
                        found.push(measured(language, &anchor, body.as_ref(), level));
                        (level, Some(found.len() - 1))
                    }
                    None => (level, None),
                }
            }
        };
        let children: Vec<Node<'r, D>> = node.children().collect();
        stack.extend(children.into_iter().rev().map(|child| Frame {
            node: child,
            level,
            region,
        }));
    }
    found
}

/// What `node` does to the count in `language`.
fn role<'r, D: Doc>(language: Language, shape: Shape<'_>, node: &Node<'r, D>) -> Role<'r, D> {
    let kind = node.kind();
    if shape.restarts.contains(&&*kind) {
        return Role::Restarts;
    }
    if shape.adds.contains(&&*kind) && !continues_a_chain(language, node) {
        return Role::Opens {
            anchor: node.clone(),
            body: node.field("consequence").or_else(|| node.field("body")),
        };
    }
    match let_else_declaration(node) {
        Some(declaration) => Role::Opens {
            anchor: declaration,
            body: Some(node.clone()),
        },
        None => Role::Plain,
    }
}

/// True for an `if` that continues the chain of the `if` before it: `else if`. It is at the
/// level of the first `if`, and not one level inside it.
fn continues_a_chain<D: Doc>(language: Language, node: &Node<'_, D>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match language {
        // The grammar puts the second `if` in an `else_clause`. An `else { if … }` has a block
        // in the `else_clause`, so its `if` is a level of its own.
        Language::Rust => node.kind() == "if_expression" && parent.kind() == "else_clause",
        Language::TypeScript | Language::Tsx => {
            node.kind() == "if_statement" && parent.kind() == "else_clause"
        }
        // The grammar puts the second `if` in the `alternative` field of the first.
        Language::Java | Language::CSharp => {
            node.kind() == "if_statement"
                && parent.kind() == "if_statement"
                && parent
                    .field("alternative")
                    .is_some_and(|alternative| alternative.node_id() == node.node_id())
        }
    }
}

/// The `let` declaration whose `else` block `node` is, in Rust: a `let … else` is a level for the
/// code in its `else`, and not for the code after it. Only the Rust grammar has a
/// `let_declaration` node, so the test of the parent is enough for the language.
fn let_else_declaration<'r, D: Doc>(node: &Node<'r, D>) -> Option<Node<'r, D>> {
    // This early return is here for speed. The `alternative` of a `let_declaration` is always a
    // block, so the result does not depend on it. But `role` calls this function for each node of
    // the file, and the lookup of a parent is the expensive step (#137): a kind test is cheap.
    if node.kind() != "block" {
        return None;
    }
    node.parent().filter(|declaration| {
        declaration.kind() == "let_declaration"
            && declaration
                .field("alternative")
                .is_some_and(|alternative| alternative.node_id() == node.node_id())
    })
}

/// The finding of a region that starts at the block `anchor`, with the level `depth` that the
/// region has reached so far. The finding starts at the block's first keyword, and the
/// fingerprint holds the block's head: its text from the keyword to the start of its body, so a
/// change in the body keeps it (docs/design/size-limits.md, X2, "Where a finding is").
fn measured<D: Doc>(
    language: Language,
    anchor: &Node<'_, D>,
    body: Option<&Node<'_, D>>,
    depth: u32,
) -> Measured {
    let keyword = first_keyword(anchor);
    let text = anchor.text();
    let anchor_start = anchor.range().start;
    let head_start = keyword.range().start.saturating_sub(anchor_start);
    let head_end = body.map_or(text.len(), |body| {
        body.range().start.saturating_sub(anchor_start)
    });
    let head = text.get(head_start..head_end).unwrap_or(&*text).trim_end();
    let start = keyword.start_pos();
    Measured {
        at: Match {
            line: start.line() + 1,
            column: start.column(&keyword) + 1,
            width: first_line_width(head),
            code: head.to_owned(),
            function: language.enclosing_function(&keyword),
        },
        count: depth,
    }
}

/// The first keyword of the block `anchor`. A Rust loop holds its label, as in `'outer: loop`,
/// before its keyword: the keyword is the child after the label and its colon. Every other block
/// starts with its keyword.
fn first_keyword<'r, D: Doc>(anchor: &Node<'r, D>) -> Node<'r, D> {
    anchor
        .children()
        .find(|child| !matches!(&*child.kind(), "label" | ":"))
        .unwrap_or_else(|| anchor.clone())
}

#[cfg(test)]
mod tests {
    //! Unit tests of a pure function: the count takes its tables as an argument, so a test can take
    //! one kind out of them and show that an example then loses a marked line, or gains a finding
    //! (docs/design/size-limits.md, "How we'll know it works", tests 1 and 2). The example test
    //! and the tests of the binary use the whole tables.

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

    /// The `good` example of each language, and the kinds that start the count at 0 and that can
    /// stand inside a function. A method, a constructor and the other members of a class cannot,
    /// so no example can show that the count needs them.
    const GOOD: [(Language, &str, &[&str]); 5] = [
        (
            Language::Rust,
            include_str!("examples/rust/good.rs"),
            &["function_item", "closure_expression", "async_block"],
        ),
        (
            Language::Java,
            include_str!("examples/java/good.java"),
            &["lambda_expression", "class_body"],
        ),
        (
            Language::TypeScript,
            include_str!("examples/typescript/good.ts"),
            INSIDE_A_FUNCTION_IN_TYPESCRIPT,
        ),
        (
            Language::Tsx,
            include_str!("examples/tsx/good.tsx"),
            INSIDE_A_FUNCTION_IN_TYPESCRIPT,
        ),
        (
            Language::CSharp,
            include_str!("examples/csharp/good.cs"),
            &[
                "lambda_expression",
                "anonymous_method_expression",
                "local_function_statement",
            ],
        ),
    ];

    const INSIDE_A_FUNCTION_IN_TYPESCRIPT: &[&str] = &[
        "function_declaration",
        "generator_function_declaration",
        "function_expression",
        "generator_function",
        "arrow_function",
        "method_definition",
        "class_static_block",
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

    /// The lines that the count with `shape` flags in `source` at the default threshold.
    fn flagged(shape: Shape<'_>, language: Language, source: &str) -> BTreeSet<usize> {
        find_with(shape, language, source, 4)
            .into_iter()
            .map(|measured| measured.at.line)
            .collect()
    }

    /// `kinds` without `kind`.
    fn without<'a>(kinds: &[&'a str], kind: &str) -> Vec<&'a str> {
        kinds
            .iter()
            .copied()
            .filter(|other| *other != kind)
            .collect()
    }

    #[test]
    fn each_kind_that_adds_a_level_flags_a_marked_line_that_the_other_kinds_do_not() {
        for (language, source) in BAD {
            let full = shape(language);
            let marked = marked(source);
            assert_eq!(flagged(full, language, source), marked, "{language:?}");
            for kind in full.adds {
                let reduced = Shape {
                    adds: &without(full.adds, kind),
                    restarts: full.restarts,
                };

                let lost: Vec<usize> = marked
                    .difference(&flagged(reduced, language, source))
                    .copied()
                    .collect();

                assert!(
                    !lost.is_empty(),
                    "{language:?}: without {kind} the bad example loses no marked line"
                );
            }
        }
    }

    #[test]
    fn each_kind_that_starts_the_count_inside_a_function_is_needed_to_keep_the_good_example_clean()
    {
        for (language, source, inside_a_function) in GOOD {
            let full = shape(language);
            assert_eq!(
                flagged(full, language, source),
                BTreeSet::new(),
                "{language:?}"
            );
            for kind in inside_a_function {
                assert!(
                    full.restarts.contains(kind),
                    "{language:?}: {kind} is no kind that restarts the count"
                );
                let reduced = Shape {
                    adds: full.adds,
                    restarts: &without(full.restarts, kind),
                };

                let gained = flagged(reduced, language, source);

                assert!(
                    !gained.is_empty(),
                    "{language:?}: without {kind} the good example gains no finding"
                );
            }
        }
    }

    /// Four nested `if` in a Rust function: the deepest level is 4.
    const FOUR: &str = "fn f(a: bool) { if a { if a { if a { if a { run(); } } } } }\n";

    #[test]
    fn a_level_above_the_threshold_is_a_finding_and_a_level_at_it_is_not() {
        let at_four = find(Language::Rust, FOUR, 4);
        let at_three = find(Language::Rust, FOUR, 3);

        assert!(at_four.is_empty(), "{at_four:?}");
        assert_eq!(at_three.len(), 1, "{at_three:?}");
        assert_eq!(at_three[0].count, 4);
    }

    #[test]
    fn the_count_of_a_region_is_the_deepest_level_that_it_reaches() {
        let source = "fn f(a: bool) { if a { if a { if a { if a { if a { if a { if a { run(); } } } } } } } }\n";

        let found = find(Language::Rust, source, 4);

        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].count, 7);
        assert_eq!(found[0].at.column, 45);
    }
}
