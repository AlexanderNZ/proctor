# Design: L1 and L2 follow Java imports

Status: **accepted** 2026-12-21, for #75. The maintainer took the recommended answer to each question (§ Questions for the maintainer). It adds no dependency: the Java grammar is already in proctor. It builds on [layers](layers.md) and [packs](packs.md). A change to the design is a change to this document first.

A Java import names a type, not a file. [Layers](layers.md) put Java out for that reason: "Following one needs an index of every file's package or namespace, and brings its own false alarms." This design follows a Java import without the index. Java puts a package in a folder of the same name, so an import names a path after all, once proctor knows where the package folders start.

## The problem

[Layers](layers.md) § What's in, and what's out named the cost: "in a repository with only Java or C# in its layers, L1 and L2 can't run." A trial measured it. On a 2,000-file Java and TypeScript monorepo, with proctor 0.4.0, 919 Java files were out of reach of L1 and L2.

That's where the layers are, too. The repository cuts its packages by feature, then by layer inside each feature: `…/calendar/domain`, `…/gift/infrastructure`. It has 161 files in `domain` packages and 67 in `infrastructure` packages. The rule that keeps a domain clean of its infrastructure can't see either.

What the same repository's Java looks like, counted over the 932 Java files that git commits (537 under `src/main`, 395 under `src/test`):

| What | Count |
|---|---|
| Imports of the repository's own packages | 3,210 |
| … of them, that name a committed file | 3,210 (all) |
| … that name a top-level type (`import a.b.Order`) | 3,117 |
| … that name a nested type (`import a.b.Order.Line`) | 93 |
| … that are `import static` | 90 (89 in tests) |
| Wildcard imports (`import a.b.*`) of its own packages | 0. The 3 wildcard imports in the repository are `import static org.junit…*` |
| Files whose folder doesn't end in their package's path | 4 |
| Files that declare no package | 9 |
| Names of its own types written out in full in the code (`com.acme.x.Order` outside an import) | 27 |
| Files that use a type of their own package with no import | 409 (654 uses; 285 of the uses name a type in another folder, a test and the class it tests) |

So the imports are clean, and the gaps are where Java itself has no import line.

## Before and after

**Before.** A repository with Java in its layers gets a note, and nothing else:

```
proctor: 919 Java and C# files are in layers; L1 and L2 don't follow their imports yet
```

**After.** proctor follows `import com.acme.gift.infrastructure.GiftStore;` to `api/src/main/java/com/acme/gift/infrastructure/GiftStore.java`, and judges the import as it judges a Rust or TypeScript one:

```
api/src/main/java/com/acme/gift/domain/Gift.java:5:8: required L1[no-undeclared-layer-import] layer `domain` imports layer `infrastructure`, which isn't in its `may-import` list; fix: remove the dependency, or have `infrastructure` call `domain`
```

## Where a package's folders start

Java's rule is that a package `a.b` lives in a folder `a/b/` under a **source root**: `src/main/java/`, `src/test/java/`, or wherever the build says. proctor doesn't read the build. It reads the code it already parses:

- **A source root** is the folder of a checked Java file, less its package's path. `api/src/main/java/com/acme/gift/domain/Gift.java` with `package com.acme.gift.domain;` gives the root `api/src/main/java/`. proctor takes the roots from the checked Java files, once per run.
- **A file whose folder doesn't end in its package's path** gives no root. Its own imports are still followed.
- **A file with no package** gives no root, and nothing can import it: Java has no import of the unnamed package.

The roots come from the package lines that proctor already reads in the checked files. It opens no other file, so the rule in [layers](layers.md) § What "depends on" means still holds: "It never opens the file an import names; the path is enough."

A file that `check.exclude` skips can still be a **target**, as in Rust and TypeScript, when it sits under a root that a checked file gives. A folder of generated code that's excluded as a whole gives no root of its own, so an import into it is followed only when another root covers it.

## Resolving an import

For each `import` line of a checked Java file, in order:

1. **Split the name** at its dots: `import com.acme.gift.Gift.Line;` is `com`, `acme`, `gift`, `Gift`, `Line`. For `import static`, the last part is a member (or `*`), and it's read as part of the name, like a nested type.
2. **Try each root, longest name first.** Under each root, the target is the first committed file of these: `com/acme/gift/Gift/Line.java`, then `com/acme/gift/Gift.java`, and so on, down to a name of two parts. That's how a nested type or a static member leads to the file of its top-level type, as Rust's `crate::a::b::Item` leads to the file of its module.
3. **The root of the importing file first.** When several roots give a file, the one under the importing file's own root wins. When none of those is that root, the first by path, in byte order, wins (§ False alarms).
4. **A wildcard**, `import a.b.*;`, is tried as a type first: when `a/b.java` is a file under a root, that's the target (`import static a.b.Gift.*;` is the same). Otherwise it names the package: the target is every Java file directly in a folder `a/b/` under a root, and the import leads to each layer that holds one of them (and to "no layer" when one of them is in none).
5. **Otherwise** the import has no target: a library, as today.

The target is found by its path, so `check.exclude` and the layer map work on it unchanged. L3 is unchanged: it reads the name as written.

## Where a wildcard counts

A wildcard of a package can lead to the files of several layers (step 4 above). L1 gives one finding for each layer that the import is not allowed to reach, so one import line can give 2 or more findings. Two questions follow. The maintainer can change both answers at the review of the pull request. They were decided for #91.

- **The layer is part of the fingerprint** of a finding of an import that leads to several layers. "Several" counts "no layer" as one: a wildcard whose files are in the importing file's own layer and in no layer leads to two. The fingerprint of such a finding is made from the rule, the file, the function and the import's text as before, and then the name of the layer that this finding is about. For the files that are in no layer, that last part is empty. Two results that SARIF code scanning must keep apart then never share one `partialFingerprints` value. Any other finding keeps its fingerprint: an import that leads to one layer (or to none, or to no file), in any language, is made from the four parts only, so a repository that has a baseline keeps it, except for the wildcards of split packages.
  The layer is added where the import leads to several layers, also when only one of them gives a finding, and not only where the import gives more than one finding. The layers an import leads to come from the import and the layer paths. The number of findings also depends on each layer's `may-import`, so a fingerprint keyed on that number would change when a maintainer allows one more layer, and a baseline entry or a code-scanning alert of the other finding would move with it.
- **The count line counts import lines.** A wildcard of a package counts once, whatever the number of layers it leads to. It counts as "to another layer" when one of its layers is another layer than the layer of the file. Else it counts as "to no layer" when one of its files is in no layer. Else it counts as "inside one layer". The total of the line is then the number of import lines that proctor reads, and the four counts add up to it.

## Full names in the code

Java lets code name a type without an import: `com.acme.gift.infrastructure.GiftStore store = …`. That's the plainest door past L1: an agent told that `domain` mustn't import `infrastructure` writes the full name and drops the import.

proctor follows a dotted name in the code when its first part is the first part of a package that a checked Java file declares (`com` above), and it resolves as an import does (steps 2 and 3). A local variable named `com` would be read the same way; that's a false alarm named below. In the monorepo, 27 names are written in full.

## What proctor still can't see

- **A type of the file's own package, used with no import.** Java needs no import for it. In the monorepo that's 654 uses, in 409 files. Most stay inside one folder, and a folder is inside one layer, so they'd never be a finding. The 285 that cross folders are a test and the class it tests, under `src/test/java/` and `src/main/java/`. A layer glob like `**/gift/domain/**` holds both. Where tests sit in a layer of their own, those uses are missed.
- **Reflection, and frameworks that find classes by name.** `Class.forName("…")`, Spring's component scan, a JPA entity named in a string. [Layers](layers.md) names "names in strings" and dependency injection already.
- **A root that no checked file gives**: a source folder whose every file is excluded, or whose every file disagrees with its package.
- **Generated code that isn't committed**: an import of a class that an annotation processor writes has no target.
- **Kotlin, Groovy, and other JVM languages**: proctor doesn't read them.

## False alarms, named

- **An import used only in Javadoc** (`{@link GiftStore}`) is still an import. The answer is to write the full name in the link and drop the import: a Javadoc link isn't followed.
- **The same type under two roots** (`a.b.Gift` in `src/main/java/` and in a test fixture root). The rule in step 3 picks one, and it can be in the wrong layer. The answer is to rename one, or an `allow`. The monorepo has none.
- **A package split across layers, and a wildcard import of it.** The import leads to every layer that holds a file of the package, though the code may use only one. The answer is to import the types by name. Packages map to folders, so a split needs an `except` glob through the middle of a folder; the monorepo has no wildcard of its own packages.
- **A variable whose name is the first part of a package** (`com.size()`, with `com` a variable, and `com/size.java` a file under a root). Both have to hold. The answer is to rename the variable.
- **An unused import** is still an import, as in every language. The answer is to delete it.

## The trial

[Layers](layers.md) set the condition: "The design that brings L1 and L2 to Java and C# has to say how those findings get a trial, because a pack gives a trial to a new rule and not to an old rule's new language." [Packs](packs.md) cut a language trial, because "no rule designed so far learns a language after it ships". This one does, so the trial comes back, as small as it can be:

- **A language joins at an edition.** The registry holds, for each rule, the edition at which each of its languages joined. L1 and L2 have Rust and TypeScript at their own editions (1 and 2). Java joins both at **edition 4** of the `layers` pack. That's the whole change to the pack: a new edition with no new rule.
- **On trial, by language.** In a repository whose `layers` pack has `reviewed` below 4, and whose `[rules]` table doesn't name the rule, a finding at an import in a Java file is `report-only`. Rust and TypeScript findings keep the rule's level. Moving `reviewed` to 4 ends the trial, as it does for a rule.
- **L2 is judged twice.** A cycle can mix languages: a layer can hold Java and TypeScript. So while Java is on trial, L2 judges the arrows of the languages that aren't on trial at the rule's level, then judges all the arrows, and gives the findings that only the second pass finds at `report-only`. A Java import can never make a TypeScript finding fail a build.
- **A `[rules]` line beats the pack,** as it does for a rule on trial ([packs](packs.md)): a repository that names `no-undeclared-layer-import` there gets its Java findings at the named level. The changelog says so.
- **The note** names the language:

  ```
  proctor: layers is at edition 4 and you reviewed edition 3. On trial, running report-only: no-undeclared-layer-import for Java, no-layer-cycle for Java. See its findings with `proctor check --include-report-only`, then set packs.layers.reviewed = 4
  ```

  and `proctor packs` shows `; on trial: no-undeclared-layer-import (Java), no-layer-cycle (Java)`.

A trial never stops the run. The row of [layers](layers.md) § A rule that would see nothing that stops L1 and L2 when no import leads to a file counts Java imports from edition 4, on trial or not. So a Java-only repository that turned L1 and L2 `off` in `[rules]` keeps them off, and one that switches them on gets a trial, not an error.

## Consumer impact

- **A mixed repository with the `layers` pack on:** Java findings arrive at `report-only`, with the note, until `reviewed = 4`.
- **A repository that names L1 or L2 in `[rules]`:** Java findings arrive at the named level. The changelog says so.
- **A Java-only repository:** L1 and L2 can run. The error that stopped them goes, unless no import leads to a file.
- **The note** `N Java and C# files are in layers` becomes `N C# files are in layers; L1 and L2 don't follow their usings yet`, until C# has its design (#76).
- **The count line** counts Java imports.
- **An older proctor** reads `reviewed = 4` as packs.md says, and prints it as the file has it.

## Speed

The roots are worked out once per run, from package lines that the parse already gives. Each import costs a lookup in the file list for each root and each length of its name: a few lookups, as a TypeScript import costs a few endings. The benchmark repository's Java half already has packages and imports, under `java/src/main/java/bench/`, so its 500 Java files and their imports join the measure as they are. The ticket that wires L2 adds a row to [layers](layers.md) § Speed: a hook call within 50 ms, `check` within 2.0 times `core` only.

## How we'll know it works

Through the built binary, and unit tests of the two pure functions:

1. **The roots:** a file's folder less its package's path; no root from a file that disagrees with its package or has none; the roots in byte order, once.
2. **The resolver:** a top-level type; a nested type; `import static` of a member and of `*`; a wildcard of a type; a wildcard of a package, with its files in one layer and in two; the root of the importing file first, then byte order; a library name that ends like a committed file under no root isn't followed; no committed file is a library.
3. **L1 in a Java example repository.** Marked lines: an import of a layer not on the list; a nested type; a static import; a wildcard of a package in a forbidden layer; a full name in the code; an import of a file in no layer. Near misses: a library; the name in a comment, in a string and in Javadoc text; a type of the file's own package with no import; a variable named like a package's first part, where no file matches.
4. **L2** finds a cycle closed only through a Java import, and a cycle that needs both a Java and a TypeScript arrow.
5. **The trial**, through `proctor check` and `proctor packs`: at `reviewed = 3` the Java findings are `report-only` and the TypeScript ones aren't, the note names both rules for Java, and a cycle closed only by a Java arrow fails no build; at `reviewed = 4` they're `required`; a `[rules]` line gives its level.
6. **The count line** counts Java imports, and the note names only C#. A wildcard of a package that leads to several layers counts once, and each of its findings has its own fingerprint (§ Where a wildcard counts).
7. A row in the § Speed table.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **The Java resolver**: the roots and the import resolver, pure functions with unit tests (tests 1 and 2) | — |
| 2 | **A language on trial**: the registry holds each rule's language editions; the level of a finding, the note and the `here` line of `proctor packs` take the language. Proved one level down with a unit-test registry, as [packs](packs.md) ticket 1 proved the rule trial | — |
| 3 | **L1 follows Java imports**: the resolver wired into the boundary pass, edition 4 of `layers`, the Java example repository, the trial through the binary, the count line, the C# note, the changelog (tests 3, 5 for L1, 6) | 1, 2 |
| 4 | **L2 follows Java imports**: the two passes of L2 under a trial, the speed row (tests 4, 5 for L2, 7) | 3 |
| 5 | **Full names in the code** (§ Full names in the code; the marked line and near miss of test 3 that use one) | 3 |

Each is sized for one Sonnet specialist. Tickets 1 and 2 can run side by side.

`proctor layers draft` for Java is #77, a design of its own; this one doesn't change the draft.

The coordinator makes these edits when the design is accepted:

- **[Layers](layers.md).** § What's in, and what's out: Java moves to "In", pointing here. L1 and L2: "Languages: Rust and TypeScript" gains Java. § What "depends on" means: a Java row. § What proctor can't see: the Java bullet points here, and the note names C# only.
- **[Packs](packs.md).** "Putting a rule's new language … on trial" moves from "Out" to "In", pointing here. The sentence "The day a fifth language joins proctor, that design has to say how its findings get a trial" gains: "Java in the `layers` pack does it by a language edition ([Java imports](java-imports.md))."

## Questions for the maintainer

**Ruled, 2026-12-21.** The maintainer took the recommended answer to each of the five. They stay below as the record of what was asked. Nothing in this design is open.

1. **Roots from the code, or an index of every file.** This design reads the package lines of the checked files, which proctor already parses, and finds a target by its path. An index would read the package line of every committed Java file, excluded ones too, and would follow the 4 files whose folder disagrees with their package. Recommended: roots. It keeps "the path is enough", reads nothing new, and the cost is 4 files in 932.
2. **The trial by a language edition.** The other choice is the one [TypeScript path aliases](ts-aliases.md) took for `baseUrl`: findings arrive at the rule's level, and the changelog says so. That fit a handful of bare imports. Java is 919 files in one repository, and a mixed repository with L1 `required` would fail its build on the day it upgrades. Recommended: the language edition.
3. **A wildcard of a package leads to every layer that holds one of its files.** The other choice is not to follow it, which leaves `import com.acme.web.*;` as a door past L1. Recommended: follow it. The monorepo has no wildcard of its own packages, so the false alarm is rare, and it's named.
4. **Full names in the code are followed (ticket 5).** The other choice is a named miss. Recommended: follow them, because a full name is the plainest way around L1, and 27 in 932 files say it happens.
5. **The same type under two roots: the importing file's root, then byte order.** The other choice is no target, a miss. Recommended: pick one, because a miss there would hide a real import, and the monorepo has none.
