# no-deep-nesting (X2)

Blocks nested deeper than the limit in one function are hard to follow; return early, or move the inner part out.

The rule counts the levels of nesting in each function and reports each region that goes past the limit. The limit is the threshold in the line above. The count is exact, and the tables below say what it counts, so a finding is never an argument about whether an `else if` is a level. Whether to act on a finding is a person's call: a finding is a warning sign, not proof of a defect.

## What it catches

A block of control flow that takes its function past the limit of levels, in Rust, Java, TypeScript, TSX and C#. It is a rule of the `complexity` pack.

A **level** is a block that runs only on a condition, runs more than once, or may stop part-way and go to another block. A block at the top of a function's body is at level 1. A counted block inside it is at level 2, and so on. Every other construct is one of three things: the same level as the block it belongs to, no level at all, or a new function, which starts the count again at 0.

| | Rust | Java | C# | TypeScript and TSX |
|---|---|---|---|---|
| **Adds a level** | `if`, `if let`, `match`, `for`, `while`, `while let`, `loop`, the `else` block of `let … else` | `if`, `for`, enhanced `for`, `while`, `do`, `switch` (statement and expression), `try` (also with resources) | `if`, `for`, `foreach`, `while`, `do`, a `switch` statement, `try` | `if`, `for`, `for … in`, `for … of`, `while`, `do`, `switch`, `try` |
| **The same level as the block it belongs to** | `else if`, `else`, each `match` arm | `else if`, `else`, each `case`, `catch`, `finally` | `else if`, `else`, each `case`, `catch`, `finally` | `else if`, `else`, each `case`, `catch`, `finally` |
| **No level** | a bare block `{ }`, `unsafe { }`, a `match` guard, a macro call | `synchronized`, a labelled statement, a bare block, `?:` | a `switch` expression and its arms, `using`, `lock`, `fixed`, `checked`, `unsafe`, a bare block, `?:` | a bare block, `?:`, `&&`, `?.`, JSX |
| **Starts the count at 0** | `fn`, a closure, an `async` block | a method, a constructor, a lambda, an initializer block, a class declared inside a method, an anonymous class | a method, a constructor, a destructor, an operator, a property or an indexer (also with an `=>` body), an accessor (`get`, `set`, `init`, `add`, `remove`), a local function, a lambda, an anonymous method | a function, a method, an arrow function, a function expression, a generator, a class `static` block |
| **Code outside any function** | `const` and `static` initialisers | field initialisers | top-level statements, field initialisers | a module's top-level code, a `namespace` body |

Code outside any function is counted from 0, as if the code of each file that is outside its functions were one more function.

The cases that are easy to argue about:

- **`else if` does not add a level.** The grammars nest the second `if` inside the first one's `else`, but a reader reads a chain, at one level. A chain of ten `else if` at level 1 is level 1. An `else { if … }`, with the `if` inside a block of its own, is a real level, and counts.
- **A `match` or `switch` is one level, and its arms are not another.** In `match x { A => if c { … } }` the `match` is level 1 and the `if` is level 2. A `case` that holds a loop puts the loop one level below the `switch`.
- **`try` is a level, and `catch` and `finally` are at its level.** A `try` runs once and on no condition, but its code may stop part-way and go somewhere else, which is what a reader has to keep in mind.
- **A closure or lambda starts again at 0.** It is a routine of its own, and the fix is to "break out a routine". A callback inside a loop is the price of this choice (see "What it misses, by design").
- **Rust's `if` used as a value counts; `?:` does not.** `let x = if a { 1 } else { 2 };` is an `if` with blocks, which can hold statements. `a ? b : c` is an expression and can't.
- **C#'s `switch` expression is no level; Java's is one.** The test is whether the construct can hold statements. The arms of a C# `switch` expression hold only a pattern, a `when` and an expression, like `?:`, so `return kind switch { … };` adds nothing. The rules of a Java `switch` expression can hold a block of statements, and its grammar uses the same node for the statement, so it counts. A Rust `match` arm can hold a block, so `match` counts.
- **`let … else` is a level for the code in its `else`.** The code after it is not inside it, so the guard that this rule's fix recommends adds no level to the rest of the function.
- **Only the syntax counts, not the layout.** A one-line `if (a) if (b) x();` with no braces is two levels.

**Where a finding starts.** One finding for each region that goes past the limit, at its outermost block: on each path from the function's body down, the first block whose level is above the limit. The blocks inside it are not findings of their own, and a function with two separate regions past the limit gets two findings. The finding starts at the block's first keyword (`if`, `for`, `match`, `try`, `let`; in a labelled Rust loop such as `'outer: loop`, at `loop`, after the label), and an `allow` comment goes on the line before it. The words say the deepest level that the region reaches, so a person sees how far past the limit it goes.

The block that is flagged is the one at the level after the limit, so a repository that changes the limit moves the finding: lower it, and the finding moves out to the block around the old one. An `allow` comment before the old block then suppresses nothing. The fingerprint holds the block's head, its text from the keyword to the start of its body, such as `if order.is_paid()`. A change inside the body, or lines added above, keeps the fingerprint. A changed condition changes it.

## Why it matters

Steve McConnell's *Code Complete* gives a number and a reason: "Limit nesting to three levels. Studies have shown that the ability of programmers to comprehend a loop deteriorates significantly beyond three levels of nesting." It also says what a finding means: "Deep nesting is a warning sign that indicates a need to break out a routine or redesign the part of the code that's complicated. It doesn't mean you have to modify the routine, but you should have a good reason for not doing so if you don't."

The books and the linters disagree on the number, and the book's three is stated for loops. The limit of this rule is the threshold in the line above, and a repository that has settled on another number can set it.

## The allow cases

*Code Complete* names its own exception: "you should have a good reason for not doing so". That is an `allow` comment with the reason, on the line before the block, for example `// proctor: allow no-deep-nesting: the nesting is the shape of this parser`.

The book also says why the fix is not free: "you can't reduce the nesting level for free; you have to put up with a more complicated test in return for the reduced level of nesting." Weigh that trade before you rewrite a finding away.

## False alarms and what to do

- **A parser, a tokenizer, a state machine, a visitor.** The nesting is the shape of the problem. Say so in an `allow` comment.
- **A `try` around a loop that handles each item, inside a check, with a check of its own in the loop.** `if (enabled) { try { for (…) { if (…) { if (…)` is five levels by the count, and many readers would not call it deep. Move the body of the loop into a function of its own, which is usually the better code, or use an `allow` comment.
- **Table-driven tests with nested loops over cases.** Use a helper function, or an `allow` comment.
- **Generated code.** Leave it out with `check.exclude`.

## What it misses, by design

- **Nesting through a callback.** `if { for { items.forEach(x => { if { if` is five deep to a reader, and two counts of two and two to this rule. The count is for each routine.
- **Code inside a Rust macro call** (`tokio::select!`, `vec!`): it reaches the syntax tree as plain tokens. This holds for every rule.
- **A long flat chain**: forty `else if` arms, or a `match` with forty arms, at level 1. That is another measure, complexity, and another rule.
- **Nesting inside an expression**: `?:` inside `?:`, a C# `switch` expression inside another, long `&&` chains, nested patterns.
- **The depth of JSX.**

## Bad

```rust
fn pay(order: &Order) {
    if order.is_open() {
        for line in order.lines() {
            if line.is_taxed() {
                while line.has_more() {
                    if line.is_valid() {
                        line.close();
                    }
                }
            }
        }
    }
}
```

```java
void pay(Order order) {
    if (order.isOpen()) {
        for (Line line : order.lines()) {
            if (line.isTaxed()) {
                while (line.hasMore()) {
                    if (line.isValid()) {
                        line.close();
                    }
                }
            }
        }
    }
}
```

```typescript
function pay(order: Order): void {
  if (order.isOpen()) {
    for (const line of order.lines()) {
      if (line.isTaxed()) {
        while (line.hasMore()) {
          if (line.isValid()) {
            line.close();
          }
        }
      }
    }
  }
}
```

```csharp
void Pay(Order order)
{
    if (order.IsOpen())
    {
        foreach (var line in order.Lines())
        {
            if (line.IsTaxed())
            {
                while (line.HasMore())
                {
                    if (line.IsValid())
                    {
                        line.Close();
                    }
                }
            }
        }
    }
}
```

## Good

```rust
fn pay(order: &Order) {
    if !order.is_open() {
        return;
    }
    for line in order.lines() {
        close_valid(&line);
    }
}

fn close_valid(line: &Line) {
    if !line.is_taxed() {
        return;
    }
    while line.has_more() {
        if line.is_valid() {
            line.close();
        }
    }
}
```

```java
void pay(Order order) {
    if (!order.isOpen()) {
        return;
    }
    for (Line line : order.lines()) {
        closeValid(line);
    }
}

void closeValid(Line line) {
    if (!line.isTaxed()) {
        return;
    }
    while (line.hasMore()) {
        if (line.isValid()) {
            line.close();
        }
    }
}
```

```typescript
function pay(order: Order): void {
  if (!order.isOpen()) {
    return;
  }
  for (const line of order.lines()) {
    closeValid(line);
  }
}

function closeValid(line: Line): void {
  if (!line.isTaxed()) {
    return;
  }
  while (line.hasMore()) {
    if (line.isValid()) {
      line.close();
    }
  }
}
```

```csharp
void Pay(Order order)
{
    if (!order.IsOpen())
    {
        return;
    }
    foreach (var line in order.Lines())
    {
        CloseValid(line);
    }
}

void CloseValid(Line line)
{
    if (!line.IsTaxed())
    {
        return;
    }
    while (line.HasMore())
    {
        if (line.IsValid())
        {
            line.Close();
        }
    }
}
```

## The fix

Return early, or move the inner part into a function of its own.
