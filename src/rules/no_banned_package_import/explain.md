# no-banned-package-import (L3)

A layer imports a package that its `banned-packages` list names.

This rule reads the layer map in `.proctor/config.toml`: each layer's files, and the packages each layer bans. It works the same in Rust, Java, TypeScript and C#, because it reads only the name that an import is written with. It follows nothing, so aliases, crate names and build files don't stop it.

```toml
[layers.domain]
paths = ["src/main/java/com/example/orders/domain/**"]
may-import = []
banned-packages = ["org.springframework", "jakarta.persistence"]
```

## What it catches

An import in a checked file of a layer, when its name is banned by an entry of that layer's `banned-packages` list. An entry is a name, written the way the language writes it. It bans its own name and everything under it. There are no wildcards. The finding starts at the name.

| Language | What proctor reads | The entry `x` bans |
|---|---|---|
| Java | the name in `import` and `import static`, with or without `.*` | `x`, and any name that starts with `x.` |
| C# | the name in `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each with `global` | `x`, and any name that starts with `x.` |
| TypeScript | the string of every import form that L1 reads, when it isn't relative. `import type` counts | `x`, and any string that starts with `x/` |
| Rust | every path in a `use` line; in the rest of the code, every path of two or more parts (`sqlx::query(..)`), which includes the path of an attribute (`#[tokio::main]`) and of a macro (`sqlx::query!(..)`); and the name in `extern crate x;`. A leading `::` is dropped. A path that starts with `crate`, `super` or `self`, or with a module that the same file declares (`mod name;` or `mod name { … }`), isn't read. A crate is written as code writes it: `tokio_util`, not `tokio-util` | `x`, and any path that starts with `x::` |

One list serves every language in the layer: `"react"` can only ever match TypeScript, and that's fine. When two entries ban one import (`org` and `org.springframework`), the message names the longer. `org.springframeworkx.Foo` isn't under `org.springframework`.

A file in no layer isn't checked, and neither is a layer with no list. A file that `check.exclude` skips is never the source of a finding.

## Why it matters

A framework in the business objects makes them hard to build and test without the framework. Robert Martin, in *Clean Architecture*: "Your Entity objects should be plain old objects that have no dependencies on frameworks or databases or other complications." This is the rule that keeps the web framework and the database library out of the domain. Java and C# are where it bites hardest: a Spring annotation here, a JPA or Entity Framework attribute there.

It's a rule of its own, and not part of L1, because L1 asks which file an import leads to, and it can answer only in Rust, TypeScript and Java. This rule asks what the import says, and never follows it.

## When proctor stops instead

Two mistakes would make this rule pass for ever and prove nothing, so `proctor check` stops with exit code 2 and names the file and the key:

- **No layer has a `banned-packages` list.** There is nothing to check.
- **An entry matches no import in any checked file of the repository,** in a layer or not. A ban on a package that nobody imports is a typo, or a ban with nothing to guard. Only checked files count. So you can't ban a package before the first file uses it, and the commit that removes the last import of a package removes its entry too. A package that the code uses only in forms this rule can't read (a derive, a name written in full, an implicit using) can't be banned.

A repository that reviewed the pack at an edition before 3 runs this rule on trial. With no `banned-packages` list in any layer, the rule waits, and one line on stderr says what it needs.

## False alarms and what to do

- **A Rust module of your own with a banned crate's name, brought in from another file.** A module the file declares itself (`mod http;`) is skipped. But `use crate::http;` followed by `http::get(..)` matches the entry `http`, because nothing on that line says the name is yours. Answer: write `crate::http::get(..)`, or an `allow` comment.
- **Test code inside the layer** that uses the framework's test helpers. Answer: an `except` glob for the tests, or an `allow` comment.

## What it misses, by design

- **A name written in full with no import:** `@jakarta.persistence.Entity` on a class, `Microsoft.EntityFrameworkCore.DbContext` in a C# base list.
- **C# usings that apply to a whole project:** a `global using` is checked in the file that holds it, and its effect on every other file isn't seen. Nor is a `<Using Include="…">` or implicit usings in a `.csproj`.
- **A wrapper or a re-export.** If `shared` re-exports a framework type, the domain imports `shared`, and the framework's name never appears.
- **A framework base class reached through another layer.**
- **Rust attribute arguments and macro bodies.** What's inside the brackets of `#[derive(sqlx::FromRow)]`, and anything inside a macro call, reach the syntax tree as loose tokens. (The attribute's own path and a macro's own path are read.)
- **Rust crates under another name:** a crate renamed in `Cargo.toml`, and `extern crate sqlx as db;`, where the `extern crate` line is flagged and the later `db::` paths aren't.
- **A bare name in Rust code.** Outside a `use` line, one word alone (`let redis = …`) is never read as a package.
- **An entry narrower than the import.** The entry `jakarta.persistence.Entity` doesn't match `import jakarta.persistence.*;`. Ban the package, not the type. There's no way to ban a package and let one name under it through, short of an `allow` comment.
- **TypeScript with no import to read:** JSX that uses React through the automatic runtime; `import(x)` with a computed `x`; a `/// <reference types="…" />` line; and types that are simply in scope.
- **A name spelt another way.** `node:fs` isn't under the entry `fs`. Write the entry as the code writes the import.
- **Java code in the framework's own package,** which needs no import.

## Bad

```java
// src/main/java/com/example/orders/domain/Order.java, in the layer `domain`
import jakarta.persistence.Entity;
```

```rust
// src/domain/order.rs, in a layer that bans `sqlx`
use sqlx::FromRow;
```

## Good

```java
// The domain keeps plain types.
import java.util.List;
```

## The fix

Take the framework out of the file: keep plain types in this layer, and put the code that needs the framework in a layer that may use it.
