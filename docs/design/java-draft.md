# Design: `proctor layers draft` for Java

Status: **accepted** 2026-12-22, for #77. The maintainer took the recommended answer to each question (§ Questions for the maintainer). It adds no dependency. It builds on [layers](layers.md) § Bootstrapping a repository and [Java imports](java-imports.md). A change to the design is a change to this document first.

The draft leaves Java out today, and says why: "their folder that means something is several levels down a package path (`src/main/java/com/example/orders/domain`), and picking the level would be a guess." It doesn't have to be a guess. Every Java project has a level where its packages stop agreeing, and that level is a fact the code states.

## The problem

[Java imports](java-imports.md) taught L1 and L2 to follow Java. Nobody can use that without a map, and nobody should write the first one from memory ([layers](layers.md) § Bootstrapping a repository). So the draft has to learn Java too.

In the 2,000-file Java and TypeScript monorepo of the earlier trials, the Java is one project folder with two source roots: `src/main/java/` (524 files) and `src/test/java/` (395 files). Every package of that project starts with the same four parts, the application's **base package**. Directly under the base sit:

- `domain`, with `model`, `port`, `event` and `exception` inside it;
- `infrastructure`, with `persistence` and one package for each outside service;
- `shared` and `config`;
- 15 more packages, 11 of them features with a `dto` and a `web` package inside;
- 2 files directly in the base package.

That's a hexagonal application with its features beside the hexagon. The layers that matter, `domain` and `infrastructure`, are one level below the base, and so are the features. One level below the base is where the draft should cut.

## Where the draft cuts

**A Java project** is the folder that holds a Java source root's `src` folder (`api/` for `api/src/main/java/`), or the source root itself when it has no `src` folder above it. The source roots are the ones [Java imports](java-imports.md) § Where a package's folders start works out: the folder of a checked Java file less its package's path.

**The base package** of a project is the longest package that every Java file of its main roots is in or under: the longest common run of leading parts of their package names. In the monorepo, the four parts that every package shares. When the files share no first part, the base is the unnamed package, and the base folder is the root itself.

**A layer for each package directly under the base.** Each package one level under the base that holds a file of a main root, at any depth, is a layer, named after the package. Its `paths` is one glob for each main root of the project that holds the package: `<root><base path>/<package>/**`. The 2 files directly in the base package are one layer, `root`, with `paths = ["<root><base path>/*"]`, as the files directly in `src/` are for Rust and TypeScript.

**A test root is one layer.** A root whose path ends in `src/test/java/` (the layout that Maven and Gradle make by default) isn't cut. It's one layer, `test`, with `paths = ["<root>**"]`. A test imports whatever it tests, and fakes and fixtures from anywhere. Cut into packages, the test root would give each main layer a twin whose `may-import` list is mostly noise. Kept whole, the map says one true thing: tests import the application. A person who wants a test layer for each package writes it by hand.

**Every other rule of the draft applies unchanged**: names (a clash between layers of different projects, or with a Rust or TypeScript layer, takes the project folder's name in front: `api-domain`), hidden folders (a `.claude/` folder of Java examples is left out), one root inside another (a Java root under a drafted Rust or TypeScript folder goes under that layer's `except`), order and bytes, and the two marks. The naming mark is written for exactly this: `domain` importing `infrastructure` is marked.

The `may-import` lists hold the Java imports that [Java imports](java-imports.md) follows: imports, static imports, wildcards and full names in the code.

## Before and after

**Before**, on the monorepo:

```toml
# review: 919 Java and C# files aren't in this draft. Their layers are written by hand.
```

**After** (shortened, with example names):

```toml
# review: api/src/main/java/ holds the base package com.acme.app; each package directly under it is a layer.
# review: 2 files sit directly in api/src/main/java/com/acme/app/ and are one layer, root.

[layers.billing]
paths = ["api/src/main/java/com/acme/app/billing/**"]
may-import = [
  "domain",
  "shared",
]

[layers.domain]
paths = ["api/src/main/java/com/acme/app/domain/**"]
may-import = [
  "infrastructure",  # review: a layer named `domain` doesn't usually import one named `infrastructure`
]

[layers.test]
paths = ["api/src/test/java/**"]
may-import = [
  "billing",
  "domain",
  …
]
```

## The lines at the top

Two lines change, and two are new. Each is in the order of [layers](layers.md) § The lines at the top, after the `root` lines.

| Line | When |
|---|---|
| `# review: <root> holds the base package <base>; each package directly under it is a layer.` | Once for each Java project, in the byte order of its first main root. With several main roots: `<root> and <root> hold …`. For the unnamed package: `<root> holds no common package; each package at its top is a layer.` |
| `# review: N Java files aren't in this draft: their folder doesn't end in their package, or they have no package.` | Some checked Java files give no root. Singular: `1 Java file isn't …: its folder doesn't end in its package, or it has no package.` |
| `# review: N C# files aren't in this draft. Their layers are written by hand.` | Was `N Java and C# files`. C# keeps the old words for itself |
| `# review: no Rust, TypeScript or Java files, so there is nothing to draft.` | Was `no Rust or TypeScript files` |

The `root` line names the base folder: `2 files sit directly in api/src/main/java/com/acme/app/ and are one layer, root.`

`proctor packs` counts Java too: `found: 143 Rust, TypeScript and Java files; a draft has 5 layers; 2 arrows on a cycle today`, followed by the pointer to `proctor layers draft` as now.

On the monorepo, the Java half of the draft is 21 layers: 19 packages under the base, `root`, and `test`.

## The promise

[Layers](layers.md) § The promise, exactly, holds with Java in it: saved as the map, with the `layers` pack on, the draft gives no configuration error and no L1 finding, and its L2 findings are exactly the arrows it marked. That holds at `reviewed = 4`, when Java findings are `required`, and below it, when they're on trial and `report-only`.

The one limit grows by one case: a drafted file that imports a left-out Java file (one whose folder doesn't end in its package) has no target, so it isn't a finding at all. Such a file is in no layer, so nothing it imports is checked.

## What the draft still can't do

- **Layers by suffix.** A codebase cut by feature first, with the layers inside each feature (`orders/domain`, `billing/domain`), gets one layer for each feature. The cross-feature layer `**/domain/**` is a choice a person makes by hand, because two folders named `domain` in different features may not mean the same thing. The `may-import` lists still show every arrow between the features.
- **A base package that hides the structure.** When one main root holds two applications under one base (`com.acme.orders` and `com.acme.billing` in one source root), the layers are `orders` and `billing`, not their insides. A person splits them by hand.
- **Tests by package.** See above.

## How we'll know it works

1. The projects and their bases, as a pure function with unit tests: one root; main and test roots of one project (the base comes from the main roots only); two projects with different bases; files that share no first part; files directly in the base; a hidden folder left out.
2. The monorepo's shape in an example tree: one project with a main and a test root, `domain`, `infrastructure` and two features, files directly in the base. The draft matches its snapshot, with the base line and the `root` line.
3. Saved as the map, the draft passes [layers](layers.md) test 2, at `reviewed = 3` and at `reviewed = 4`.
4. The naming mark on `domain` → `infrastructure`; a cycle between two features is marked.
5. A Java project beside a TypeScript layer of the same name gets labelled names. A Java root under a drafted TypeScript folder is under its `except`.
6. Each new line of "The lines at the top" appears when its condition holds, with its exact words, and not otherwise. A Java file whose folder disagrees with its package is in no layer and is counted.
7. `proctor packs` counts Java files in its `found` line.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Projects and bases**: the pure function and its unit tests (test 1) | — |
| 2 | **The draft drafts Java**: package layers, the `root` layer, the test layer, the arrows from Java imports, the lines at the top, the interplay with Rust and TypeScript roots (tests 2 to 6) | 1 |
| 3 | **`proctor packs` counts Java** (test 7) | 2 |

Each is sized for one Sonnet specialist.

The coordinator makes this edit when the design is accepted:

- **[Layers](layers.md).** § Bootstrapping a repository: the paragraph "**Java and C#** aren't drafted because …" says Java is drafted, pointing here, and C# isn't. The table of "The lines at the top" gets the rows above.

## Questions for the maintainer

**Ruled, 2026-12-22.** The maintainer took the recommended answer to each of the three. They stay below as the record of what was asked. Nothing in this design is open.

1. **Cut one level under the base package.** The other choices are layers by suffix (`**/domain/**`, from a list of layer words) or asking the person on the command line. Recommended: one level under the base. It's a fact of the code, it describes the monorepo's hexagon as it is, and it keeps the draft free of word lists apart from the naming mark.
2. **A test root is one layer.** The other choices are a test layer for each package (`test-domain`, …), or the tests in the layers of the packages they test. Recommended: one layer. The twins would double the map with lists of noise, and tests in the main layers would put test-only imports (fakes, fixtures) on the main layers' lists, where they'd hide a real arrow.
3. **The base comes from the main roots only.** A test root's packages can go deeper or wider (fixtures, test-only packages: 5 of them in the monorepo). Recommended: main roots only, so a fixture package can't move the cut.
