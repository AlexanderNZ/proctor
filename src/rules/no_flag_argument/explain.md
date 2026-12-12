# no-flag-argument (F2)

A public function is two functions picked by a boolean argument.

Recommended level: `flagged`. The rule points a person at a function that looks like two functions, and the person judges. It is not `required`, because a pattern cannot see the callers: a boolean that callers compute from data is a fair argument, and only the callers show that. Run it as `report-only` for about a week in a new repository, read the log, and move it to `flagged` if fewer than one finding in ten is a false alarm.

## What it catches

A public function whose whole body is one `if` on one of its own boolean parameters, with an `else`. The `if` can test the parameter (`if flag`) or its negation (`if !flag`). That body is two functions, and the boolean picks one. A comment before the `if` does not change this.

An `else if` chain counts too: the flag still picks the first branch against all the others.

What counts as public, and what counts as a boolean parameter, depends on the language:

| Language | Public | Not counted |
|---|---|---|
| Rust | `pub fn` | `pub(crate)`, `pub(super)`, private functions, and methods inside an `impl Trait for Type` block (the trait fixes the signature) |
| Java | `public` methods | constructors, methods marked `@Override`, methods declared in an interface |
| C# | `public` methods | constructors, `override` methods, interface members |
| TypeScript and TSX | exported functions (`export function f`, `export const f = (…) =>`) and the methods of an exported class that are not `private`, `protected`, `#name` or `override` | anything that is not exported |

A boolean parameter is `bool` in Rust; `boolean` or `Boolean` in Java; `bool` or `bool?` in C#; and in TypeScript `boolean`, `flag?: boolean`, or a parameter with no type and a default of `true` or `false`.

In Rust, the finding starts at `pub fn`, after any attribute such as `#[must_use]`. An `allow` comment goes on the line just before `pub fn`.

## What it leaves alone

- A function that only starts with a check, such as `if dry_run { return Ok(()); }`, and then does more work.
- A body that is only `if flag { A }`, with no `else`.
- An `if … else …` followed by another statement, or one that comes after other statements.
- A boolean that is used later in the body, passed on, or stored.
- An `if` on something else: a field (`if self.flag`), a call, or a condition with more in it (`flag && other`).
- A parameter that is not a boolean.
- A private function, `pub(crate)`, a function that is not exported, an override, a constructor, and a method that an interface or a trait fixes.

## Why it matters

`pub fn save(&self, overwrite: bool) { if overwrite { … } else { … } }` is two functions that share one name. A caller that writes `save(true)` says nothing to a reader: the reader must open `save` to learn what `true` means. Martin Fowler ("FlagArgument") and Robert Martin (*Clean Code*, chapter 3) both name this. Two functions, such as `save_new()` and `overwrite()`, say what they do at each call.

## False alarms and what to do

- **A boolean that callers compute from data.** Fowler's article accepts a boolean that comes from data, for example `Format::default_for(stdout_is_terminal: bool)`, where each caller passes the result of a check and no caller writes `true` or `false`. A pattern cannot see the callers, which is why the recommended level is `flagged`. Say why in an `allow` comment, for example `// proctor: allow no-flag-argument: callers pass whether the output is a terminal, never a literal`. A coding agent says so in its report, and a person decides.
- **A method that implements an interface or a trait without saying so.** The signature is fixed, so the method is not two functions by choice. This is a C# method that implements an interface with no keyword, a Java method that overrides with no `@Override`, and a TypeScript method that implements an interface. Say so in an `allow` comment.
- **A `pub fn` in a private Rust module.** It is not public outside the crate, but a pattern cannot tell. Say so in an `allow` comment, or make it `pub(crate)`.

## What it misses, by design

- A body that picks with a `match` on the boolean, a ternary (`flag ? a : b`) or an expression body (`=> flag ? 1 : 2`).
- A TypeScript function that an `export { f }` clause exports, a function in an object literal, and `export var`.
- A parameter of another type, such as `Option<bool>` in Rust, or a `bool` behind a reference.
- In Rust, code inside a macro call reaches the syntax tree as plain tokens, so a function that a macro writes is not seen. This holds for every rule.

## Bad

```rust
pub fn save(overwrite: bool) {
    if overwrite {
        write_over();
    } else {
        write_new();
    }
}
```

```java
public void save(boolean overwrite) {
    if (!overwrite) {
        writeNew();
    } else {
        writeOver();
    }
}
```

```typescript
export function save(overwrite: boolean) {
  if (overwrite) {
    writeOver();
  } else {
    writeNew();
  }
}
```

```csharp
public void Save(bool overwrite)
{
    if (overwrite)
    {
        WriteOver();
    }
    else
    {
        WriteNew();
    }
}
```

## Good

```rust
pub fn save_new() {
    write_new();
}

pub fn overwrite() {
    write_over();
}
```

```java
public void saveNew() {
    writeNew();
}

public void overwrite() {
    writeOver();
}
```

```typescript
export function saveNew() {
  writeNew();
}

export function overwrite() {
  writeOver();
}
```

```csharp
public void SaveNew()
{
    WriteNew();
}

public void Overwrite()
{
    WriteOver();
}
```

## The fix

Split it into two functions whose names say what each does.
