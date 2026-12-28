# Design: limits on nesting and on parameters (X2, X1), the first rules with a number

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency.

Deep nesting and long parameter lists are two smells that the books give a number for, with a reason. This design adds a rule for each, X2 `no-deep-nesting` and X1 `no-long-parameter-list`, in a new pack, `complexity`, at `flagged`. They're the first rules with a number in them, so the design also adds what a number needs: a default that never changes, a `[thresholds]` table where a repository can set its own, and an exact count of what one level and one parameter are, in each language.

## The problem

A function nested five levels deep, or one that takes nine arguments, passes its tests. The cost lands on the next reader, and on the next change.

On nesting, Steve McConnell's *Code Complete* gives a number and a reason:

> "Limit nesting to three levels. Studies have shown that the ability of programmers to comprehend a loop deteriorates significantly beyond three levels of nesting (Yourdon 1986a)."

It also says what a finding means, and that's the level this design picks:

> "Deep nesting is a warning sign that indicates a need to break out a routine or redesign the part of the code that's complicated. It doesn't mean you have to modify the routine, but you should have a good reason for not doing so if you don't."

The three is weaker than it reads. The quote comes from the book's section "How Long Should a Loop Be?", and it speaks of comprehending "a loop". The research notes behind this design say so: "The limit of 3 is stated for loops; the book calls four-level code "adequate", so a default of 4 would be safer." So this design's default is 4 (§ X2, and § Questions, question 5).

On parameters, *Code Complete* again:

> "Limit the number of a routine's parameters to about seven. Seven is a magic number for people's comprehension."

Martin Fowler's *Refactoring* says why the list grows: "long parameter lists are hard to understand, because they become inconsistent and difficult to use, and because you are forever changing them as you need more data." Robert C. Martin's *Clean Code* sets a lower bar: "No argument is best, followed by one, two, and three. More than three is very questionable and should be avoided with prejudice."

So the books agree on the smell and disagree on the number: three or about seven for parameters, three or four for nesting. The linters disagree too (§ Existing linters). A number that's easy to argue about is the risk of these rules. A rule that says "nine is too many" has to say exactly what it counted, or the first finding becomes an argument about whether `self` is a parameter. This design answers that in two ways. Each rule counts by a table that names every case, per language. And a repository that has settled on another number can set it, once, where everyone can read it.

## Before and after

**Before.** A reviewer counts levels and parameters by eye, and argues about the bar each time.

**After.** `proctor check` reports them, with the count and the limit in the words:

```
src/parse/expr.rs:88:13: flagged X2[no-deep-nesting] this block takes its function to 6 levels of nesting, past the limit of 4; fix: return early, or move the inner part into a function of its own
src/main/java/com/example/orders/OrderService.java:27:17: flagged X1[no-long-parameter-list] this function takes 9 parameters, past the limit of 7; fix: group the parameters that travel together into one type, or split the function
```

A repository that settled on other numbers, such as the book's three levels, says so in its `.proctor/config.toml`:

```toml
[thresholds]
no-deep-nesting = 3
no-long-parameter-list = 5
```

## The number

### A repository can set it

Each of the two rules has a **threshold**: the largest count that passes. X2's is the most levels of nesting a function may have, and X1's is the most parameters a function may take. A count above the threshold is a finding.

A fixed number would be simpler, and it was the first thing this design weighed. It loses for one reason: the number is the one part of these rules that the books, the linters and the teams that use them disagree on. A TypeScript team whose ESLint has said three parameters for years, and a Rust team whose clippy has said seven, can't both live with one fixed number. With a fixed number, every disagreement becomes an `allow` comment on correct code, or the rule switched off. With a threshold, the team says its number once, in a file the maintainers review.

**The default is a fact of the rule, and it never changes.** It lives in the rule's entry in the registry, next to its recommended level, and for the same reason packs.md gives for the level: a lower default would fail builds on an upgrade, and a higher one would weaken the check without a word. A repository that sets no threshold gets the default, for good.

**One number for each rule, for every language.** A rule is one rule, and a language is a translation of it (`docs/foundations.md`). A threshold for each language would let the same function in two languages pass in one and fail in the other. A repository that wants a different number for one language is a repository with two conventions, and the `allow` comment is for exceptions, not conventions (§ Questions, question 1).

**A threshold has a range: from 1 to twice the default.** That's 1 to 8 for X2 and 1 to 14 for X1. The top of the range is there for the read-first gate's principle: a typo must never quietly switch a check off. `no-long-parameter-list = 70`, meant as 7, would pass almost every function in the world. A repository that wants more than twice the default wants the rule off, and `[rules]` says that in a way a reviewer can see. The rule's entry holds only its default. One function computes the top of the range from it, so "twice" is in one place, and the error messages and `proctor explain` read it from there.

### `[thresholds]`

```toml
[thresholds]
no-deep-nesting = 3
no-long-parameter-list = 5
```

- **A key is a rule's slug.** The slug is the rule's permanent name, so the key never needs a second name to keep in step with it. Only a rule that takes a threshold may be a key.
- **A value is a whole number in the rule's range.**
- **The table is optional, and so is each line.** A rule with no line runs at its default.
- **It belongs in a repository's file only,** as `[packs]` does (packs.md, "Turning it on"). A person's own user configuration holds gates and nothing else, and proctor refuses `[thresholds]` there as it refuses any other table.
- **The threshold doesn't change the level, and the level doesn't change the threshold.** `[rules]` and `[packs]` decide whether a rule runs and how loud it is. `[thresholds]` decides only what it counts as too many. A rule on trial counts by the repository's threshold too. A line for a rule that doesn't run is no error: it's ready for the day the rule runs.
- **The threshold isn't in either rule's fingerprint, but it moves X2's findings.** A X1 finding is at its function, whatever the threshold, so it keeps its fingerprint when the threshold changes. A X2 finding is at the first block past the threshold, so a new threshold puts it at another block, with another fingerprint: lower the threshold from 4 to 3, and the level-5 block that was flagged gives way to the level-4 block around it (§ X2, "Where a finding is", and § Questions, question 9).

The table joins the one list of permitted top-level keys in `config.rs`. The error for an unknown top-level key then lists five: "the `[rules]`, `[check]`, `[packs]`, `[layers]` and `[thresholds]` tables". The hooks accept the table and don't look inside it, as they do `[layers]`: a broken threshold never breaks a gate.

### When the table is wrong

Checked by `proctor check` whenever `[thresholds]` exists, whether or not either rule runs, as the layer map is ([layers](layers.md) § When the map is wrong). Each stops `proctor check` with exit code 2 and a message that names the file and the key.

`proctor packs` doesn't stop on a bad `[thresholds]`. packs.md limits what stops it to its `[packs]` and `[rules]` tables, and to what a pack's `found` line reads. The `complexity` pack's `found` line is fixed and reads no table, so this design adds no stop to `proctor packs` (§ Questions, question 12).

| What's wrong | The message |
|---|---|
| `thresholds` isn't a table | `` `thresholds` must be a table: write `[thresholds]` `` |
| A key that names no rule | `thresholds.<key>: unknown rule; the rules that take a threshold are no-deep-nesting and no-long-parameter-list` |
| A key that names a rule with no threshold | `thresholds.no-catch-all: this rule takes no threshold; the rules that take one are no-deep-nesting and no-long-parameter-list` |
| A value that isn't a whole number from 1 to the top of the range: `0`, `9` for X2, `-1`, `"4"`, `4.5` | `thresholds.no-deep-nesting: must be a whole number from 1 to 8, the most levels of nesting a function may have; found 9` |

The list of rules in the messages comes from the registry, so it can't drift from the rules that take a threshold.

**An older proctor stops on the new table,** with "unknown top-level key". That's the existing rule doing its job. Upgrade proctor on every machine and in CI before you add `[thresholds]`.

### How a rule with a number is built: the measure kind

A pattern can't hold a number that a repository sets. ast-grep's rule language has no counting. A depth of four is four `inside` clauses written out one in another, so a threshold of five would mean a different YAML file, written at run time from a template: a second language inside the YAML, which nothing tests. X1 could count with `nthChild` at a fixed position, with the same problem for a set number.

So X2 and X1 are a new kind of rule, **measure**, beside pattern and boundary (`RuleKind::Measure`). A measure rule is built the way a boundary rule is:

- Its folder holds no YAML. Its `rule.rs` holds its words, its default threshold, and for each language the lists of node kinds that the tables below name. It also holds the function that counts. The counting walks the syntax tree that ast-grep already gives, with `kind()`, `parent()` and `children()`, as the Rust and Java import readers do. No new dependency.
- Its examples are the pattern rules' examples: a `bad` and a `good` file for each language, with `// proctor: expect` on each line the rule must flag, checked by the same example test at the rule's default.
- Its words have gaps, as L1's do: `{count}` or `{depth}`, and `{limit}`. The finding fills them.
- The count is Rust code, so mutation testing reaches it, which it can't do for a YAML file.

The same kind would serve a third rule of this family, a limit on a function's length, which the books also name (§ Not in this design).

## X2 `no-deep-nesting`

**The rule in one line:** a block of control flow nested deeper in its function than the threshold. Recommended level: `flagged`. Pack: `complexity`, edition 2. Languages: Rust, Java, TypeScript, TSX and C#. Default threshold: 4; range 1 to 8.

### What one level is

A **level** is a block that runs only on a condition, runs more than once, or may stop part-way and go to another block. A block at the top of a function's body is at level 1. A counted block inside it is at level 2, and so on. Every other construct is one of three things: the same level as the block it belongs to, no level at all, or a new function, which starts the count again at 0.

| | Rust | Java | C# | TypeScript and TSX |
|---|---|---|---|---|
| **Adds a level** | `if`, `if let`, `match`, `for`, `while`, `while let`, `loop`, the `else` block of `let … else` | `if`, `for`, enhanced `for`, `while`, `do`, `switch` (statement and expression), `try` (also with resources) | `if`, `for`, `foreach`, `while`, `do`, a `switch` statement, `try` | `if`, `for`, `for … in`, `for … of`, `while`, `do`, `switch`, `try` |
| **The same level as the block it belongs to** | `else if`, `else`, each `match` arm | `else if`, `else`, each `case`, `catch`, `finally` | `else if`, `else`, each `case`, `catch`, `finally` | `else if`, `else`, each `case`, `catch`, `finally` |
| **No level** | a bare block `{ }`, `unsafe { }`, a `match` guard, a macro call | `synchronized`, a labelled statement, a bare block, `?:` | a `switch` expression and its arms, `using`, `lock`, `fixed`, `checked`, `unsafe`, a bare block, `?:` | a bare block, `?:`, `&&`, `?.`, JSX |
| **Starts the count at 0** | `fn`, a closure, an `async` block | a method, a constructor, a lambda, an initializer block, a class declared inside a method, an anonymous class | a method, a constructor, a destructor, an operator, a property or an indexer (also with an `=>` body), an accessor (`get`, `set`, `init`, `add`, `remove`), a local function, a lambda, an anonymous method | a function, a method, an arrow function, a function expression, a generator, a class `static` block |
| **Code outside any function** | `const` and `static` initialisers | field initialisers | top-level statements, field initialisers | a module's top-level code, a `namespace` body |

Code outside any function is counted from 0, as if each file's code outside its functions were one more function. That's one rule for every row of the last line, so the implementer has nothing left to decide there.

The cases that are easy to argue about, decided:

- **`else if` doesn't add a level.** The grammars nest the second `if` inside the first one's `else`, but a reader reads a chain, at one level. A chain of ten `else if` at level 1 is level 1. An `else { if … }`, with the `if` inside a block of its own, is a real level, and counts.
- **A `match` or `switch` is one level, and its arms are not another.** `match x { A => if c { … } }`: the `match` is level 1 and the `if` is level 2. A `case` that holds a loop puts the loop one level below the `switch`.
- **`try` is a level, and `catch` and `finally` are at its level.** A `try` runs once and on no condition, but its code may stop part-way and go somewhere else, which is what a reader has to keep in mind. Sonar's S134 counts it too (from general knowledge).
- **A closure or lambda starts again at 0.** It's a routine of its own, and *Code Complete*'s fix is to "break out a routine". A callback inside a loop is the cost of this choice (§ Missed, by design).
- **Rust's `if` used as a value counts; `?:` doesn't.** `let x = if a { 1 } else { 2 };` is an `if` with blocks, which can hold statements. `a ? b : c` is an expression and can't. Rust has no `?:`, so a Rust value-`if` at level 5 is a finding where the same choice in Java isn't. A Rust value-`if` holds one expression in each block nearly always, so this rarely matters.
- **C#'s `switch` expression is no level; Java's is one.** The test is the one above: can the construct hold statements? A C# `switch` expression's arms hold only a pattern, a `when` and an expression, like `?:`, so `return kind switch { … };` adds nothing. A Java `switch` expression's rules can hold a block of statements, and the grammar uses the same node for the statement, so it counts. A Rust `match` arm can hold a block, so `match` counts (§ Questions, question 11).
- **`let … else` is a level for the code in its `else`.** The code after it isn't inside it, so the guard that this rule's fix recommends adds no level to the rest of the function.
- **Only the syntax counts, not the layout.** A one-line `if (a) if (b) x();` with no braces is two levels.

### The syntax shape

The node kinds, as the tree-sitter grammars that ast-grep 0.51.3 pins name them. "Same level" means an `if` that continues an `else`.

| | Adds a level | Same level (an `else if`) | Starts the count at 0 |
|---|---|---|---|
| Rust | `if_expression`, `match_expression`, `for_expression`, `while_expression`, `loop_expression`, a `let_declaration` with an `alternative` field | an `if_expression` whose parent is an `else_clause` | `function_item`, `closure_expression`, `async_block` |
| Java | `if_statement`, `for_statement`, `enhanced_for_statement`, `while_statement`, `do_statement`, `switch_expression` (the grammar uses it for the statement too), `try_statement`, `try_with_resources_statement` | an `if_statement` in the `alternative` field of an `if_statement` | `method_declaration`, `constructor_declaration`, `compact_constructor_declaration`, `lambda_expression`, `static_initializer`, a `block` that is a child of a `class_body`, a `class_body` inside a function |
| C# | `if_statement`, `for_statement`, `foreach_statement`, `while_statement`, `do_statement`, `switch_statement`, `try_statement` | an `if_statement` in the `alternative` field of an `if_statement` | `method_declaration`, `constructor_declaration`, `destructor_declaration`, `operator_declaration`, `conversion_operator_declaration`, `property_declaration`, `indexer_declaration`, `accessor_declaration`, `local_function_statement`, `lambda_expression`, `anonymous_method_expression` |
| TypeScript and TSX | `if_statement`, `for_statement`, `for_in_statement` (`in` and `of`), `while_statement`, `do_statement`, `switch_statement`, `try_statement` | an `if_statement` whose parent is an `else_clause` | `function_declaration`, `generator_function_declaration`, `function_expression`, `generator_function`, `arrow_function`, `method_definition`, `class_static_block` |

A `class_body` restarts the count in Java and not in TypeScript, for a reason in the grammars. A Java class body can hold a field initialiser with a `switch` expression, which adds a level, so a local or anonymous class inside a method needs its own restart. A TypeScript `class_body` holds only methods, signatures, fields whose value is an expression, and `static` blocks. A counted statement can reach it only through a method, a `static` block or a function expression, and each of those restarts the count already, so a `class_body` entry would change no count. C#'s `switch_expression` is in no column: it's walked through, and adds nothing. Code outside every node of the last column, such as C#'s `global_statement` nodes, a Rust `const_item` or `static_item`, or TypeScript's `program` and `internal_module` bodies, is counted from 0.

### Where a finding is, and what it says

**One finding for each region that goes past the limit, at its outermost block.** On each path from the function's body down, the first block whose level is above the threshold is the finding. The blocks inside it are not findings of their own. A function with two separate regions past the limit gets two findings. That puts the finding at the block a person would move out, and gives one place for an `allow`: the line before that block.

The finding starts at the block's first keyword (`if`, `for`, `match`, `try`, `let`). `{depth}` is the deepest level that the region reaches, so a person sees how far past the limit it goes: "this block takes its function to 6 levels of nesting, past the limit of 4".

**The finding depends on the threshold.** The block that's flagged is the one at level threshold + 1, so a new threshold flags a different block. Lower it, and the finding moves out to the block around the old one. Raise it, and one finding can become several, one for each block one level further in. Its `allow` comment moves with it: an `allow` before the old block then suppresses nothing, and is a finding of its own (A3). That's the honest price of putting the finding at the block to move. The other anchors and their prices are in § Questions, question 9.

**The fingerprint** holds the block's head: its text from the keyword to the start of its body, such as `if order.is_paid()` or `for (Line line : order.lines())`, with whitespace squashed. Its depth and the body aren't in it. So a change inside the body, or lines added above it, keeps the fingerprint. A changed condition changes it, and so does a new threshold that moves the finding to another block. A head with no condition, a bare `try`, `loop` or `do`, is the keyword alone, so two flagged `try` blocks in one function share a fingerprint. The engine allows that (check-engine.md, "The fingerprint": "Two findings of one rule with the same code in the same function of the same file share a fingerprint"), and two separate regions past the limit, each headed by a bare `try`, in one function are rare. So this design keeps the head as it is.

### Words

- Summary: "blocks nested deeper than the limit in one function are hard to follow; return early, or move the inner part out".
- Message: "this block takes its function to {depth} levels of nesting, past the limit of {limit}". Fix: "return early, or move the inner part into a function of its own".
- Agent message: "the code from this block on is nested {depth} levels deep in its function, and the limit is {limit}". Agent fix: "return early so the rest needs no `else`, or move the inner part into a function whose name says what it does; if the nesting is the shape of the problem, such as a parser or a state machine, say so in your report".

The agent words name the limit, and never where it's set: choosing the number is a maintainer's call.

### The allow cases

*Code Complete* names its own exception: "you should have a good reason for not doing so". That's an `allow` with the reason, on the line before the block. The book also says why the fix isn't free: "you can't reduce the nesting level for free; you have to put up with a more complicated test in return for the reduced level of nesting." The explanation says it, so a person weighs the trade before rewriting a finding away.

### False alarms, named

- **A parser, a tokenizer, a state machine, a visitor.** The nesting is the shape of the problem. The answer is an `allow` that says so.
- **A `try` around a loop that handles each item, inside a check, with a check of its own in the loop.** `if (enabled) { try { for (…) { if (…) { if (…)` is five levels by the count, and many readers wouldn't call it deep. The answer is to move the loop's body into a function of its own, which is usually the better code, or an `allow`. At the book's three, the same code without its last `if` would be flagged too, which is one reason the default is 4.
- **Table-driven tests with nested loops over cases.** The answer is the same: a helper, or an `allow`.
- **Generated code.** The answer is `check.exclude`.

### Missed, by design

- **Nesting through a callback.** `if { for { items.forEach(x => { if { if` is five deep to a reader, and two counts of two and two to this rule. The count is per routine.
- **Code inside a Rust macro call** (`tokio::select!`, `vec!`): it's tokens in the tree, as for every rule (limits-flags-and-sleeps.md).
- **A long flat chain**: forty `else if` arms, or a `match` with forty arms, at level 1. That's another measure, complexity, and another rule.
- **Nesting inside an expression**: `?:` inside `?:`, a C# `switch` expression inside another, long `&&` chains, nested patterns.
- **The depth of JSX.**

### Existing linters

From general knowledge: ESLint `max-depth` (default 4), Checkstyle `NestedIfDepth`, `NestedForDepth` and `NestedTryDepth`, Sonar S134 (default 3), clippy `cognitive_complexity` (nursery, and a different measure), ruff `PLR1702` (preview). None of them covers all four of proctor's languages with one count.

## X1 `no-long-parameter-list`

**The rule in one line:** a function that takes more parameters than the threshold. Recommended level: `flagged`. Pack: `complexity`, edition 1. Languages: Rust, Java, TypeScript, TSX and C#. Default threshold: 7, from *Code Complete*; range 1 to 14.

### What one parameter is

A **parameter** is a value the caller writes at the call. A receiver the caller writes before the dot isn't one.

| | Rust | Java | C# | TypeScript and TSX |
|---|---|---|---|---|
| **One parameter each** | each parameter, whatever its pattern: `(a, b): (u32, u32)` is one; each parameter of a closure, typed or not | each parameter; varargs `String... names` is one; each parameter of a lambda, typed or not, and a lambda's single bare name | each parameter, also `ref`, `out`, `in` and one with a default; `params int[] xs` is one; a lambda's single bare name | each parameter, also an optional one, one with a default, and a parameter property (`private readonly repo: Repo`); a destructured `{ a, b, c }: Options` is one; a rest `...xs` is one |
| **Not a parameter** | `self`, `&self`, `&mut self`, and a typed receiver such as `self: Box<Self>` or `self: Pin<&mut Self>` | the receiver parameter `Foo this` | the `this` parameter of an extension method | a `this: Foo` parameter |
| **Declarations counted** | a `fn`: free, a method of an inherent `impl`, a trait's method with or without a body; a closure that's the value of a `let` | a method (also abstract, and an interface's), a constructor, a lambda that's the value of a variable | a method (also abstract, and an interface's), a constructor, the primary constructor of a class or struct, a local function, a delegate, a lambda that's the value of a variable; a `partial` method once, at its declaration with no body | a function, a method of a class (also abstract), a method of an interface or an object type, a constructor, an arrow function or function expression that's the value of a variable or a class field |
| **Declarations not counted** | a `fn` inside `impl Trait for Type`; a `fn` in an `extern` block; an `extern "C" fn` | a method marked `@Override`; a `native` method; a record's components | an `override` method; an explicit interface implementation (`void IStore.Save(..)`); an `extern` method; a positional record's parameters; the body of a `partial` method | an `override` method; an overload signature, of a function, a method or a constructor; anything under `declare`; a function type `(a: A) => B`; a method or a lambda in an object literal; in every language, a lambda passed as an argument |

The cases that are easy to argue about, decided:

- **Rust's `self` and C#'s extension `this` don't count.** The caller writes them before the dot: `order.ship(a, b)` and `text.Truncate(10)` take two and one. A typed `self: Pin<&mut Self>` is the same receiver with its type written out. Java's rare receiver parameter `Foo this` and TypeScript's `this: Foo` are type annotations for the same receiver, and don't count either.
- **A destructured parameter is one.** `function send({ to, subject, body }: Mail)` takes one value. It's the parameter object that *Refactoring*'s fix asks for, so counting its names would flag the fix.
- **Varargs is one.** *Clean Code* says variable arguments that are all treated alike "are equivalent to a single argument of type List". Java's `...`, C#'s `params` and TypeScript's rest parameter are each one.
- **A signature that someone else fixed isn't counted.** A Rust `impl Trait for Type`, a Java `@Override`, a C# `override` or explicit interface implementation, a TypeScript `override`: the trait or base type decided the list, and that's where the rule counts it, once. Code that describes a function written elsewhere isn't counted either: a Rust `extern` block or `extern "C" fn`, a Java `native` method, a C# `extern` method, a TypeScript `declare`.
- **A lambda counts only when it's a named function in all but syntax.** In TypeScript, `export const total = (…) => …` is the usual way to write a function, so a lambda that's the value of a variable or a class field counts. A lambda passed as an argument doesn't: its list is fixed by the function it's passed to. The other languages follow, so the rule is one rule.
- **An object literal's methods and lambdas don't count.** `{ onSave(a, b) { … } }` and `{ onSave: (a, b) => … }` are the same thing written two ways, and both nearly always fill a shape that someone else set: an options type, a handler table, a mock. They're the lambda passed as an argument, one step removed.
- **A constructor counts.** A constructor with nine injected services is the smell in its commonest form: a class with nine reasons to change (§ False alarms, and § Questions, question 8).
- **A record's components don't count.** `record Point(int x, int y, …)` in Java and a positional `record` in C# are data, and a record is the fix. A C# 12 primary constructor of a class or struct counts, because it's a constructor.
- **An overload is counted once.** A TypeScript function, method or constructor with overload signatures is counted at its implementation. An interface or an object type has no implementation, so of the `method_signature` nodes of one name in one `interface_body` or `object_type`, only the first is counted: an interface with three overloads of nine parameters gives one finding, at the first. A C# `partial` method is counted at its declaration with no body, not again at its body.

### The syntax shape

| | Declarations | Each of these is one parameter | Not counted |
|---|---|---|---|
| Rust | `function_item`, `function_signature_item` (a trait method with no body), a `closure_expression` in the `value` of a `let_declaration`; not inside a `declaration_list` of an `impl_item` that has a `trait` field, not inside a `foreign_mod_item`, not with an `extern_modifier` | each `parameter` child of `parameters`; each named child of `closure_parameters`, which holds bare patterns (`\|a, b\|`) as well as `parameter` nodes | `self_parameter`; a `parameter` whose `pattern` field is `self` (a typed receiver); `variadic_parameter`; `attribute_item` |
| Java | `method_declaration`, `constructor_declaration`, a `lambda_expression` in the `value` of a `variable_declarator`; not with a `marker_annotation` `@Override` among its modifiers, not with the `native` modifier | each `formal_parameter` and `spread_parameter` of `formal_parameters`; for a lambda, the same, or each `identifier` of `inferred_parameters`, or the lambda's single bare `identifier` | `receiver_parameter`; the `parameters` of a `record_declaration` |
| C# | `method_declaration`, `constructor_declaration`, `local_function_statement`, `delegate_declaration`, a `class_declaration` or `struct_declaration` with a `parameter_list` child, a `lambda_expression` in a variable's value; not with the `override` or `extern` modifier, not with an `explicit_interface_specifier`, not a `partial` method that has a body | each `parameter` of the `parameter_list`; the `params` array, which grammar 0.23 doesn't wrap in a `parameter` node: the list holds the `params` keyword, its type and its name directly, and they count as one; a lambda's `implicit_parameter` | a `parameter` with a `modifier` child whose text is `this`; the `parameter_list` of a `record_declaration` |
| TypeScript and TSX | `function_declaration`, `generator_function_declaration`, `method_definition` in a `class_body`, the first `method_signature` of each name in an `interface_body` or an `object_type`, `abstract_method_signature`, an `arrow_function` or `function_expression` in the `value` of a `variable_declarator` or a `public_field_definition`; not with an `override_modifier`, not inside an `ambient_declaration` | each `required_parameter` and `optional_parameter` of `formal_parameters` | one whose `pattern` field is `this`; an arrow function's single bare `parameter` (`x => x`), which gets no list because one parameter can never pass the lowest threshold, 1; a `function_signature` (a function's overload); a `method_signature` in a `class_body` (a method's or constructor's overload); a `function_type`; a `method_definition` in an `object`, and any lambda in a `pair` |

### Where a finding is, and what it says

The finding starts at the function's name: for a constructor, the class's name in Java and C# and the word `constructor` in TypeScript; for a C# primary constructor, the class's name; for a lambda, the variable's or field's name. An `allow` goes on the line before it.

**The fingerprint** holds the name and the parameter list, with whitespace squashed. A new threshold doesn't move the finding, so it keeps the fingerprint. A parameter added or renamed changes it, which is right: it's a different list.

### Words

- Summary: "a function with more parameters than the limit is hard to call correctly, and changes each time it needs more data".
- Message: "this function takes {count} parameters, past the limit of {limit}". Fix: "group the parameters that travel together into one type, or split the function".
- Agent message: "this function takes {count} parameters, and the limit is {limit}". Agent fix: "group the parameters that travel together into one type, or split the function; if the signature is fixed by code you can't change, say so in your report".

### The allow cases

*Refactoring* names one: a case where you "explicitly do not want to create a dependency from the called object to the larger object". Passing the parts is then the point, and an `allow` with that reason says so. Its other advice, "If the parameter list is too long or changes too often, you need to rethink your dependency structure", is the fix, not an exception.

### False alarms, named

- **A constructor that receives injected services** (Spring, ASP.NET). The count is right, and the class may do too much. The answer is to split the class, or an `allow` that says why it can't be split.
- **A Rust `new` for plain data.** The answer is a struct with public fields that the caller writes as a literal, or a builder.
- **A method that implements an interface or a trait without saying so**: a Java override with no `@Override`, a C# method that implements an interface with no keyword, a TypeScript class method that implements an interface. It's flagged here and at the interface. The answer is `@Override` in Java, and an `allow` in C# and TypeScript.
- **Generated code and bindings.** The answer is `check.exclude`.

### Missed, by design

- A lambda passed as an argument, an object literal's methods, a function type, a C# indexer's `[…]` list.
- Generic type parameters: `<A, B, C>` isn't a parameter list a caller writes.
- A data clump spread over many functions, each under the limit.
- Functions that a Rust macro writes.

### Existing linters

From general knowledge: Checkstyle `ParameterNumber` (default 7), Sonar S107 (default 7), ESLint `max-params` (default 3), clippy `too_many_arguments` (default 7), ruff `PLR0913`; Roslyn has no default rule. A Rust repository that denies clippy's warnings already has a parameter count at 7. Clippy's `#[allow(clippy::too_many_arguments)]` doesn't silence X1; X1's own `allow` does, with a reason.

## The `complexity` pack

| Pack | For | Needs from the repository | Rules |
|---|---|---|---|
| `complexity` | any code in a supported language, where a team wants a limit on how big a function grows | nothing; `[thresholds]` is optional | X1 (edition 1), X2 (edition 2) |

**Why a pack of its own, and not `core`.** The rules in `core` find code that fails: a dropped error, a call that waits forever, a sleep that races. X2 and X1 find code that's hard to read and to change. Their findings are true by count and ask a person to judge, and many teams have a number of their own already, in a linter. A repository should choose that kind of rule on purpose, not meet it on trial because it switched on `core`. Codes take their pack's letter (layers.md, question 6). The letter Z is the one the book-rules work proposed for this design; the codes of all the book-rules designs are settled in one ruling, so the letter waits for it (§ Questions, question 10).

**Why X1 is edition 1, and X2 edition 2.** packs.md numbers editions by ticket, not by release: "A ticket that adds a rule to a pack gives it the next number", "So the number never depends on when a release is cut." X1 is the simpler count, so the ticket that builds the measure kind and the pack proves them on it (§ The work), and X2's ticket gives it edition 2. Both ship in the release that creates the pack, so a repository that switches the pack on writes `reviewed = 2` from the start (§ Questions, question 13).

**`proctor packs`** gets a block for the pack, with the fixed `found` line `nothing to set up`: the pack needs nothing.

```
complexity (edition 2): any code in a supported language, where a team wants a limit on how big a function grows
  needs: nothing
  here: on, level flagged, reviewed 2
  found: nothing to set up
```

**`proctor explain no-deep-nesting`** prints a second line under the pack line, from the registry: `threshold: 4 by default, from 1 to 8; a repository sets it with thresholds.no-deep-nesting`. The line arrives in two parts. The rule's ticket prints `threshold: 4 by default`. The range and the part after the `;` arrive with the `[thresholds]` table, whose ticket also holds the function that computes the range (§ The work), so no release documents a table it refuses. The SARIF help is the same text, so it gains the line. The explanation itself doesn't state the default in prose: one fact, one place.

### The level: `flagged`, for both

*Code Complete* gives the procedure: a finding is "a warning sign", and you "should have a good reason" not to act on it. That's `flagged` with an `allow`: printed for a person to judge, failing a build only under `--strict`, and argued in the code where the answer is no. `required` would fail builds over a number that the books themselves don't agree on. `report-only` would hide the finding from the agent that's writing the fifth level right now, which is the moment the finding is cheapest to act on.

One condition. A recommended level never changes after a rule ships (packs.md), and the bar for a level above `report-only` is fewer than one false alarm in ten findings (limits-flags-and-sleeps.md, the maintainer's bar). Neither rule has been run on real code yet. So before the release that holds them, the coordinator runs each at its default on the 2,000-file Java and TypeScript monorepo the earlier designs used, records the counts here under "What it finds today", and a maintainer judges a sample of twenty findings of each rule. A false alarm is a finding where the code is right as written.

- **Two or more false alarms in twenty** is one in ten or worse, so that rule's recommended level becomes `report-only` before it ships, as C1's did.
- **None** keeps `flagged`.
- **One** is too close to call from twenty: twenty is a thin sample for a one-in-ten bar. The maintainer judges twenty more, and four or more in the forty sends the rule to `report-only`.

**That measure covers Java and TypeScript only.** The Rust and C# translations get no false-alarm measure from it: Rust's value-`if` and `let … else`, and C#'s primary constructors and expression-bodied members, ship on the strength of the reasoning above. For Rust, the coordinator also judges proctor's own findings (test 11) as part of the same decision. C# has no sample, and that's a known gap of the level, which the maintainer accepts or rules on (§ Questions, question 7).

## How we'll know it works

Through the built binary, as the other rules are tested:

1. The example test passes for each rule in Rust, Java, TypeScript, TSX and C#, at the rule's default. For X2, each kind in "Adds a level" has a marked line where it's the first block past the limit; for X1, each kind in "Declarations counted" has a marked line with eight parameters. Removing one node kind from a rule's table fails the test, and the report shows one red run for each kind.
2. Near misses in the good files. For X2: a block at exactly level 4; an `else if` chain of ten arms at level 1; a `match` or `switch` with many arms, each holding an `if` at level 2; `using`, `lock`, `synchronized` and `unsafe` blocks, and a C# `switch` expression, that would be level 5 if they counted; nested `?:`; JSX. **For each kind in "Starts the count at 0" that can sit inside a function**: the kind at level 4, whose own body nests four more. That's a `fn` declared inside a function, a closure and an `async` block in Rust (only a nested `fn` shows whether `function_item` is in the list, because a top-level `fn` counts from 0 either way); a lambda in Java, and a local class and an anonymous class whose field initialiser holds a `switch` expression with the nesting inside it (through a method, the method's own restart would hide the class's); a lambda, an anonymous method and a local function in C#; an arrow function, a function expression, a generator and a function declaration in TypeScript and TSX. Removing that kind from the restart list makes the walk count through it and fails the test, and the report shows one red run for each kind. For X1: seven parameters; seven and `self`; seven and a typed `self: Pin<&mut Self>`; seven and C#'s extension `this`; seven and TypeScript's `this: Foo`; a destructured parameter of ten names; varargs as the seventh; an `impl Trait for Type` method, an `@Override` method, a C# `override` and an explicit interface implementation with nine; an `extern` block, an `extern "C" fn`, a `native`, a C# `extern` and a `declare function` with nine; a TypeScript function overload signature, a class method overload signature and a constructor overload signature, each with nine; an object literal's method and arrow property with nine; a Java and a C# record of ten components; a lambda with eight passed as an argument.
3. The bad files add the cases that a wrong count would miss. For X2: two separate regions in one function give two findings; a block inside a flagged block isn't marked; `else { if … }` counts; a value-`if` in Rust; a `let … else` with a level inside its `else`; a `catch` body at the `try`'s level plus one; code outside any function, counted from 0, in each language: a Rust `const` initialiser, a Java field initialiser, C# top-level statements and a field initialiser, a C# expression-bodied property (which restarts the count, with the same result), TypeScript top-level code and a `namespace` body. For X1: a constructor, a C# primary constructor, a lambda in a variable with typed parameters, a Rust closure and a Java lambda with untyped parameters, an interface method, each with eight. Two cases sit in the bad file because their parts can't be split between files, and the unmarked part is the near miss, since the example test fails on a finding at any unmarked line: a TypeScript interface with three overloads of one method, each with nine, where only the first is marked; and a C# `partial` method with nine, where the declaration with no body is marked and the body isn't.
4. `proctor check` with `[thresholds] no-deep-nesting = 3` flags a level-4 block that the default leaves alone, and with `no-deep-nesting = 5` leaves a level-5 block alone. The same for X1 at 5 and 9. The finding's words carry the count and the limit that applied.
5. Each row of "When the table is wrong" makes `proctor check` exit 2 and name the key. `proctor packs` on the same file doesn't stop. A valid `[thresholds]` line for a rule that's `off` is no error. `[thresholds]` in a person's user configuration is refused. The unknown-key error lists the five tables, and the three existing tests that assert its words (in `tests/check.rs`, `tests/hook_pre_tool.rs` and `tests/layers.rs`) change with it.
6. With `[thresholds]` in the file, a hook call still reads its gates, and a bad threshold doesn't break a gate.
7. Fingerprints, both ways. A finding of either rule keeps its fingerprint when ten lines are added above it. A X1 finding keeps its fingerprint when the threshold changes. A X2 finding keeps its fingerprint when a line inside the flagged block's body changes. A X2 finding moves when the threshold changes: at a lower threshold the finding is at the block around it, with another fingerprint, and the test asserts that. A fingerprint changes when X2's condition, or X1's list, changes.
8. `proctor explain no-long-parameter-list` prints `pack: complexity (edition 1); recommended level: flagged` and the threshold line; `proctor explain no-deep-nesting` prints `pack: complexity (edition 2); recommended level: flagged` and its threshold line. `proctor explain size` lists the rules the pack holds. `proctor packs` prints the `complexity` block.
9. The `agent` format gives each rule's agent words, with the gaps filled, and nothing that names `[thresholds]` or `.proctor/`.
10. The speed guard (`tests/rule_speed.rs`) covers both rules: its generated file gains a function nested past the default and a function with a long parameter list, so each measure rule is timed on the shape it counts.
11. `proctor check` on proctor itself with `complexity` on, through the built binary: each finding is fixed, or given an `allow` with a reason, in the ticket that adds the rule.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere before you add `[thresholds]`. Switch the pack on at `level = "report-only"`, read the findings for about a week with `proctor check --include-report-only`, and decide the numbers then: if the team has a number already, in ESLint or Checkstyle, write it in `[thresholds]` so the two tools agree. Raise the level when fewer than one finding in ten is a false alarm.
- **In proctor's own repository.** After a release that knows the `complexity` pack is installed, for the reason packs.md gives: a `[packs]` line that names a pack the released proctor doesn't know is an error, and the hooks that gate agents on proctor are the released proctor. proctor sets no `[thresholds]`: it runs at the defaults it ships.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **The measure kind, the `complexity` pack, and X1 `no-long-parameter-list`** in Rust, Java, TypeScript, TSX and C#, at its default of 7, edition 1. The walk, the words with gaps, the fingerprint of name and list, the rule's `explain.md`, the threshold line of `proctor explain` without its last part (`threshold: 7 by default`), the `complexity` block of `proctor packs`. The `complexity` line in `tests/explain.rs`, beside its `core_line` helper. The registry's facts test in `src/rules/mod.rs` (`the_registry_holds_the_rules_of_core_and_layers_at_the_editions_and_levels_of_their_designs`) gains `complexity` and X1. The speed guard's generated file gains a long parameter list. A CHANGELOG entry: the new pack. Tests 1 to 3 for X1, 7 for X1 without its threshold clause, 8 for X1, 9 to 11. `tier = "strong"`: the others build on it | none |
| 2 | **`[thresholds]`**, in the one list of permitted top-level keys; every row of "When the table is wrong"; the five-table words in the three tests that assert them; the function that computes the top of a range; the last part of the threshold line, `, from 1 to 14; a repository sets it with thresholds.no-long-parameter-list`, and the same for X2 if ticket 3 has landed. A CHANGELOG `### Consumer impact` entry: the new table, and that an older proctor and its hooks refuse the file, so upgrade everywhere first. Tests 4 to 6, and test 7's threshold clauses | 1 |
| 3 | **X2 `no-deep-nesting`** in Rust, Java, TypeScript, TSX and C#, edition 2. Its `explain.md` and its line in `tests/explain.rs`; the registry's facts test gains X2; the speed guard's generated file gains a deeply nested function. A CHANGELOG entry. Tests 1 to 3 for X2, 7 and 8 for X2, 9 to 11, and test 4 and test 7's threshold clause for X2 if ticket 2 has landed | 1 |
| 4 | **The measure on the monorepo** (coordinator): the counts in "What it finds today", the samples of § The level, proctor's own Rust findings, and the level of each rule settled before the release | 1 and 3 |
| 5 | **proctor's own repository** switches `complexity` on | a release that holds 1 to 4, installed |

Tickets 2 and 3 can run in either order. Whichever lands second carries X2's part of tests 4 and 7, and X2's full threshold line. No ticket needs a new dependency. A ticket that finds it wants a crate stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, Scope rule 4.** "thresholds" becomes "thresholds: the number of each rule that counts, in `[thresholds]` (size-limits)".
- **`docs/foundations.md`, Rule and language decisions.** "A rule's default threshold never changes, for the reason its recommended level never changes."
- **[Packs](packs.md).** In "The promise, exactly", "A rule's recommended level never changes" gains "nor does its default threshold ([size limits](size-limits.md))".
- **[The check engine](check-engine.md).** The list of permitted top-level keys gains `[thresholds]`, after `[layers]`. "For the implementer" gains the measure kind. § The fingerprint gains X2's: the block's head, not its body, and a finding that moves with the threshold.
- **[Pattern rules](pattern-rules.md).** § What a rule is made of gains the measure rule's folder: no YAML, the node kinds in `rule.rs`, and examples as a pattern rule has them.

## Not in this design

- **A limit on a function's length.** *Clean Code* gives a number for it, and the measure kind would serve it. Left out to keep this design to the two rules the books back best.
- **A threshold for each language.**
- **Complexity measures** (cyclomatic, cognitive). They count something else, and the linters above already do.
- **The thresholds in `proctor packs`.** The `here` line says whether the pack is on, not what it counts. A later design can add them if people ask, and with them a stop on a bad `[thresholds]`.

## Where the first implementation differs from this text (#129)

Ticket 1 built X1 and the measure kind. Each point below is a choice of that implementation, and a change to one is a change to this list.

- **The facts line names X1's languages.** A measure rule holds its languages as a list in the registry, as a pattern rule does through its patterns, so `proctor explain no-long-parameter-list` prints `pack: complexity (edition 1); recommended level: flagged; languages: Rust, Java, TypeScript, TSX, C#`, then `threshold: 7 by default`. Test 8 quotes the line without the languages part. The same list lets the trial filter of [rules for one language](language-rules.md) § The policy read a measure rule.
- **A Rust closure counts each pattern between its bars, not each named child.** The wildcard `_` is a token in the grammar, not a named node, so `|a, _|` would count one. The count takes every child of `closure_parameters` except `|`, `,` and comments.
- **Java's `@Override` is read in its two written forms,** `@Override` and `@java.lang.Override`, as a marker annotation or as an annotation.
- **The fingerprint holds the name and the list, and also the rule, the file and the function around the name,** as every fingerprint does (check-engine.md, "The fingerprint"). The function around a method's name is the method itself, and around a closure's or a lambda's name, the function that holds the variable.
- **Two TypeScript forms that the table does not name are not counted:** a function with no name after `export default`, which has no name for the finding to start at, and a generator function expression (`function*`) that is the value of a variable or a field. `explain.md` lists both in "What it misses, by design".
- **A C# `partial` class or struct is counted at its primary constructor.** Only a `partial` method has a declaration with no body beside one with a body, so only the body of a `partial` method is left out.

## Where the second implementation differs from this text (#130)

Ticket 2 built `[thresholds]`. Each point below is a choice of that implementation, and a change to one is a change to this list.

- **The messages list the rules that take a threshold in alphabetical order,** not in the order of the registry, so that the list reads as the table "When the table is wrong" writes it: `no-deep-nesting and no-long-parameter-list`. Until X2 lands, the list holds `no-long-parameter-list` alone.
- **A rule's registry entry holds the words of its range,** in the field `limit_is` of its measure (`the most parameters a function may take`), beside its default. The message of a value out of range reads them, so a rule that takes a threshold has no other words to write for it.
- **The top of the range is one function,** `Measure::top_threshold`, and the bottom is one constant, `Measure::LOWEST_THRESHOLD`. The check, the messages and `proctor explain` read both.
- **The table is read in `src/thresholds.rs`,** as the layer map is read in `src/layers.rs`. `proctor check` hands it to the count as it hands over the layer map, and a rule with no line counts by its default.

## Where the third implementation differs from this text (#131)

Ticket 3 built X2. Each point below is a choice of that implementation, and a change to one is a change to this list.

- **The `let … else` is the `else` block, not the declaration.** The count treats the `block` in the `alternative` field of a `let_declaration` as the block that adds a level, and starts the finding at the `let` keyword. The result is the one the table gives: the value of the `let` and the code after it are at the level of the `let`, and the code in the `else` is one level below. The `let_declaration` kind is in no table.
- **A Java `class_body` restarts the count wherever it is,** not only inside a function. Outside a function the count is at 0 already, so the result is the same, and the list has one rule less. The `block` child of a `class_body` (an initializer block) is not a kind of its own: the `class_body` around it restarts the count.
- **Some restart kinds change no count that an example can show.** A method, a constructor, a destructor, an operator, a property, an indexer and an accessor can stand in no function, and the count is at 0 at each of them already, so no `good` example can show that the count needs them. They stay in the tables as the design lists them. The unit test that takes each kind out of the tables names only the kinds that can stand inside a function (Rust: `fn`, closure, `async` block; Java: lambda, `class_body`; C#: lambda, anonymous method, local function; TypeScript and TSX: each kind of the table).
- **A C# field initialiser and an expression-bodied property have no `bad` line.** Neither can hold a block that adds a level: a lambda in them restarts the count, and a `switch` expression adds none. The `bad` file holds the other C# cases of test 3: top-level statements, and the body of an accessor, which counts from 0.
- **The finding covers the head of the block.** Its width is the first line of the head, such as `if order.is_paid()`, so the `full` format underlines the head, and the fingerprint holds the same text.
- **The walk keeps its own stack.** A source nested a thousand levels deep gives one finding and does not overflow the stack of a thread.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **Can a repository set the number?** Recommended: yes, one number for each rule, in `[thresholds]`, from 1 to twice the default, with a default that never changes. The number is the part of these rules that teams disagree on, and a team that has one already should be able to keep it. Other choices: a fixed number, with `allow` for every disagreement (simplest; no new table; but correct code collects comments); a number for each language (a function passes in one language and fails in another).
2. **The table: `[thresholds]`, keyed by the rule's slug, in a repository's file only?** Recommended: yes. `docs/foundations.md` already lists "thresholds" among what a repository configures, and the slug is the one permanent name. Other choices: keys of their own, such as `max-nesting-depth` (a second name to keep in step with the slug); a table on the `[rules]` line, `no-deep-nesting = { level = "flagged", threshold = 4 }` (it ties the number to naming the rule's level, so a repository that uses packs would have to take the rule out of its pack's ceiling to change a number).
3. **The range: 1 to twice the default, computed in one place?** Recommended: yes, so a typo can't switch a rule off. Other choices: no top (`70` for `7` passes silently); a top written for each rule, with its own argument.
4. **A measure kind in Rust code, not YAML?** Recommended: yes. A YAML can't hold a number that a repository sets, and a YAML written from a template at run time is a second language nobody tests. The kind costs one new `RuleKind` and Rust code that mutation testing can reach. The other choice is a YAML for each rule at a fixed number, which only works if question 1 is answered "fixed".
5. **The defaults: 4 levels and 7 parameters?** Recommended: yes. For parameters, *Code Complete* gives seven with a reason, and it's Checkstyle's, Sonar's and clippy's default (from general knowledge). For nesting, the book says three, but it says it of "a loop", in "How Long Should a Loop Be?", and the research notes record that it calls four-level code "adequate". Four is ESLint's default (from general knowledge). It also keeps the four-level form of the `try`-around-a-loop false alarm below the line; the five-level form in § False alarms is still flagged. The default never changes, so the safer number is the one to ship: a repository that wants the book's three writes `no-deep-nesting = 3`, and one line costs less than a default that cries wolf for good. Other choices: 3 levels, the book's number and Sonar's default, with more findings and more of them disputed; 3 parameters, *Clean Code*'s and ESLint's, which would flag a large share of all functions.
6. **The pack: a new `complexity` pack?** Recommended: yes, for the reason in "The `complexity` pack": a repository should choose a rule about readability on purpose. The other choice is `core`, editions 3 and 4, where every repository with `core` on meets them on trial.
7. **The level: `flagged` for both, by the measure of § The level?** Recommended: yes, with that measure deciding: two or more false alarms in twenty, or four or more in forty, send a rule to `report-only` before it ships. The measure covers Java and TypeScript, with proctor's own Rust; C# has no sample, and the recommendation accepts that gap. Other choices: `report-only` now, as C1 is, at the price of the agent never seeing a finding; `required`, which would fail builds over an arguable number; a C# sample from another codebase before the level is fixed.
8. **The count choices.** Recommended, each as decided above: a closure or lambda starts X2's count again; `try` is a level; a constructor counts for X1, and so does a C# primary constructor, but a record doesn't; a lambda counts for X1 when it's the value of a variable or field, and not in an object literal. The one most worth a ruling is the constructor. Counting it flags every service with many injected dependencies, which is the smell, and also a large share of the findings in a Spring or ASP.NET codebase. The other choice is to leave constructors out, and miss that smell.
9. **Where X2's finding goes, and whether it survives a new threshold.** Recommended: one for each region, at its outermost block past the limit, and a finding that moves when the threshold changes, as § X2 says. The finding is the block to move and the `allow` has one place; the price is that a new threshold gives new fingerprints and strands old `allow` comments, which A3 then reports. A threshold changes rarely, and on purpose. Other choices: one finding for each function, at its name (the fingerprint survives a threshold change, but the person has to find the block); an anchor at the region's level-1 block with `{depth}` in its head (it survives a threshold change, but two regions under one level-1 block collide); one finding for each block past the limit, as ESLint does (a block three past the limit gives three findings for one problem).
10. **The slugs and codes: `no-deep-nesting` X2 and `no-long-parameter-list` X1?** Recommended: the slugs as written. Slugs are permanent, and these say what the rules find. The letter Z is a proposal that waits for the one ruling on the codes of all the book-rules designs. Codes are nicknames.
11. **Is a C# `switch` expression a level?** Recommended: no, like `?:`. Its arms can hold only an expression, and `return kind switch { … };` is everyday modern C#, so counting it would flag ordinary code. Java's `switch` expression stays a level: its rules can hold a block, and its grammar doesn't tell the statement from the expression. The other choice is to count it as Java's is, and name it among the false alarms.
12. **Does a bad `[thresholds]` stop `proctor packs`?** Recommended: no, as packs.md rules: only `[packs]`, `[rules]` and what a pack's `found` line reads stop it, and the `complexity` pack's `found` line reads nothing. The other choice is a stop, which is a change to packs.md first, and would only earn its place once `proctor packs` shows thresholds.
13. **X1 at edition 1 and X2 at edition 2, or both at edition 1?** Recommended: editions 1 and 2, as packs.md numbers them, by ticket. The price is that every repository that switches `complexity` on writes `reviewed = 2` from day one, although no release ever held the pack at edition 1. Other choices: one ticket for both rules, which is too large for one context; a change to packs.md that lets a pack's rules share edition 1 until the pack's first release, which makes the number depend on when a release is cut, the thing packs.md rules out.
