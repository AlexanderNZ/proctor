# no-long-parameter-list (X1)

A function with more parameters than the limit is hard to call correctly, and changes each time it needs more data.

The rule counts the parameters of each function and reports a function that takes more than the limit. The limit is the threshold in the line above. The count is exact, and the tables below say what it counts, so a finding is never an argument about whether `self` is a parameter. Whether to act on a finding is a person's call: a finding is a warning sign, not proof of a defect.

## What it catches

A function, a method, a constructor or a named lambda that takes more parameters than the limit, in Rust, Java, TypeScript, TSX and C#. It is a rule of the `complexity` pack.

A **parameter** is a value the caller writes at the call. A receiver that the caller writes before the dot is not one.

| | Rust | Java | C# | TypeScript and TSX |
|---|---|---|---|---|
| **One parameter each** | each parameter, whatever its pattern: `(a, b): (u32, u32)` is one; each parameter of a closure, typed or not | each parameter; varargs `String... names` is one; each parameter of a lambda, typed or not, and a lambda's single bare name | each parameter, also `ref`, `out`, `in` and one with a default; `params int[] xs` is one; a lambda's single bare name | each parameter, also an optional one, one with a default, and a parameter property (`private readonly repo: Repo`); a destructured `{ a, b, c }: Options` is one; a rest `...xs` is one |
| **Not a parameter** | `self`, `&self`, `&mut self`, and a typed receiver such as `self: Box<Self>` or `self: Pin<&mut Self>` | the receiver parameter `Foo this` | the `this` parameter of an extension method | a `this: Foo` parameter |
| **Declarations counted** | a `fn`: free, a method of an inherent `impl`, a trait's method with or without a body; a closure that's the value of a `let` | a method (also abstract, and an interface's), a constructor, a lambda that's the value of a variable | a method (also abstract, and an interface's), a constructor, the primary constructor of a class or struct, a local function, a delegate, a lambda that's the value of a variable | a function, a method of a class (also abstract), a method of an interface or an object type, a constructor, an arrow function or function expression that's the value of a variable or a class field |
| **Declarations not counted** | a `fn` inside `impl Trait for Type`; a `fn` in an `extern` block; an `extern "C" fn` | a method marked `@Override`; a `native` method; a record's components | an `override` method; an explicit interface implementation (`void IStore.Save(..)`); an `extern` method; a positional record's parameters; the body of a `partial` method | an `override` method; an overload signature, of a function, a method or a constructor; anything under `declare`; a function type `(a: A) => B`; a method or a lambda in an object literal |

In every language, a lambda passed as an argument is not counted: the function it is passed to fixed its list.

The cases that are easy to argue about:

- **A destructured parameter is one.** `function send({ to, subject, body }: Mail)` takes one value. It is the parameter object that the fix asks for, so counting its names would flag the fix.
- **Varargs is one.** Java's `...`, C#'s `params` and TypeScript's rest parameter each take a list of values that are all treated alike.
- **A signature that someone else fixed is not counted.** A Rust `impl Trait for Type`, a Java `@Override`, a C# `override` or explicit interface implementation, a TypeScript `override`: the trait or the base type decided the list, and the rule counts it there, once. Code that describes a function written elsewhere is not counted either: a Rust `extern` block or `extern "C" fn`, a Java `native` method, a C# `extern` method, a TypeScript `declare`.
- **A constructor counts.** A constructor with many injected services is the smell in its commonest form: a class with many reasons to change.
- **A record's components do not count.** A Java `record` and a positional C# `record` are data, and a record is the fix. A C# primary constructor of a class or a struct counts, also of a `partial` one, because it is a constructor.
- **An overload is counted once.** A TypeScript function, method or constructor with overload signatures is counted at its implementation. An interface or an object type has no implementation, so of its methods of one name only the first is counted. A C# `partial` method is counted at its declaration with no body, not again at its body.

**Where a finding starts.** At the function's name: for a constructor, the class's name in Java and C# and the word `constructor` in TypeScript; for a C# primary constructor, the class's name; for a lambda, the name of its variable or field. An `allow` comment goes on the line before it. The fingerprint holds the name and the parameter list, so the finding keeps it when lines are added above, and a parameter that is added or renamed gives a new one.

## Why it matters

Steve McConnell's *Code Complete* gives the number and its reason: "Limit the number of a routine's parameters to about seven. Seven is a magic number for people's comprehension." Martin Fowler's *Refactoring* says why the list grows: "long parameter lists are hard to understand, because they become inconsistent and difficult to use, and because you are forever changing them as you need more data." A caller that passes nine values in a row can swap two of the same type, and no compiler sees it.

The books disagree on the number: Robert C. Martin's *Clean Code* says "More than three is very questionable and should be avoided with prejudice." The linters disagree too. This rule says exactly what it counts, so the number is the only thing left to choose.

## The allow cases

*Refactoring* names one: a case where you "explicitly do not want to create a dependency from the called object to the larger object". Passing the parts is then the point. Say so in an `allow` comment, for example `// proctor: allow no-long-parameter-list: the parser must not depend on the request type`.

## False alarms and what to do

- **A constructor that receives injected services**, in Spring or ASP.NET. The count is right, and the class may do too much. Split the class, or say in an `allow` comment why it can't be split.
- **A Rust `new` for plain data.** Use a struct with public fields that the caller writes as a literal, or a builder.
- **A method that implements an interface or a trait without saying so**: a Java override with no `@Override`, a C# method that implements an interface with no keyword, a TypeScript class method that implements an interface. It is flagged here and at the interface. Write `@Override` in Java, and an `allow` comment in C# and TypeScript.
- **Generated code and bindings.** Leave them out with `check.exclude`.

Clippy's `#[allow(clippy::too_many_arguments)]` does not silence this rule. Its own `allow` comment does, with a reason.

## What it misses, by design

- A lambda passed as an argument, an object literal's methods, a function type, and a C# indexer's `[…]` list.
- Generic type parameters: `<A, B, C>` is not a list that a caller writes.
- In TypeScript and TSX, a function with no name after `export default`, and a generator function expression (`function*`) that is the value of a variable or a field. Neither is in the table above.
- A group of values that travels through many functions, each under the limit.
- In Rust, code inside a macro call reaches the syntax tree as plain tokens, so a function that a macro writes is not seen. This holds for every rule.

## Bad

```rust
fn book(guest: &str, room: u32, from: Date, to: Date, adults: u32, children: u32, breakfast: bool, note: &str) {}
```

```java
Booking book(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean breakfast, String note) {
    return null;
}
```

```typescript
function book(guest: string, room: number, from: Date, to: Date, adults: number, children: number, breakfast: boolean, note: string) {}
```

```csharp
Booking Book(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note) => null;
```

## Good

```rust
struct Stay { from: Date, to: Date }
struct Party { adults: u32, children: u32 }

fn book(guest: &str, room: u32, stay: Stay, party: Party, breakfast: bool, note: &str) {}
```

```java
Booking book(String guest, int room, Stay stay, Party party, boolean breakfast, String note) {
    return null;
}
```

```typescript
function book(guest: string, room: number, stay: Stay, party: Party, breakfast: boolean, note: string) {}
```

```csharp
Booking Book(string guest, int room, Stay stay, Party party, bool breakfast, string note) => null;
```

## The fix

Group the parameters that travel together into one type, or split the function.
