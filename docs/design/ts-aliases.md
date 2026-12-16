# Design: L1 and L2 follow TypeScript path aliases

Status: **accepted** 2026-12-17, for #74. The maintainer took the recommended answer to each question (§ Questions for the maintainer). It adds no dependency. It builds on [layers](layers.md). A change to the design is a change to this document first.

Most TypeScript applications don't write `../../lib/money`. They write `@/lib/money`, and a `tsconfig.json` says where `@/` points. L1 and L2 can't follow that today, so proctor keeps such a codebase out of the layers. This design teaches the two rules to read the alias.

## The problem

[Layers](layers.md) put aliases out on purpose: "Both are set in a build file (`tsconfig.json`, `Cargo.toml`), and proctor doesn't read build files yet." The cost was named there: "A TypeScript codebase that uses aliases can't put those files in layers yet, and proctor stops and says so."

A trial measured that cost. On a 2,000-file Java and TypeScript monorepo, with proctor 0.4.0:

- `proctor layers draft` left out 915 TypeScript files, because three `tsconfig.json` files set `"paths"`. The draft that remained had three small layers.
- One `tsconfig.json` maps `@/*` to `./src/*`, and the code imports through `@/` 1,073 times.
- Another maps `@/*` across packages, to `../app/src/*`. Several entries map a package name into `node_modules`. One `extends` a file inside an npm package.

So the rules that matter most for a front end are blind exactly where it has the most imports.

## Before and after

**Before.** A `tsconfig*.json` with a `"paths"` key over a TypeScript file in a layer stops `proctor check`:

```
proctor: error: app/tsconfig.json: the file has a `"paths"` key, and it covers the TypeScript file app/src/ui/b.ts, which is in layer `ui`; …
```

**After.** proctor reads that `tsconfig.json`, resolves `@/lib/money` to `app/src/lib/money.ts`, and judges the import as it judges `../lib/money`:

```
app/src/domain/order.ts:3:24: required L1[no-undeclared-layer-import] layer `domain` imports layer `ui`, which isn't in its `may-import` list; …
```

## Which `tsconfig.json` governs a file

The nearest `tsconfig.json` in the file's folder or a folder above it, among the files git would commit. Its `extends` chain is read with it (below). Other names, such as `tsconfig.app.json`, are read only when a chain `extends` them.

TypeScript itself chooses by a project's `include`, `files` and `references`, and a solution-style `tsconfig.json` can hold only `references` while `tsconfig.app.json` holds `paths`. proctor doesn't read those. It doesn't guess either: when any `tsconfig*.json` in the file's folder or above has a `"paths"` key that the governing chain doesn't include, `proctor check` stops, as it stops today, and names both files (§ When proctor can't read it).

## Reading a `tsconfig.json`

Three keys, and nothing else: `compilerOptions.paths`, `compilerOptions.baseUrl`, and `extends`.

- **`extends`** is a string, or a list of strings (TypeScript 5.0). The base is read first, then the inheriting file overrides it, key by key. An inherited `paths` is replaced whole, never merged. A relative path in a key resolves against the file that wrote it. TypeScript's own words: "All relative paths found in the configuration file will be resolved relative to the configuration file they originated in."
- **A relative `extends`** (`./base.json`, `../tsconfig.base.json`) is followed when it names a committed file.
- **An `extends` into a package** (`astro/tsconfigs/strict`) names a file in `node_modules`, which git doesn't commit. proctor can't read it, so that base adds nothing. If the package's file sets `paths`, proctor misses it (§ What proctor still can't see).
- **`${configDir}`** (TypeScript 5.5) in a path is the folder of the governing `tsconfig.json`.

## Resolving an alias

For an import whose string isn't relative (it doesn't start with `./`, `../` or `/`), in TypeScript's order:

1. **`paths`.** A pattern has at most one `*`. When several match, "the pattern with the longest matching prefix before any `*` token is used"; a pattern with no `*` matches only itself. The `*` binds to the rest of the string and is put into each target.
2. **Each target in order.** A target resolves against `baseUrl` when it's set, else against the `tsconfig` that wrote `paths`. Then it resolves as a relative import does today ([layers](layers.md) § What "depends on" means: as written, then `.ts`, `.tsx`, …, `index`). The first target that names a committed file is the target. A target in `node_modules`, or one that names no committed file, is a library: no target.
3. **`baseUrl`.** When no `paths` entry gives a target and `baseUrl` is set, the string resolves against `baseUrl` as a relative import does.
4. **Otherwise** the import has no target: a library, as today.

The target is found by its path, as today, so `check.exclude` and the layer map work on it unchanged. L3 is unchanged: it reads the string as written.

## When proctor can't read it

The row "a `tsconfig*.json` with a `"paths"` key over a file in a layer" of [layers](layers.md) § A rule that would see nothing goes. These rows take its place, each when L1 or L2 runs, each exit code 2, each naming the file and what's wrong, none saying how to switch a rule off:

| What's wrong | Why it stops |
|---|---|
| A `tsconfig.json` in a chain isn't valid JSON | A guess at its aliases would make a clean result prove nothing |
| A relative `extends` names no committed file, or a chain goes round in a circle | The same |
| A `tsconfig*.json` over a file in a layer has a `"paths"` key that the governing chain doesn't include | The solution-style case above |

A rule on trial never stops the run (packs.md): L2 on trial meets these rows as it meets the others, and doesn't run.

## The draft

`proctor layers draft` stops leaving out TypeScript under a `tsconfig` with `"paths"`: those files are drafted, and an aliased import is an arrow like any other. The review line `# review: <path> sets "paths", so … aren't in this draft` goes. A file under a `tsconfig` that one of the rows above stops is still left out, with a new review line that names the file and the reason.

## What proctor still can't see

- **An alias set only in a bundler's configuration** (Vite's `resolve.alias`, webpack's `resolve.alias`) and not in `tsconfig.json`.
- **The `"imports"` map of a `package.json`** (`#internal/*`).
- **`paths` set in a base `tsconfig` inside a package** (`extends: "some-preset/tsconfig.json"`).
- **Project references** beyond the solution-style stop above: proctor follows the nearest `tsconfig.json`, not `include` and `references`.
- **A workspace package imported by its name** (`@acme/orders`), resolved through `node_modules` links. That's a build-file design of its own, with Rust's crate-per-layer case.

## Consumer impact

- **A repository that kept aliased TypeScript out of its layers:** nothing changes until it puts those files in.
- **A repository whose `tsconfig` sets only `baseUrl`** (no `paths`): a bare import that names a committed file under `baseUrl` now has a target. L1 and L2 can report it, at the rule's level, with no trial: [packs](packs.md) names this, "An existing rule can learn a new form … Its findings arrive at the rule's level." The changelog says so.
- **An older proctor** reads the same configuration as before: nothing here is a new key.

## Speed

Each governing chain is read once per run, cached by folder. The benchmark repository's TypeScript half gains a `tsconfig.json` with `"@/*"` and imports through it, and the ticket that wires the rules adds a row to [layers](layers.md) § Speed: a hook call within 50 ms, `check` within 2.0 times `core` only.

## How we'll know it works

Through the built binary, and unit tests of the two pure readers:

1. The `tsconfig` reader: `paths`, `baseUrl`, `${configDir}`; `extends` as a string and as a list, relative and into a package; inherited `paths` replaced whole; relative paths against the file that wrote them; a circle; a missing relative base.
2. The resolver: longest prefix wins; a pattern with no `*`; targets in order, the first committed one wins; a target in `node_modules` is a library; `baseUrl` after `paths`; a relative import is never touched.
3. L1 in the TypeScript example repository gains an aliased tree. Marked lines: an `@/` import of a layer not on the list; an alias across packages (`@/*` → `../app/src/*`). Near misses: an alias to `node_modules`; an alias that names no file; the alias string in a comment and in a string.
4. L2 finds a cycle closed only through an alias.
5. Each row of "When proctor can't read it" exits 2 and names the file.
6. The draft drafts aliased files, and its saved map passes [layers](layers.md) test 2.
7. A row in the § Speed table.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **The `tsconfig` reader**, a pure function with unit tests (test 1) | — |
| 2 | **The alias resolver**, a pure function with unit tests (test 2) | 1 |
| 3 | **L1 and L2 follow aliases**: the readers wired into the boundary pass, the rows of "When proctor can't read it" in place of the old row, the example repository, the benchmark's `tsconfig`, the speed row, the changelog (tests 3, 4, 5, 7) | 2 |
| 4 | **The draft drafts aliased files** (test 6) | 3 |

Each is sized for one Sonnet specialist.

The coordinator makes these edits when the design is accepted:

- **[Layers](layers.md).** § What's in, and what's out: TypeScript path aliases move to "In", pointing here. § A rule that would see nothing: the `tsconfig` row points here. § Bootstrapping a repository: the paragraph on TypeScript under a `tsconfig` with `"paths"` points here.

## Questions for the maintainer

**Ruled, 2026-12-17.** The maintainer took the recommended answer to each of the four. They stay below as the record of what was asked. Nothing in this design is open.

1. **JSON with comments.** TypeScript allows comments and trailing commas in `tsconfig.json`; `serde_json` doesn't. Vite's starter templates write comments into `tsconfig.app.json`. The monorepo's six `tsconfig` files have none. Either proctor reads strict JSON and stops on the rest with a clear error (no new dependency), or the design names a JSONC parser (`json5` 1.3, about 100 million downloads; or `jsonc-parser` 0.34, from dprint), pinned. Recommended: strict JSON now, because dependencies are permanent and no repository proctor checks needs more; a parser when a real repository is refused.
2. **Which `tsconfig.json` governs a file: the nearest one.** Reading `include` and `references` would follow TypeScript more closely, at the price of a larger design. Recommended: the nearest one, with the solution-style case stopping the run.
3. **New findings for `baseUrl`-only repositories, with no trial.** Recommended: accept, and say it in the changelog, as packs.md already allows for a new form.
4. **`${configDir}`.** Recommended: support it; it costs one substitution.
