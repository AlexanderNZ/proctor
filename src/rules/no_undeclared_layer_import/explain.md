# no-undeclared-layer-import (L1)

A layer imports a layer that its `may-import` list doesn't name, or a file that is in no layer.

This rule reads the layer map in `.proctor/config.toml`: each layer's files, and the layers it may import. A layer may always import itself, and `may-import = "any"` means any layer.

## What it catches

An import in a file of layer A, when the file it names is:

- in a layer B that isn't A and isn't in A's `may-import` list;
- in no layer, whatever A's list says.

proctor works this out from the text of the import and the paths of the files git would commit. It runs no compiler. The one build file it reads is `tsconfig.json`, for the path aliases of TypeScript.

In Rust: every path that starts with `crate::`, `super::`, `self::`, or the name of a module that the same file declares with `mod name;`, in a `use` line or anywhere else in the code. A `use` group is one import for each path in it, and the finding is on the line of the offending path. `crate` is the nearest `src/` folder above the file. `crate::a::b::Item` names the file of the longest leading part that is a module (`src/a/b.rs` or `src/a/b/mod.rs`, then `src/a.rs` or `src/a/mod.rs`), or else the crate's first file, `src/lib.rs` or `src/main.rs`.

In TypeScript and TSX: `import … from "x"`, `import "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` with `x` written out as a string. Only a relative `x` (`./`, `../`) is followed: to `x` as written, then `x` with a TypeScript ending, then `x/index` with one, then `x` with a JavaScript ending. `./order.js` names `order.ts`, as the TypeScript compiler reads it. `import type` counts: a type is a dependency.

A file that `check.exclude` skips is never the source of a finding, but it can be the target of one: a target is found by its path. The same goes for a JavaScript file.

## Why it matters

The architecture of a repository is a statement about which code may depend on which. When it lives only in a document, the shortest path wins: a controller that calls the database, or a business object that picks up a web type because that made a test pass. This rule turns the repository's own list into a check that runs on every commit.

It doesn't pick a side on how strict layers should be. If `web` lists `storage`, a controller may read the database. The list says what's allowed.

An import of a file in no layer is a finding too. Without that, a file outside the map could re-export what a layer may not import, and the layer could import the re-export instead. With it, a file that layer code imports has to be on the map.

## False alarms and what to do

- **A shared helper folder that every layer uses.** Answer: a layer for it, named in each list that needs it.
- **The crate's first file in Rust.** `crate::Error` leads to `src/lib.rs`. Answer: put that file in a layer that the others list, or better, move what's shared into a module of its own.
- **A Rust module with no file of its own** (written inline, moved with `#[path]`, or pulled in with `include!`) is read as its parent's file. Answer: an `allow` comment.
- **An unused import** is still an import. Answer: delete it.
- **You can't map two folders and leave the rest.** Answer: a catch-all layer, `paths = ["src/**"]` with the mapped folders under `except` and `may-import = "any"`, to start small.

## What it misses, by design

- **Java and C#.** An import there names a package or a namespace, not a file.
- **A file in no layer.** Nothing it imports is checked.
- **Rust paths it doesn't follow:** a path that starts with a name from an earlier `use`, another crate's name, a path inside a macro call, and a file outside `src/` or in `src/bin/`. When each layer is its own crate, the imports between the crates aren't followed.
- **TypeScript imports that aren't relative:** proctor follows the `paths` and `baseUrl` of the nearest `tsconfig.json` and of the files it extends. It doesn't follow an alias set only in a bundler's configuration, the `"imports"` map of a `package.json`, or a workspace package name.
- **Dependency injection, names in strings and re-exports.** proctor sees the import, not the value that arrives at run time.

## Bad

```rust
// src/domain/order.rs, in the layer `domain`, whose `may-import` list is ["shared"]
use crate::web::Session;
```

```typescript
// src/domain/order.ts, in the layer `domain`, whose `may-import` list is ["shared"]
import { Session } from "../web/session";
```

## Good

```rust
// src/domain/order.rs
use crate::shared::Money;
```

```typescript
// src/domain/order.ts
import { Money } from "../shared/money";
```

## The fix

Remove the dependency, or have the imported layer call this one. For a file in no layer: import from a layer that this layer may use, or put that file in a layer.
