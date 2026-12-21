# no-layer-cycle (L2)

Layers import each other in a circle.

This rule reads the layer map in `.proctor/config.toml`: each layer's files. It doesn't read the `may-import` lists. A circle is a circle whether or not someone listed its arrows.

## What it catches

proctor draws an arrow from layer A to layer B when an import in a checked file of A has its target in B. An arrow is on a cycle when you can follow arrows from B back to A. The rule flags each arrow on a cycle once, at the first import that makes it (first by file path, then by line), and the message gives the shortest way back. Of two ways that are as short, it gives the first by layer name:

```
src/storage/orders.rs:2:5: required L2[no-layer-cycle] layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways
```

A cycle between two layers gives two findings, one for each direction. proctor can't know which direction is the mistake, so it shows you both ends. Fix the wrong one and both go.

An import that isn't on a `may-import` list and closes a circle can carry two findings, one from L1 and one from L2. They say two true things, and each needs its own `allow`.

proctor works out the target of an import from its text and the paths of the files git would commit, as L1 does: it follows `crate::`, `super::` and `self::` paths in Rust, and relative imports in TypeScript and TSX. In TypeScript it also follows the `paths` and `baseUrl` of the nearest `tsconfig.json` and of the files it extends. In Java it follows an import to a committed `.java` file under a source folder that the `package` lines of the checked files give. It runs no compiler.

While Java is on trial (`packs.layers.reviewed` is below 4), proctor judges the cycles twice: once with the imports of Rust and TypeScript only, and then with all of them. The findings of the first pass have the level of the rule. A finding that only the second pass finds, because the cycle needs a Java import, is `report-only` (on a Rust or TypeScript import too), so a Java import never fails a build. Set `packs.layers.reviewed = 4` to end the trial. A `[rules]` line that names this rule gives every finding its own level.

A TypeScript `import type …` and `export type … from` make no arrow. A circle of types alone doesn't break anything at run time. A line that mixes the two, such as `import { type A, b }`, makes an arrow.

A file that `check.exclude` skips is never the source of an arrow, and its imports are not counted. It can still be a target, because a target is found by its path.

## Why it matters

A circle between layers makes them one layer that is hard to change: a change in one reaches the others, and none can be built, tested or replaced alone. Robert Martin states the rule flat in *Clean Architecture*: there can be no cycles. It is also the rule for a repository that isn't ready to write its lists. Name your folders as layers, give each `may-import = "any"`, and this rule still finds the circles.

It can always be fixed: it is always possible to break a cycle and make the layers a directed graph with no circle.

## False alarms and what to do

- **Two layers that really are one.** If `orders` and `pricing` can't be pulled apart, they aren't two layers. Answer: one layer with both folders in its `paths`.
- **A Rust module with no file of its own** (written inline, moved with `#[path]`, or pulled in with `include!`) is read as its parent's file. If the parent is in another layer, the import is an arrow the code doesn't deserve. Answer: an `allow` comment.
- **An unused import** is still an import. Answer: delete it.

An `allow` on an L2 finding can go stale when someone adds an earlier import across the same two layers: the finding moves up to the new import, and the old comment is reported as covering nothing. The better answer to a cycle you mean to keep is one layer, not an `allow`.

## What it misses, by design

- **A cycle between folders inside one layer.**
- **A cycle that passes through a file in no layer.** L1 flags the import of that file.
- **C#.** A `using` names a namespace, not a file. Java imports are followed; what Java code can use with no import is in `docs/design/java-imports.md`.
- **Everything proctor can't follow:** a Rust path that starts with a name from an earlier `use`, another crate's name, a path inside a macro call, and a file outside `src/` or in `src/bin/`; an alias set only in a bundler's configuration, the `"imports"` map of a `package.json`, or a workspace package name in TypeScript; dependency injection, names in strings and re-exports. When each layer is its own crate, the imports between the crates aren't followed.

## It needs the whole repository

Every other boundary rule judges one file at a time. This one can't: whether an import closes a circle depends on every other file. It runs in `proctor check`, at commit time and in CI.

## Bad

```rust
// src/domain/order.rs, in the layer `domain`
use crate::storage::orders::Store;
```

```rust
// src/storage/orders.rs, in the layer `storage`
use crate::domain::order::Order;
```

## Good

```rust
// src/domain/order.rs: `domain` imports nothing from `storage`
use crate::shared::Money;
```

```rust
// src/storage/orders.rs: `storage` imports `domain`, and `domain` doesn't import it back
use crate::domain::order::Order;
```

## The fix

Make one of the layers depend on the other, never both ways. Move the shared code to a layer that both may use, or have the lower layer take what it needs as an argument.
