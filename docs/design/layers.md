# Design: layers, and rules that know your architecture

Status: **accepted** 2026-12-12. It was first written as one document with [packs](packs.md), and split from it the same day on the maintainer's decision. The maintainer has ruled on every question in it (§ Questions for the maintainer). It adds no dependency. A change to the design is a change to this document first.

Some of the rules most worth having can't be checked from one file, because they're about where the code is. This design gives proctor a map of a repository's architecture, the **layer map**, and a new kind of rule that reads it, the **boundary rule**.

**It builds on [packs](packs.md).** Its three rules are the `layers` pack. What a pack is, how a repository switches one on, what a level and an edition are, and what happens to a rule that joins a pack late are all decided there, and this document doesn't repeat them.

## The problem

Some of the best rule candidates aren't about the shape of a line of code. They're about where the line is:

- "The domain layer doesn't import the web layer."
- "No layer depends on a layer that depends on it."
- "The business objects don't import the web framework."

`use crate::web::Session;` is a perfectly good line. It's wrong only in a file under `src/domain/`. A pattern rule looks at one file's syntax tree and can't know which code is which. `docs/foundations.md` already lists "layers" as something a repository configures (Scope rule 4). Nobody has designed them.

An agent takes the shortest path: a web controller that calls the database, or a business object that picks up a framework type because that made the test pass. The architecture document that says not to is prose. *Software Architecture: The Hard Parts* (Ford et al., "Using Fitness Functions") has the answer in one sentence:

> By codifying rules about code quality, structure, and other safeguards against decay into fitness functions that run continually, architects build a quality checklist that developers can't skip.

## Before and after

**Before.** The architecture is a document that a reviewer holds in their head.

**After.** The repository switches on the `layers` pack, and describes itself once:

```toml
[packs]
layers = { level = "required", reviewed = 3 }

[layers.web]
paths = ["src/web/**"]
may-import = ["application"]

[layers.application]
paths = ["src/application/**"]
may-import = ["domain", "storage"]

[layers.domain]
paths = ["src/domain/**"]
may-import = []
banned-packages = ["sqlx", "axum"]

[layers.storage]
paths = ["src/storage/**"]
may-import = ["domain"]
```

(This example repository keeps each Rust module's first file inside its folder, as `src/web/mod.rs`. § The layer map says what changes when it's `src/web.rs`.) Nobody writes that map from a blank page: `proctor layers draft` prints a first one from the code as it is (§ Bootstrapping a repository). And `proctor check` reports the code that's in the wrong place:

```
src/domain/order.rs:3:5: required L1[no-undeclared-layer-import] layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`
src/domain/order.rs:5:5: required L3[no-banned-package-import] layer `domain` imports `sqlx::FromRow`, and its `banned-packages` list names `sqlx`; fix: keep `sqlx` out of this layer, and use it from a layer that may
```

## The words this design uses

Words from [packs](packs.md) and the accepted designs, in one line each:

- **Rule, slug, code.** A rule is one check. Its **slug** is its permanent name (`no-swallowed-error`), and its **code** is a short nickname (`R1`).
- **Registry.** The one table inside proctor that lists every rule.
- **Level.** What a finding does. `required` fails the build. `flagged` is printed for a person to judge, and fails the build only when the command is run with `--strict`. `report-only` is written to a log, shown to no agent, and printed only when the command is run with `--include-report-only`. `off` means the rule doesn't run.
- **Recommended level.** The level a rule's design argues for. proctor holds it for each rule, and a pack uses it (packs.md).
- **Pack, edition, reviewed, on trial.** A pack is a named group of rules that a repository switches on with one line. A pack's **edition** counts how many times it has grown. A repository says which edition it has **reviewed**, and a rule that joined after that runs **on trial**, at `report-only`. All of it is in packs.md.
- **`allow`.** A comment in the code that names one rule and gives a reason, so that one finding is a visible, argued exception.
- **Fingerprint.** A finding's id, which stays the same when the code around it moves.
- **Hook and gate.** A hook is proctor run by a coding harness around each tool call. A gate is a hook's rule that refuses some tool calls until the agent has done something first.
- **SARIF.** The output format that GitHub code scanning reads.
- **R2.** "Use every result", the rule the limits design set aside: it has to read build files, which proctor can't do yet.

New words:

- **Layer.** A named set of a repository's files: `domain`, `web`, `storage`. The books use "layer" for a tier of an architecture. Here it's any part that the repository gives a name to.
- **Layer map.** The `[layers]` table: every layer, the files in it, the layers it may import, and the packages it bans.
- **Boundary rule.** A rule of the form "code in place A must not depend on thing B", where the repository's configuration says what A and B are.
- **Import.** The line where one file names other code: `use` in Rust, `import` in Java and TypeScript, `using` in C#.
- **Package.** What an import names when the code isn't the file's own: a Rust crate, an npm package, a Java package, a C# namespace.
- **Checked file.** A file that `proctor check` reads: one that git would commit, in a language proctor supports, that `check.exclude` doesn't skip.

## What's in, and what's out

| In | Why |
|---|---|
| The boundary rule kind and the layer map | They solve the problem |
| L1 `no-undeclared-layer-import` and L2 `no-layer-cycle`, **for Rust and TypeScript**, and for Java ([Java imports](java-imports.md), accepted 2026-12-21) | The smallest proof of "depends on": in Rust and TypeScript an import names a file, so proctor can follow it from the list of files alone |
| L3 `no-banned-package-import`, for all four languages | It only reads the name an import is written with, so it follows nothing, and it works the same in every language |
| `proctor layers draft` | Nobody should have to write the first map from memory, and nobody should have it guessed for them |

| Out | Why, and what it costs |
|---|---|
| **L1 and L2 for Java and C#** (Java now in: [Java imports](java-imports.md), accepted 2026-12-21; C# is #76) | A Java import names a package and a C# `using` names a namespace. Neither names a file. Following one needs an index of every file's package or namespace, and brings its own false alarms: code that's in scope with no import at all, a `using` that applies to a whole project, a namespace shared with a library. That's an argued design of its own. The cost: in a repository with only Java or C# in its layers, L1 and L2 can't run, and `proctor check` stops with an error that says so (§ When the map is wrong). Such a repository gets L3 by naming it in `[rules]`, or by switching the pack on and turning L1 and L2 `off` in `[rules]`. In a mixed repository, a note says how many files the layer rules skipped. This is a new exception to "a rule covers every supported language", and the maintainer ruled for it (question 1). The design that brings L1 and L2 to Java and C# has to say how those findings get a trial, because a pack gives a trial to a new rule and not to an old rule's new language (packs.md, "A rule that arrives later") |
| **TypeScript path aliases** (now in: [TypeScript path aliases](ts-aliases.md), accepted 2026-12-17), **and one Rust crate importing another by name** | Both are set in a build file (`tsconfig.json`, `Cargo.toml`), and proctor doesn't read build files yet. R2 is waiting for the same capability. An earlier draft had a table where a repository copied those names out by hand. It was cut: a hand-kept copy that proctor can't check is a new way to be wrong. Two costs. (A TypeScript codebase that uses aliases could not put those files in layers when this was written; [TypeScript path aliases](ts-aliases.md) closed that gap.) And in a Rust workspace with one crate per layer, which is the most common way to layer Rust, L1 and L2 check nothing *between* the crates: they pass, and a note says why (§ What proctor can't see). Cargo's manifests are what hold the line there until proctor reads them |
| A `ddd` pack, and `domain-layer-isolated` | A domain layer with `may-import = []` is L1 already. A second rule would be a second copy of it. (A `domain-model` pack, with M1, is now in: [a layer's role](layer-keyed-rules.md), accepted 2026-12-26.) |
| **An `event-sourcing` pack** | Deferred by the maintainer's decision. It needs a design of its own, and it would build on this layer map |
| The `services`, `messaging`, `observability`, `api` and `containers` packs | Each needs facts this design doesn't hold yet, or a different kind of check |

## The `layers` pack

| Pack | For | Needs from the repository | Rules |
|---|---|---|---|
| `layers` | a repository that names its layers | `[layers]` | L1 (edition 1), L2 (edition 2), L3 (edition 3); Java for L1 and L2 (edition 4, [Java imports](java-imports.md)) |

The editions are numbered within this pack, as packs.md says: the pack is created with L1, and each later ticket adds one rule and one edition. Edition 4 adds no rule: Java joins L1 and L2 ([Java imports](java-imports.md) § The trial). So a repository that switches the pack on when it holds only L1 writes `reviewed = 1`, and meets L2 and L3 on trial.

Two things this pack adds to commands that packs.md defines:

- **`proctor explain layers`** also prints the list of folder names behind the draft's naming mark (§ Bootstrapping a repository).
- **`proctor packs`** gets this pack's block, with its own `found` line: the number of files a draft covers, the draft's number of layers, and its number of arrows on a cycle. With nothing to draft, it says `nothing found`. The line counts checked files, so from the ticket that adds this block, a bad `check.exclude` stops `proctor packs` with exit code 2, as it stops the draft. The block itself comes earlier. `proctor packs` prints a block for every pack proctor holds, so the ticket that creates the pack (ticket 2) gives it one. Until ticket 6, that block's `found` line was the fixed `not counted yet`.

  ```
  layers (edition 4): a repository that names its layers
    needs: [layers]
    here: on, level required, reviewed 3; on trial: no-undeclared-layer-import (Java), no-layer-cycle (Java)
    found: 143 Rust, TypeScript and Java files; a draft has 5 layers; 2 arrows on a cycle today. See `proctor layers draft`
  ```

## The layer map

```toml
[layers.domain]
paths = ["src/domain/**"]
except = ["src/domain/generated/**"]   # optional
may-import = ["shared"]
```

- **`paths`** and **`except`** are globs, relative to the top of the repository, with the same rules as `check.exclude`: `*` matches within one folder name, `**` across folders. A file is in the layer when its path matches a `paths` glob and no `except` glob. That's true of any file git would commit, whether or not proctor reads it.
- **`may-import`** is the list of layers that this layer's files may import, or the word `"any"`, which means any layer. A layer may always import itself. Every layer must say one or the other: a missing `may-import` is an error, because "I forgot" and "anything goes" must not look the same.
- **A file is in one layer or in none.** Tests, scripts and the file that wires everything together often belong to no layer. A file in no layer isn't checked by L1, L2 or L3, and layer code may not import it (§ L1).
- **`banned-packages`** is optional: a list of packages that this layer's files may not import (§ L3). Each entry is text, and a value that isn't a list of text is an error. An empty list is no list: it counts for nothing in the rows of "A rule that would see nothing".
- **`role`** is optional: one word from a list that proctor holds, which says what kind of layer this is. The one word today is `domain`. A layer named `domain`, in any letter case, with no `role` key has that role too. A rule keyed on a role runs only on the files of the layers that have it ([a layer's role](layer-keyed-rules.md)).
- A layer's name is ASCII letters, digits, `-` and `_`. `any` is taken.

**A Rust module's first file.** In Rust, the folder `src/web/` often has its first file beside it, as `src/web.rs`, and that file is where the module's public names live. The glob `src/web/**` doesn't match it. So when a Rust file `x.rs` sits beside a folder `x/` that holds a file in a layer, and `x.rs` is in no layer, that's an error that names the file. The fix is one more glob: `paths = ["src/web.rs", "src/web/**"]`. proctor doesn't add the file to the layer by itself, because which layer it's in should be something you can read in the map.

### When the map is wrong

A wrong map is the dangerous failure, because a check that silently matches nothing looks exactly like a clean repository. The read-first gate design set the principle: a typo must never quietly switch a check off. So every one of these stops `proctor check` with exit code 2 and a message that names the file and the key. One of them, a file in two layers, counts every file git would commit, checked or not, so that the day proctor learns a new language can't turn a map that was always wrong into a surprise. A message says what's wrong and what's missing. It never says how to switch a rule off, because an agent that runs `proctor check` reads it too.

**The map itself.** Checked whenever `[layers]` exists, whether or not a rule uses it yet:

| What's wrong | Why it's an error, not a shrug |
|---|---|
| A glob that isn't valid, is absolute, holds `..`, or is empty; a layer with no `paths`; a layer named `any` | The same rule as a gate's paths |
| A `paths` glob that matches no source file | `src/damain/**` guards nothing. So does `src/web/**` a week after someone renames the folder to `src/http/`, and so does a layer of only Markdown. A **source file** here is a file git would commit in a language proctor supports, or in JavaScript, whether or not `check.exclude` skips it: every file that can be the source or the target of a finding. So a layer for `src/generated/**` is fine when that folder is excluded |
| An `except` glob that takes no file git would commit out of its layer | A typo there leaves files in a layer you meant to carve out |
| A file that falls in two layers | proctor would have to guess which rules apply. This one counts every file git would commit, checked or not. The message names the first such file and both layers. `except` is how you carve one layer out of another |
| A Rust module's first file in no layer, beside a folder that's in one | See above |
| A `may-import` entry that names no layer | A typo in a layer name |
| A missing `may-import` | See above |
| An unknown key in `[layers.<name>]` | As everywhere else in the file |
| A `role` that isn't one word proctor knows | `role = "domian"` would quietly leave the domain unchecked ([a layer's role](layer-keyed-rules.md)) |
| A `role` that isn't text | As for every other key of a layer |

**A rule that would see nothing.** Checked for each rule that runs because the repository asked for it. Not for a rule that `[rules]` turns `off`, and not for a rule on trial: packs.md says a rule on trial never stops the run. L3 on trial where no layer has a list doesn't run, and prints the "waiting" line of packs.md, which ends `it needs banned-packages in at least one layer`. The line comes after the trial note of the pack, and before the import count line. L3 on trial where an entry matches no import doesn't run and prints no line, as L2 does. L2 on trial where a row below would stop it (no usable map, or imports it can't follow) doesn't run and prints no line. Its need isn't one key to write, so a "waiting" line couldn't name it. And the silence ends where it matters. Each of those rows also names L1, so when L1 runs, the same row stops the run with its error. And once `reviewed` reaches 2, L2 runs, and the row stops it too. A `tsconfig*.json` that proctor can't read stops the run when a rule that the repository asked for runs (the three `tsconfig` rows). When only rules on trial run, L2 doesn't run and the run goes on.

| What's wrong | Why |
|---|---|
| L1 or L2 runs, and `[layers]` is missing or has fewer than two layers | Nothing to check |
| L3 runs, and no layer has a `banned-packages` list | Nothing to check |
| L3 runs, and a `banned-packages` entry matches no import in any checked file of the repository, in a layer or not | A ban on something nobody imports is a typo, or a ban with nothing to guard. Only checked files count, because a file that `check.exclude` skips isn't read. Three prices. You can't ban a package before the first file uses it. The commit that removes the last import of a package must remove its entry too. And a package that the code uses only in forms L3 can't read (a derive, a name written in full, an implicit using) stops the run on a ban that's correct; there the rule would pass for ever and prove nothing |
| L1 or L2 runs, and across all the layers together, not one import in a Rust or TypeScript file leads to a file | The rule is blind here. This is what a Java or C# repository gets, and a TypeScript codebase whose every import is a library, or an alias that proctor can't follow. It's one count for the whole map, not one for each layer, so a layer with only library imports is fine. Two layers that are meant never to import each other don't trip it either: an import *inside* a layer counts |
| L1 or L2 runs, and a `tsconfig.json` in the chain of a TypeScript file in a layer isn't valid JSON ([TypeScript path aliases](ts-aliases.md) § When proctor can't read it) | A guess at its aliases would make a clean result prove nothing. proctor reads strict JSON: a comment or a trailing comma is an error. The message names the file that isn't JSON, which can be a base that the nearest file extends. `check.exclude` doesn't apply: a `tsconfig` isn't a source file |
| L1 or L2 runs, and a relative `extends` in such a chain names no committed file, or the chain goes round in a circle | The same. The message names the file and the base, or the files of the circle |
| L1 or L2 runs, and a `tsconfig*.json` in the folder of a TypeScript file that's in a layer, or in a folder above it, has a `"paths"` key that the nearest `tsconfig.json` and the files it extends don't include | That file's imports may use aliases that proctor doesn't read, and a clean result would prove nothing. The message names both files. proctor looks for the key's name in a file that no chain reads, and reads nothing else from it |
| A rule keyed on a role runs, and no layer has that role: there's no `[layers]`, or no layer with the key and none named after the role ([a layer's role](layer-keyed-rules.md)) | Nothing to check. The message names the rule and the role, and says what meets the need |
| A rule keyed on a role runs, and `check.exclude` skips every file of the layers that have the role | The same: the role is there, and nothing in it is read. The message names the rule, the role and `check.exclude` |

**A wrong map never breaks a gate.** The hooks read the same file for their gates. They accept the new table and don't look inside it.

**An older proctor stops on the new table,** with "unknown top-level key". That's the existing rule doing its job. Upgrade proctor on every machine and in CI before you add `[layers]` to a repository, or the `banned-packages` or `role` key to a layer.

## What "depends on" means

A file **depends on** a layer when one of its imports names a file in that layer. proctor works this out **lexically**: from the text of the import and the paths of the files git would commit. It runs no compiler and reads no build file. It never opens the file an import names; the path is enough. That's what keeps it fast and the same on every machine. It's also where every miss below comes from.

Each import has at most one **target**: the file it names. An import with no target (a library, or something proctor can't follow) is never an L1 or L2 finding.

| Language | What proctor reads | How it finds the target |
|---|---|---|
| Rust | Every path that starts with `crate::`, `super::`, `self::`, or the name of a module that the same file declares with `mod name;`. In a `use` line or anywhere else in the code. A `use` group (`use crate::{a, b::c}`) is one import for each path in it. A path inside a visibility marker, `pub(in crate::a)`, isn't an import | `crate` is the nearest `src/` folder above the file. `super` and `self` are worked out from where the path is written: the file's own module, plus any `mod name { … }` blocks around the path. So `use super::*` inside `mod tests { … }` is the file itself. `crate::a::b::Item` is the file of the longest leading part that is a module: `src/a/b.rs` or `src/a/b/mod.rs`, else `src/a.rs` or `src/a/mod.rs`, else the crate's first file: `src/lib.rs`, or `src/main.rs` when there's no `lib.rs`. A Rust file with no `src/` folder above it has no targets |
| TypeScript | `import … from "x"`, `import "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` when `x` is written out as a string | Only a relative `x` (`./`, `../`), resolved against the importing file's folder. The target is the first of these that exists: `x` as written, when it ends as a TypeScript or JavaScript file does (`./order.ts`, and `./order.js` is `order.js` when that file exists, even beside an `order.ts`; the TypeScript compiler may choose the other one, which only matters if a map puts the two in different layers); then `x.ts`, `x.tsx`, `x.mts`, `x.cts`, `x.d.ts`, `x/index` with one of those endings (an ending of `.js`, `.jsx`, `.mjs` or `.cjs` on `x` is read as its TypeScript twin), and then `x` with `.js`, `.jsx`, `.mjs` or `.cjs` added. A file of any other kind (a stylesheet, a JSON file) is never a target |
| Java | Every `import` and `import static` line, wildcards too, and a type's full name written in the code ([Java imports](java-imports.md)) | Under a **source root**, the folder of a checked Java file less its package's path: the longest leading part of the name that is a committed `.java` file, the importing file's root first. A wildcard of a package leads to every layer that holds a file of its folder. The details are in [Java imports](java-imports.md) § Resolving an import |

**`check.exclude` and files proctor doesn't read.** A file that `check.exclude` skips is never the *source* of a finding, and L2 doesn't count its imports. It can still be a *target*, because a target is found by its path. The same goes for a JavaScript file. So an import of a file under `**/generated/**`, or of a `.js` file, leads to whichever layer that path is in, or to none.

### What proctor can't see

Named once here, because they apply to both rules that follow imports, L1 and L2.

**Missed, by design:**

- **C#, and Java without an import.** L1 and L2 follow Java imports ([Java imports](java-imports.md)), and what Java code can use with no import is in its § What proctor still can't see. They don't read C# usings at all (§ What's in, and what's out). When L1 or L2 runs and a C# file is in a layer, proctor says so on stderr (not with `--format agent`): `proctor: 212 C# files are in layers; L1 and L2 don't follow their usings yet`.
- **A file in no layer.** Nothing it imports is checked.
- **Dependency injection.** A web class that asks for an `OrderStore` interface from `domain` imports only `domain`. That the object it gets at run time comes from `storage` is the point of the technique, and it isn't a finding. The file that wires the two together imports both: put it in a layer that may, or in no layer.
- **Names in strings:** a framework that finds its parts by name, or a module path built at run time.
- **Re-exports.** If `shared` re-exports something from `web`, a file that imports it from `shared` depends on `shared` as far as proctor can tell. The re-export line itself is an import, and it's checked when it's in a form the table above reads.
- **Rust paths proctor doesn't follow:** a path that starts with anything the table doesn't list, such as a name brought in by an earlier `use`; another crate's name, as `main.rs` or another crate of a workspace writes it; and a file outside `src/` (`tests/`, `examples/`, `benches/`) or in `src/bin/`, which is its own crate.
- **Rust crates as layers.** This is the big one for Rust. When each layer is its own crate, every import between layers is by a crate's name, and none is followed. L1 and L2 still check the imports inside each crate, so the run isn't blind and doesn't stop, but a `may-import` list that the code contradicts will pass. Cargo's manifests say which crate may use which, and proctor doesn't read them yet. When L1 or L2 runs and the Rust files in layers sit under more than one `src/` folder, proctor says so on stderr (not with `--format agent`): `proctor: the Rust files in layers sit under 4 src/ folders; an import from one crate to another isn't followed yet`. The note counts `src/` folders, because that's what proctor can see. A file in `src/bin/` is its own crate under the same `src/` folder, so it isn't counted, and its imports aren't followed either. L3 gives a partial answer by hand: a layer can ban a sibling crate by its name (`banned-packages = ["example_storage"]`), and the same goes for a TypeScript workspace package.
- **Rust macros.** A path inside a macro call isn't read. The limits design explains why: a macro's content reaches the syntax tree as loose tokens. A path is several tokens (`crate`, `::`, `web`), and nothing joins them.
- **TypeScript imports that aren't relative.** proctor follows `paths` and `baseUrl` of the nearest `tsconfig.json` and the files it extends ([TypeScript path aliases](ts-aliases.md)), so a library name has no target, and an alias has one. These slip past: a workspace package name; the `"imports"` map of a `package.json`; an alias set only in a bundler's configuration; `paths` set in a base inside a package (`extends: "some-preset/tsconfig.json"`); and project references beyond the nearest `tsconfig.json`.
- **Generated code that isn't committed.** An import of a file that a build step writes has no target.

**False alarms, named:**

- **An unused import** is still an import. The answer is to delete it.
- **A Rust module with no file of its own.** A module written inline in its parent (`mod a { … }`), moved with `#[path]`, or pulled in with `include!`, is read as its parent's file, down to the crate's first file. If the parent is in another layer, or in none, that's a finding the code doesn't deserve. The answer is an `allow`.

**The count.** When L1 or L2 runs, `proctor check` prints one line on stderr (not with `--format agent`):

```
proctor: 412 imports: 96 to another layer, 181 inside one layer, 4 to no layer, 131 not followed
```

The line counts import lines: a Java wildcard of a package that leads to several layers is one import, counted as the furthest place it leads to ([Java imports](java-imports.md) § Where a wildcard counts). "Not followed" is libraries plus everything in the list above, and proctor can't tell the two apart. The line isn't the guard; the errors in "A rule that would see nothing" are. It's there for the week you spend reading a new pack's findings: if "not followed" is most of the total and you don't use many libraries, something in the list above is hiding your imports.

## L1 `no-undeclared-layer-import`

**The rule in one line:** a layer imports only the layers its `may-import` list names. Recommended level: `required`. Languages: Rust, TypeScript and Java ([Java imports](java-imports.md); Java is on trial until the pack's `reviewed` is 4).

**Flagged,** for an import in a checked file of layer A:

- a target in layer B, when B isn't A and isn't in A's `may-import` (never, when the list is `"any"`);
- a target in no layer, whatever the list says. `"any"` means any layer.

The finding starts at the path or the string of the import, so in a multi-line `use` group it's on the line of the offending path. For a target in no layer it reads:

```
src/domain/order.rs:4:5: required L1[no-undeclared-layer-import] layer `domain` imports `src/bridge/session.rs`, which is in no layer; fix: import from a layer that `domain` may use, or put that file in a layer
```

**Why a target in no layer is a finding.** Without it, the rule has an easy door. An agent that gets an L1 finding in `domain` could make `src/bridge/session.rs`, in no layer, re-export `web::Session` there, and import the bridge. With it, a file that layer code imports has to be on the map, and a new folder is a choice someone makes in the configuration. That holds for a bridge under a `check.exclude` glob and for a `.js` bridge too, because a target is found by its path.

It doesn't shut every door. What's left is the "Missed" list above: a path proctor doesn't follow is a path it can't stop. The plainest one is a Rust name re-exported somewhere and then brought in by a path with no `crate::` in front.

**The cost, named.** Two things follow from this choice:

- **You can't map two folders and leave the rest.** A catch-all layer (`paths = ["src/**"]`, with the mapped folders under `except`, and `may-import = "any"`) is the way to start small.
- **In Rust, the crate's first file has to be on the map** if layer code uses anything from it. `crate::Error`, `crate::Result` and a macro exported at the top all lead to `src/lib.rs`. Put that file in a layer that the others list. Better, move what's shared into a module of its own: a `lib.rs` that both re-exports from `domain` and is imported by `domain` is a real circle, and L2 will say so.

**Where the books stand.** They agree that layers should limit who calls whom, and they disagree on how strictly. *Fundamentals of Software Architecture* (Richards and Ford, "Layers of Isolation") gives the case for strict:

> If the presentation layer can directly access the persistence layer, then changes made to the persistence layer would impact both the business layer and the presentation layer, producing a very tightly coupled application with layer interdependencies between components.

*Software Architect's Handbook* (Ingeno, "Open versus closed layers") leaves it to the architect:

> It is not necessary to make all of the layers open or closed. You may selectively choose which layers, if any, are open.

And Fowler, in *Patterns of Enterprise Application Architecture*, accepts the shortcut the first quote warns about:

> More often, however, the presentation accesses the data store directly. While this is less pure, it tends to work better in practice.

On *which way* the arrows point, Martin's *Clean Architecture* leaves no room. (It joined the research after the first review of twelve books.) From "The Dependency Rule":

> Source code dependencies must point only inward, toward higher-level policies.

And, from the same book, on which way a dependency has to point when one part must be shielded from another:

> Let me say that again: If component A should be protected from changes in component B, then component B should depend on component A.

So the books agree that the direction must hold, and disagree on how many layers an import may skip. L1 doesn't pick a side on that. **It enforces the repository's own list, whatever that list says.** If `web` lists `storage`, a controller may read the database. There's no "open" or "closed" switch, because the lists already say it.

The same goes for the domain layer. Evans writes, in *Domain-Driven Design*:

> Isolating the domain implementation is a prerequisite for domain-driven design.

That's `may-import = []` on the domain layer, or `["shared"]`. Whether your domain may import your storage layer is where the books part. Martin says no (the line on entities is under L3), and Fowler's own layering puts the data source below the domain. It's your list's call.

**Two things the list already does,** with no rule of their own.

*Database rows stay behind the boundary.* Martin, in "Relational Databases":

> Many data access frameworks allow database rows and tables to be passed around the system as objects. Allowing this is an architectural error.

That's a line in the map. If `web` may not import `storage`, a controller can't name a row type. (A row handed up through `application` as some other type still arrives. L1 stops the import, not the value.)

```toml
[layers.web]
paths = ["src/web/**"]
may-import = ["application"]   # not "storage"
```

*The file that wires everything together is the layer whose list is `"any"`.* Something has to know every concrete part. Martin, in "Concrete Components":

> DIP violations cannot be entirely removed, but they can be gathered into a small number of concrete components and kept separate from the rest of the system.

(DIP is the dependency inversion principle: depend on an interface, not on the concrete thing behind it.)

```toml
[layers.main]
paths = ["src/main.rs", "src/wiring/**"]
may-import = "any"
```

Keep that layer small, and let no other layer list it.

**False alarms and misses:** those of "What proctor can't see", above. One more false alarm: a shared helper folder that every layer uses. The answer is a layer for it, named in each list that needs it.

**Agent words.** For a target in another layer. Message: "this file is in layer `domain`, which must not depend on layer `web`". Fix: "remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report". For a target in no layer. Message: "this file is in layer `domain`, and it imports `src/bridge/session.rs`, which belongs to no layer". Fix: "depend on code in a layer that `domain` may use; if the code needs a new place, say so in your report".

## L2 `no-layer-cycle`

**The rule in one line:** layers don't import each other in a circle. Recommended level: `required`. Languages: Rust, TypeScript and Java ([Java imports](java-imports.md); Java is on trial until the pack's `reviewed` is 4).

Martin states the rule flat, in *Clean Architecture* ("Eliminating Dependency Cycles"):

> There can be no cycles. If there are cycles in the dependency structure, then the “morning after syndrome” cannot be avoided.

It's also the rule for a repository that isn't ready to write its lists. Name your folders as layers, give each `may-import = "any"`, and L2 still finds the circles. *Fundamentals of Software Architecture* ("Fitness Functions: Cyclic dependencies") on why it can't wait for review:

> If an architect allows a development team to rampantly import across the code base for a week until the code review, serious damage has already occurred in the code base.

**How it works.** proctor draws an arrow from layer A to layer B when an import in a checked file of A has its target in B. An arrow is **on a cycle** when you can follow arrows from B back to A.

**Flagged:** each arrow on a cycle, once, at the first import that makes it (first by file path, then by line, then by column; of two imports at one place, the one read first). The message spells out the shortest way back, and where two are equally short, the first by layer name:

```
src/storage/orders.rs:2:5: required L2[no-layer-cycle] layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways
```

- **A cycle between two layers gives two findings,** one for each direction. proctor can't know which direction is the mistake, so it shows you both ends. Fix the wrong one and both go.
- **L2 doesn't read the `may-import` lists.** A circle is a circle whether or not someone listed its arrows. So an import that isn't on a list and closes a circle can carry two findings, one from L1 and one from L2. They say two true things, and each needs its own `allow` (§ `allow`).

**TypeScript `import type`.** L1 counts it: a type is a dependency. L2 doesn't: an `import type …` or `export type … from` line makes no arrow, because a circle of types alone doesn't break anything at run time, and the research names type-only imports as the cycle rule's false alarm in TypeScript. A line that mixes the two (`import { type A, b }`) makes an arrow.

**It can always be fixed.** Martin again ("Breaking the Cycle"):

> It is always possible to break a cycle of components and reinstate the dependency graph as a DAG.

(A DAG is a graph with direction and no circles.)

**It needs the whole repository.** Every other rule here can judge one file at a time. L2 can't: whether an import closes a circle depends on every other file. § Speed says what follows from that.

**False alarm, named:** two layers that really are one. If `orders` and `pricing` can't be pulled apart, they aren't two layers. The answer is one layer with both folders in its `paths`.

**Missed, by design:** a cycle between folders inside one layer; a cycle that passes through a file in no layer (L1 flags the import of that file); and everything in "What proctor can't see".

**Agent words.** Message: "this import completes a cycle between layers: storage → domain → storage". Fix: "make one of these layers depend on the other, never both ways; if you can't, say so in your report".

## L3 `no-banned-package-import`

**The rule in one line:** a layer doesn't import a package that its `banned-packages` list names. Recommended level: `required`. Languages: all four.

This is the rule that keeps the web framework and the database library out of the domain. Java and C# are where it bites hardest: a Spring annotation here, a JPA or Entity Framework attribute there, and the business objects can't be built or tested without the framework. Martin, in *Clean Architecture* ("Testable Architectures"):

> Your Entity objects should be plain old objects that have no dependencies on frameworks or databases or other complications. Your use case objects should coordinate your Entity objects.

And on how it happens ("The Risks"; the slip in the wording is the book's):

> Frameworks tend to violate he Dependency Rule. They ask you to inherit their code into your business objects—your Entities!

```toml
[layers.domain]
paths = ["src/main/java/com/example/orders/domain/**"]
may-import = []
banned-packages = ["org.springframework", "jakarta.persistence"]
```

**An entry is a name, written the way the language writes it.** It bans that name and everything under it. There are no wildcards.

| Language | What proctor reads | `"x"` bans |
|---|---|---|
| Java | the name in `import` and `import static`, with or without `.*` | `x`, and any name that starts with `x.` |
| C# | the name in `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each with `global` | `x`, and any name that starts with `x.` |
| TypeScript | the string of every import form L1 reads, when it isn't relative. `import type` counts | `x`, and any string that starts with `x/` |
| Rust | every path in a `use` line; in the rest of the code, every path of two or more parts (`sqlx::query(..)`), which includes the path of an attribute (`#[tokio::main]`); and the name in `extern crate x;`. A leading `::` is dropped. A path that starts with `crate`, `super` or `self`, or with a module the same file declares (`mod name;` or `mod name { … }`), isn't read. A crate is written as code writes it: `tokio_util`, not `tokio-util` | `x`, and any path that starts with `x::` |

One list serves every language in the layer. `"react"` can only ever match TypeScript, and that's fine. When two entries ban one import (`org` and `org.springframework`), the message names the longer.

**Flagged:** an import in a checked file of the layer whose name an entry bans. The finding starts at the name. It needs nothing but the file and the map, so it's the same check in all four languages, and it's untouched by aliases, crate names and build files, which are what stop L1 and L2.

**Why a rule of its own, and not part of L1.** L1 asks which *file* an import leads to, and it can only answer in Rust and TypeScript. L3 asks what the import *says*, and never follows it. They read different things, cover different languages, and a repository should be able to `allow` one, or run one, without the other.

**A typo can't hide.** Two rows in "A rule that would see nothing" cover it: L3 running with no list anywhere, and an entry that matches no import in the whole repository.

**Missed, by design:**

- **A name written in full with no import:** `@jakarta.persistence.Entity` on a class, `Microsoft.EntityFrameworkCore.DbContext` in a C# base list.
- **C# usings that apply to a whole project:** a `global using` is checked in the file that holds it, and its effect on every other file isn't seen. Nor is a `<Using Include="…">` or implicit usings in a `.csproj`.
- **A wrapper or a re-export.** If `shared` re-exports a framework type, or wraps it in a type of its own, the domain imports `shared`, and the framework's name never appears.
- **A framework base class reached through another layer.** A domain class that extends `application.BaseEntity`, which extends a framework class, imports only `application`. In Rust and TypeScript, L1 decides whether that import is allowed. In Java and C#, nothing does yet.
- **Rust attribute arguments and macro bodies.** What's inside the brackets of `#[derive(sqlx::FromRow)]`, and anything inside a macro call, reach the syntax tree as loose tokens, so the path isn't read. (The attribute's own path, as in `#[tokio::main]`, is read. So is a macro's own path, as in `sqlx::query!(..)`.) For crates that work mostly through derives, that's most of their use.
- **Rust crates under another name:** a crate renamed in `Cargo.toml`, and `extern crate sqlx as db;`, where the `extern crate` line is flagged and the later `db::` paths aren't.
- **A bare name in Rust code.** Outside a `use` line, one word alone (`let redis = …`, a parameter named `sqlx`) is never read as a package.
- **An entry narrower than the import.** The entry `jakarta.persistence.Entity` doesn't match `import jakarta.persistence.*;`, and a C# entry that names a type never matches `using N;`. Ban the package, not the type. There's also no way to ban a package and let one name under it through, short of an `allow`.
- **TypeScript with no import to read:** JSX in a `.tsx` file that uses React through the automatic runtime; `import(x)` with a computed `x`; a `/// <reference types="…" />` line; and types that are simply in scope.
- **A name spelt another way.** `node:fs` isn't under the entry `fs`. Write the entry as the code writes the import.
- **Java code in the framework's own package,** which needs no import. Rare, and it would be deliberate.

**False alarms, named:**

- **A Rust module of your own with a banned crate's name, brought in from another file.** A module the file declares itself (`mod http;`) is skipped. But `use crate::http;` followed by `http::get(..)` matches the entry `http`, because nothing on that line says the name is yours. The answer is to write `crate::http::get(..)`, or an `allow`.
- **Test code inside the layer** that uses the framework's test helpers. The answer is an `except` glob for the tests, or an `allow`.

**Agent words.** Message: "this file is in layer `domain`, which must not use `jakarta.persistence`". Fix: "take the framework out of this file: keep plain types here, and put the code that needs the framework in a layer that may use it; if the task can't be done without it, say so in your report".

## How a boundary finding reads

A boundary finding is a finding like any other: one rule, one place, a level, a message and a fix. The one new thing is that its words name the layers, the file or the package. So a rule's words keep their one home in its `rule.rs`, with named gaps that each finding fills.

| Format | What a reader gets |
|---|---|
| `concise` | The usual line, as in the examples above |
| `full` | The import underlined in its file, the message, a `help:` line with the fix, and `see: proctor explain <slug>` |
| `agent` | The usual block, with the rule's agent words. It never names `allow`, and it never names `.proctor/config.toml` |
| `jsonl` | The usual line with the usual fields. The layer names are in `message`. No new field |
| `sarif` | The usual result. The rule's help is its explanation |

The `agent` block for the L1 finding in "Before and after":

```
L1 no-undeclared-layer-import (required) at src/domain/order.rs:3:5
fact: this file is in layer `domain`, which must not depend on layer `web`
code: use crate::web::Session;
fix: remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report
```

**The fingerprint** is made as the check engine design says: the rule, the file, the enclosing function (often none, for an import) and the offending code, which is the import's path or string. L2 is the exception. Its finding sits on "the first import", which changes file and line when someone adds an earlier one. So its fingerprint is made from the rule and the two layer names of the arrow, and nothing else: no file, no function, no code. A second exception: a Java wildcard of a package that leads to several layers gives one L1 finding for each layer, and the name of the layer is added to the fingerprint of each, so that no two findings share one ([Java imports](java-imports.md) § Where a wildcard counts).

### `allow`

It works as it does for a pattern rule, with nothing new to learn:

```rust
// proctor: allow no-undeclared-layer-import: the health check reads the pool size, and moves in the next ticket
use crate::storage::pool::size;
```

The comment covers a finding of the named rule that starts on its line, the reason is required, a stale one is a finding, and the summary counts it. In a multi-line `use` group, the comment goes on the line before the path where the finding starts.

One limit, which is the existing rule and not a new one. A comment alone on its line covers only the next line, so two findings of two rules on one line (L1 and L2 on one import) take one comment on the line before and one at the end of the line. A line that ends inside a multi-line string can't take the second: `crate::storage::run("` with the string running on, or `sqlx::query("`. There, only one of the two findings can be allowed, and the other has to be fixed.

Two things to know:

- **An `allow` on an L2 finding can go stale** when someone adds an earlier import across the same two layers: the finding moves up to the new import, and the old comment is reported as covering nothing. That's noisy, and it's honest. The better answer to a cycle you mean to keep is one layer, not an `allow`.
- **The other way out is the configuration.** An agent that can't fix an L1 finding could add a layer to a `may-import` list, or a folder to a layer. The agent words never suggest it, and the error messages never say how to switch a rule off, but nothing in this design stops the edit. What catches it is review: the map is one small file, and a change to it is a change to the architecture, in plain sight in the diff. proctor has no gate today that refuses an edit outright. The read-first gate only makes an agent read before it edits. A gate that keeps agents out of `.proctor/` is a design of its own.

## Speed

Two budgets. Each ticket that adds a boundary rule measures both and adds a row to the table below.

**A hook call stays inside 50 milliseconds.** No hook runs a rule today, and this design doesn't change that. The hooks parse the file as they do now and never look inside the new table. It's measured as the pattern rules design measures it. Passing: 50 ms. Failing: 51 ms.

**`proctor check` at most doubles.** proctor's own repository is too small to measure this on: three runs of its 32 files took between 0.16 and 0.36 seconds, so the noise is bigger than any limit. Ticket 2a adds a script that writes a **benchmark repository**: 2,000 source files, 500 in each language, in eight layers, each file with ten imports. The measure is two runs of `hyperfine` (the command-line timing tool the pattern rules design uses), with `-N --warmup 3 --runs 20`, mean against mean. Both runs have the same files and the same `[layers]` table. One has `core` and `layers` on. The other has only `core` on. Passing: 2.0 times. Failing: 2.1 times.

**How to run the measure.** `scripts/benchmark_layers.py` writes the benchmark repository. It needs Python 3 and git, and nothing else: no network and no package. It writes the same bytes each time. It writes 2,000 source files (500 in each language, in eight layers, three imports of the file's own layer, four of lower layers and three of libraries in each file), runs `git init` in the folder, and writes `.proctor/config.toml` with the `core` pack and the `[layers]` table. The `domain` layer has a `banned-packages` list of five names, so that L3 has something to run on: no file of `domain` imports a banned package, and the files of the other layers do, so each entry matches an import. The tree has no import that its map forbids and no cycle, so `proctor check` prints no finding on it. Run the script twice: the second run adds `--layers-pack`, which switches the `layers` pack on and changes nothing else. A ticket that measures a boundary rule runs these commands, with `proctor` as the built binary of the change:

```
scripts/benchmark_layers.py /tmp/bench-core
scripts/benchmark_layers.py /tmp/bench-layers --layers-pack
cd /tmp/bench-core && hyperfine -N --warmup 3 --runs 20 'proctor check'
cd /tmp/bench-layers && hyperfine -N --warmup 3 --runs 20 'proctor check'
```

The first `hyperfine` run is the `core` only column of the table, and the second is the `core` and `layers` column. The ratio is the second mean over the first. The `layers` pack exists only from ticket 2, so before it the second run stops with exit code 2 and the measure has one column.

| Ticket | Hook call | `check`, `core` only | `check`, `core` and `layers` | Ratio |
|---|---|---|---|---|
| #54 L1 `no-undeclared-layer-import` | 41.5 ms ± 33.9 ms (median 26.3 ms) | 1.384 s ± 0.208 s | 1.439 s ± 0.144 s | 1.04 |
| #56 L2 `no-layer-cycle` | 23.0 ms ± 6.9 ms | 3.100 s ± 0.335 s | 3.369 s ± 0.313 s | 1.09 |
| #57 L3 `no-banned-package-import` | 23.1 ms ± 13.6 ms | 3.449 s ± 0.322 s | 4.304 s ± 0.300 s | 1.25 |
| #81 TypeScript path aliases (L1 and L2) | 23.1 ms ± 7.0 ms | 3.020 s ± 0.418 s | 3.715 s ± 0.381 s | 1.23 |
| #88 L2 follows Java imports | 22.8 ms ± 9.7 ms | 2.611 s ± 0.083 s | 3.681 s ± 0.418 s | 1.41 |
| #91 Java full names, wildcard fingerprints and the count line (with #89 in) | 20.2 ms ± 7.0 ms | 3.019 s ± 0.128 s | 4.145 s ± 0.211 s | 1.37 |

How the #54 row was measured: `cargo build --release` on an Apple M2 Pro laptop (10 cores, 32 GiB, macOS), then the four commands above, with `hyperfine` 2.0.0 (`-N --warmup 3 --runs 20`, mean ± standard deviation of the wall-clock time). The hook call is `proctor hook pre-tool` with a code-search call on stdin, in a copy of the `core` and `layers` benchmark repository whose configuration also holds one gate that denies the call (`hyperfine -N --warmup 10 --runs 200`). Other work ran on the machine (a load average of 11 to 20), so the wall-clock deviations are large. The CPU time of `check` is steadier: 0.784 s ± 0.041 s for `core` only and 0.845 s ± 0.026 s with `layers`, a ratio of 1.08, and the hook call takes 4.7 ms of CPU time. Both budgets pass.

How the #56 row was measured: as the #54 row, on the same kind of laptop, with the `layers` pack at `reviewed = 3` in the benchmark repository, so L1 and L2 both run at `required` and the run holds no finding. The count line says 8,500 imports, 3,504 of them to another layer. Other work ran on the machine (a load average of 7 to 18), so the `core only` column is slower than in the #54 row, and only the ratio of the two columns is comparable. L2 adds one pass over the notes that L1 already made: the arrows of the layers, then a search for a way back for each arrow. Both budgets pass.

How the #57 row was measured: as the #56 row, with the `layers` pack at `reviewed = 3`, so L1, L2 and L3 all run at `required` and the run holds no finding. The benchmark repository changed for this row: its `domain` layer now bans packages (the paragraph above), and the files of `domain` import other libraries than before, so the `core only` column is not the one of the #56 row, and only the ratio of the two columns is comparable. L3 reads the names of the imports of every checked file in a second pass over the syntax tree, because it needs the files in no layer too (the row of an entry that matches no import). Other work ran on the machine (a load average of 6 to 12), and five pairs of runs gave ratios between 1.06 and 1.48 of the wall-clock time; the table holds the pair of the median ratio. The CPU time, in two runs of five, was 2.27 s to 2.37 s for `core` only and 3.05 s to 3.07 s with `layers`, a ratio of 1.30 to 1.34. Both budgets pass.

How the #81 row was measured: as the #57 row, with the `layers` pack at `reviewed = 3`, on an Apple M2 Pro laptop (10 cores, macOS) with `hyperfine` 2.0.0, on a release build. The benchmark repository changed for this row: `scripts/benchmark_layers.py` now writes `ts/tsconfig.json` with `"@/*": ["./src/*"]`, and each TypeScript file imports its four files of lower layers through `@/` (its three files of its own layer stay relative). The count line says 8,500 imports, 3,504 of them to another layer, as in the #56 row, so every aliased import is followed and the run holds no finding. The hook call is the one of the #54 row, `hyperfine -N --warmup 10 --runs 200` with the denying gate. Other work ran on the machine (a load average of 6 to 15), and three pairs of runs of `check` gave ratios of 1.02, 1.23 and 1.58 of the wall-clock time (the last one has a run of 10.6 s in its `core` and `layers` column); the table holds the pair of the median ratio. The governing `tsconfig.json` is read once for the whole TypeScript half, and each aliased import costs one search through the `paths` of that file. Both budgets pass.

How the #88 row was measured: as the #81 row, with the `layers` pack at `reviewed = 3` (the script's setting), on an Apple M2 Pro laptop (10 cores, macOS) with `hyperfine` 2.0.0, on a release build. At `reviewed = 3` Java is on trial, so L1 follows the 500 Java files of the benchmark repository and L2 judges twice (the arrows of Rust and TypeScript, then all the arrows), which is the largest cost of the change. The count line says 13,500 imports, 5,256 of them to another layer, 5,244 inside one layer, and 3,000 not followed (the C# usings), and the run holds no finding. The hook call is the one of the #54 row, `hyperfine -N --warmup 10 --runs 200` with the denying gate; its slowest run was 89 ms and its mean is far below the budget. Other work ran on the machine, and the wall-clock time of `check` was noisy: two pairs of runs in a load average of 12 to 20 gave ratios of 0.97 and 0.89 (a pair with a run of 33.5 s in it), so they say nothing. Three pairs in a lower load (7 to 13) gave 1.34 (five runs), 1.41 and 1.42 (ten runs each); the table holds the pair of the median ratio of those three. The roots are worked out once per run from the package lines of the 500 Java files, and each import costs a few lookups in the file list. Both budgets pass.

How the #91 row was measured: as the #88 row, on the same kind of laptop (an Apple M2 Pro, 10 cores, macOS) with `hyperfine` 2.0.0, on a release build of the tip of the change, run with `taskpolicy -b nice -n 10`. This build has #89, which parses each Java file of a layer one more time to read the full names in its code, so the row is the first to count that cost. The benchmark repository is the one of the #88 row, at `reviewed = 3`, and the count line is the same: 13,500 imports, 5,256 of them to another layer, 5,244 inside one layer, and 3,000 not followed (the C# usings), with no finding. The hook call is the one of the #54 row, `hyperfine -N --warmup 10 --runs 200` with the denying gate (its output was checked to be a deny); its slowest run was 48.0 ms. Three pairs of runs of `check` (`--warmup 3 --runs 10`, in a load average of 4 to 5) gave ratios of 1.39, 1.37 and 1.24; the table holds the pair of the median ratio. The #88 row is not replaced: it shows the cost of the import resolver alone, and this row adds the second parse. Both budgets pass.

How the work stays small:

- **One pass collects, one pass judges.** As proctor reads each checked file, it notes the file's imports. Then it judges every finding from those notes. A file is read for this once, however many boundary rules run. The work grows in step with the number of files.
- **The file list is the one `check` already has** (`git ls-files`). Finding a target is a lookup in that list. Nothing is read from the disk that `check` doesn't already read, apart from the `tsconfig*.json` files that govern the TypeScript files in layers (each governing chain once, [TypeScript path aliases](ts-aliases.md) § Speed) and the search for `"paths"` in the others over those files.
- **No cache.** A cache is a second copy of the truth that can go stale. If the budget fails on a big repository, that's a design of its own.

**Each rule says how far it has to look.** L1 and L3 judge one file with the map and the file list beside it. L2 needs every file. Two things follow:

- The check engine design leaves "checking as the agent works" (a hook that checks the file just edited) to a later design with a time budget per edit. When it comes, it starts from this fact: a rule that needs every file runs in `proctor check`, at commit time and in CI, and never in a per-edit hook.
- `proctor check` doesn't take `PATH` arguments yet. The slice that adds them must keep this: with paths given, proctor still collects its notes from every checked file and checks the whole map, and prints only the findings in the named paths.

## How boundary rules are tested

A pattern rule is tested with one bad file and one good file. A boundary rule can't be, because its whole meaning is in where the files are. So each boundary rule has, for each language it covers, an **example repository**: a small folder tree under `src/rules/<slug>/examples/<language>/`, with a `config.toml` that holds its layer map and source files in several layers. A boundary rule's folder has no YAML: the code that finds its findings is Rust. TypeScript has one tree, which holds `.ts` and `.tsx` files: imports are written the same way in both.

It uses the marker that pattern rules use: each line the rule must flag ends with `// proctor: expect`.

The **example test** runs the rule on the tree with its `config.toml`, and fails unless the flagged lines are exactly the marked lines, in every file. An unmarked line that looks like a finding is a **near miss**.

There's one thing a boundary rule has that a pattern rule lacks. Mutation testing changes proctor's Rust code and checks that a test notices. It can't change a pattern's YAML, but the code that reads imports and finds targets is Rust, so here it can prove the tests bite.

For every boundary rule:

1. The example test passes in each language the rule covers. For each form this design lists (each form in "What proctor reads", for L1 and L2 and for L3), a marked line uses it, so a reader that stops seeing that form fails the test.
2. `proctor check` on a copy of the example repository, with the rule `required`, reports every marked line with its layers named, and exits 1. On a second copy, with each marked statement deleted whole, it reports nothing and exits 0.
3. Each row of "When the map is wrong" exits 2 and names the file and the key. No message tells the reader to turn a rule off.
4. Each output format has a snapshot of one boundary finding. The `agent` snapshot holds no `allow` and no `.proctor`.
5. An `allow` with a reason on a marked line suppresses that finding, and the summary counts it.
6. A file under `check.exclude` is never the source of a finding or of an arrow, and an import of it is still judged by its path.

Near misses that each example repository holds:

| Rule | Near misses |
|---|---|
| L1 | an import of a layer on the list; an import inside one layer; an import *from* a file in no layer; a library import; a file under an `except` glob; an import of another layer from a layer with `"any"`; the same words in a comment and in a string |
| L1, Rust | a path that starts with a name from an earlier `use` (missed by design, so a change that starts following it is noticed); `use super::*` inside `mod tests { … }`; `super::` that stays inside the layer; `pub(in crate::web)` in a file of another layer; a `crate::` path inside a macro call; `crate::Error` where `src/lib.rs` is in a layer on the list |
| L1, TypeScript | a non-relative import; `./order.js` that names `order.ts` in an allowed layer; an import of a stylesheet in no layer |
| L2 | a one-way arrow between two layers; in TypeScript, a circle closed only by `import type` |
| L3 | an import of a package that isn't on the list; a banned package imported from another layer, and from a file in no layer; `org.springframeworkx.Foo` against the entry `org.springframework`; a relative TypeScript import whose path holds a banned name; a Rust `crate::sqlx::helper` path; a Rust path that starts with a module the file declares (`mod http;` and `http::get(..)`, and the same with `mod http { … }`, against the entry `http`); a bare Rust name (`let sqlx = 1;`); the banned name in a comment and in a string; `@jakarta.persistence.Entity` with no import (missed by design) |

Marked lines that the examples must hold, because they're easy to get wrong:

- **L1, both languages:** an import of a file in no layer; an import of a file that `check.exclude` skips and that is in no layer.
- **L1, Rust:** a type imported from a module's first file (`src/web.rs`, with `use crate::web::Session`); a `use` group with one bad path among good ones; `pub use web::Session;` in a file that declares `mod web;`; `crate::Error` where `src/lib.rs` is in no layer.
- **L1, TypeScript:** `import "./x"`; an `export … from`; an `import type`; a target that is `x/index.mts`; an import of a `.js` file in no layer.
- **L2:** a cycle through three layers; a cycle whose every arrow is on a `may-import` list; a cycle with L1 off.
- **L3, each of the four languages:** the entry's own name, and a name under it. And a Java `.*` import and `import static`; a C# `using static`, an alias and a `global using`; a TypeScript `import type` and a `require("x/sub")`; a Rust path in the code with no `use` (`sqlx::query(..)`), one path in a `use` group, an attribute (`#[tokio::main]`), a macro's own path (`sqlx::query!(..)`), `::sqlx::query(..)`, and `extern crate sqlx;`.

**The pack's own behaviour** is tested through `proctor check`. packs.md hands some of its proofs to the first tickets that can give them, and those are here with this pack's own. "The work" says which ticket owns each:

1. With `layers` reviewed at 1, L2 is on trial: its findings aren't printed, they're in the log, and the exit code is 0. The stderr note names the rule, both editions and `--include-report-only`. Moving `reviewed` to 2 makes L2 run at its level.
2. A `[rules]` line beats the pack for a rule on trial, also with `off`, and the note stops listing that rule.
3. With `layers` reviewed at 2 and no `banned-packages` anywhere, L3 doesn't run, the run isn't an error, and one more stderr line says: `proctor: layers: no-banned-package-import is on trial and isn't running yet; it needs banned-packages in at least one layer`.
4. A pack that's on with every one of its rules `off` in `[rules]` needs no `[layers]` table.
5. With `--format agent`, the trial note, the "waiting" line, the import count line, the Java and C# line and the Rust crates line aren't printed.
6. With `[layers]` in the file, a hook call still reads its gates, and a broken layer map doesn't break a gate.
7. `proctor packs` prints the `layers` block after `core`, with `; on trial:` and the slug for a rule on trial, and with its `found` line. Its snapshot follows the registry as it is when the ticket lands. With a bad `check.exclude`, `proctor packs` now exits 2.
8. With `layers` reviewed at 1, L1 `off` in `[rules]` and no `[layers]` table, L2 is on trial and doesn't run. The run isn't an error, the trial note names L2, and no other line names it.

## Bootstrapping a repository

Everything above assumes the repository already has its map. Where does `paths = ["src/domain/**"]` come from? If a person writes the map from memory, it'll be wrong the way memory is wrong. If an agent guesses it, the map is the agent's opinion of the architecture, and every finding after that is an argument with a guess.

So proctor writes the first draft from the one thing nobody has to guess: the code as it is today. `proctor layers draft` reads, and never writes a file. It works before a repository has a `.proctor/` folder, and it gives the same output, byte for byte, for the same repository. Outside a git repository, or with a `.proctor/config.toml` that isn't valid TOML or has a bad `check.exclude`, it stops with exit code 2 and the error `proctor check` gives. A wrong `[layers]` table doesn't stop it: it doesn't read that table. All it takes from the configuration is `check.exclude`.

`proctor packs`, from packs.md, is the other half: it shows which packs there are, and this pack's line there says how many layers a draft would have.

### `proctor layers draft`

It prints a `[layers]` table on stdout: one layer for each folder of source, and in each `may-import` exactly the imports that exist today.

```toml
# proctor layers draft: 5 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.
# review: 2 files sit directly in src/ and are one layer, root.

[layers.application]
paths = ["src/application/**"]
may-import = [
  "domain",
  "storage",
]

[layers.domain]
paths = ["src/domain/**"]
may-import = [
  "storage",  # review: on a cycle: domain → storage → domain; a layer named `domain` doesn't usually import one named `storage`
  "web",  # review: a layer named `domain` doesn't usually import one named `web`
]

[layers.root]
paths = ["src/*"]
except = ["src/web.rs"]
may-import = [
  "application",
  "web",
]

[layers.storage]
paths = ["src/storage/**"]
may-import = [
  "domain",  # review: on a cycle: storage → domain → storage
]

[layers.web]
paths = ["src/web.rs", "src/web/**"]
may-import = []
```

**The draft describes; a person decides.** It holds no intent at all. The intent arrives when a person deletes a line: "`domain` may not import `web`" is an edit a human makes, and proctor then shows every place that breaks it. That's also the answer to who adopts the draft. Putting it in `.proctor/config.toml` is a person's call, as an `allow` is. The second line of the output says so to whoever runs the command, person or agent, and the command has no other wording.

**The promise, exactly.** Saved as the repository's `[layers]` table, a draft of two or more layers gives no error from "The map itself", and no L1 finding, because every import that exists is on a list. L2 still reports today's cycles, and they're exactly the arrows the draft marks. Three cases stop `proctor check` anyway, and all are in "A rule that would see nothing", doing their job: a draft with no layer, a draft with one, and a repository where proctor can follow no import at all. And there's one limit on "no L1 finding": a file in the draft that imports, by a relative path, a file the draft left out (below: a TypeScript file under a `tsconfig` that [TypeScript path aliases](ts-aliases.md) can't read, or a file in a hidden folder) imports a file in no layer, and L1 says so.

**What becomes a layer.** The draft covers Rust and TypeScript files as below, and Java files as [Java draft](java-draft.md) says: one layer for each package directly under a project's base package, and one layer for each test root. These are the imports proctor can follow.

- **A hidden folder is never part of the draft** (maintainer, 2026-12-17). A file whose path holds a folder whose name starts with `.` (`.claude/`, `.github/`, `.design-sync/src/`) counts for no layer and no root. Such folders hold the configuration of tools, not the code's architecture, and a name like `-claude` (the `.` made `-`) would only be noise in the map. A person who wants one in the map writes it by hand. A hidden Java or C# file is left out too: it isn't counted in the Java and C# review line. So that the saved map agrees with the draft, a folder layer takes each hidden folder under its folder out with an `except` glob, `<path of the hidden folder>/**` (`app/.cache/**`): one glob for each outermost hidden folder that holds a file git would commit, and none for a hidden folder of ignored files only, because an `except` that takes no file out is an error. A hidden folder inside a nested root needs no glob of its own: the nested root's glob takes it out.
- Each file has one **source root**: the nearest folder named `src` above it, or the top of the repository when there's none. A file counts only for its own root. So with `src/` and `tests/`, the files under `src/` belong to the root `src`, the files under `tests/` belong to the top, and `src` itself is never a layer of the top.
- **A folder layer.** For each root, each folder directly under it that holds a file of that root, at any depth, is one layer, named after the folder. Its `paths` is `<folder>/**`, plus, in Rust, the module's first file beside the folder (`src/web.rs`). The files that count are checked Rust and TypeScript files, and any file one of them imports (a JavaScript file, or one that `check.exclude` skips), so that no import in the draft leads outside the map, apart from the one case under "The promise, exactly".
- **A `root` layer.** For each root, the files directly in it are one layer, named `root`. Its `paths` is `<root>/*` (`*` for the top of the repository), with the first files of that root's folder layers under `except`. A root with no file directly in it has no `root` layer.
- **One root inside another.** When a layer's folder holds another source root (`src/web/src/`, or `packages/` over `packages/orders/src/`), that root's folder goes under the layer's `except`, so no file is in two layers.
- **Names.** A character that a layer name can't hold becomes `-`. A folder named `any` gives the layer `any-folder`. When two layers of different roots would share a name, each takes its root's label in front (`orders-domain`, `billing-domain`). Layers of one root that share a name get no label: they go straight to the numbers below, so `src/*` keeps `root` and a folder `src/root/` is `root-2`. A root's label is the name of the folder that holds its `src`; it's `src` for a `src` at the top of the repository, and `top` for the top itself. Two names that still clash get `-2`, `-3`, in the byte order of their first glob. Marks and lists use these final names.
- **Order and bytes.** Layers are printed in the byte order of their names. A `may-import` list is in the same order, one entry to a line, indented two spaces. A mark follows its entry's comma after two spaces. An empty list is `may-import = []`.

**proctor's own repository, worked.** It has `src/` with a flat set of files and two folders, `src/output/` and `src/rules/`, and it has `tests/`. That's two roots, `src` and the top. No name clashes, so none gets a label:

```toml
# proctor layers draft: 4 layers, with the imports as they are today.
# A draft for a maintainer to review. An agent shows it to the maintainer and doesn't add it to .proctor/config.toml.
# To forbid an import, delete its line from a may-import list. Each use of it is then an L1 finding to fix.
# review: 20 files sit directly in src/ and are one layer, root.

[layers.output]
paths = ["src/output/**"]
may-import = [
  "root",  # review: on a cycle: output → root → output
  "rules",  # review: on a cycle: output → rules → root → output
]

[layers.root]
paths = ["src/*"]
may-import = [
  "output",  # review: on a cycle: root → output → root
  "rules",  # review: on a cycle: root → rules → root
]

[layers.rules]
paths = ["src/rules/**"]
may-import = [
  "root",  # review: on a cycle: rules → root → rules
]

[layers.tests]
paths = ["tests/**"]
may-import = []
```

(That's its shape on 2026-12-12; the file count will move.) It's honest about what it finds: most of proctor sits flat in `src/`, so most of its structure is inside `root`, and the draft says so on its fourth line. `tests` lists nothing, because a test file imports the library by its crate name, which proctor doesn't follow. Ticket 7 starts from here.

**The lines at the top.** The first three are fixed, and the first holds the number of layers. After them come the `# review:` lines whose condition holds, in this order. With a count of one, a line uses the singular, and these are the whole lines: `# review: 1 file sits directly in <root>/ and is one layer, <name>.`, `# review: 1 Java or C# file isn't in this draft. Its layer is written by hand.`, and `# review: <file>: <reason> The 1 TypeScript file under <folder>/ isn't in this draft.`

| Line | When |
|---|---|
| `# review: no Rust or TypeScript files, so there is nothing to draft.` | There are none. No table follows. With Java drafted, the line reads `no Rust, TypeScript or Java files` ([Java draft](java-draft.md)) |
| `# review: one layer only. A map needs two, and proctor doesn't invent folders.` | The draft has exactly one layer |
| `# review: N files sit directly in <root>/ and are one layer, <name>.` | Once for each `root` layer, in the byte order of its name. For the top of the repository, `<root>/` reads `the top of the repository`. |
| `# review: N Java and C# files aren't in this draft. Their layers are written by hand.` | The repository has checked Java or C# files. With Java drafted, it names C# only, and [Java draft](java-draft.md) adds the base package line and the line for Java files that give no root |
| `# review: <file>: <reason> The N TypeScript files under <folder>/ aren't in this draft.` | Once for each `tsconfig*.json` that a row of [TypeScript path aliases](ts-aliases.md) § When proctor can't read it stops, when a checked TypeScript file is under it, in the byte order of its path. `<file>: <reason>` is what `proctor check` says for that row, with a full stop: for a chain that can't be read, the file that is wrong (a base that the nearest file extends can be it) and what is wrong with it; for a `"paths"` key that no chain reads, `<path> sets "paths", and no tsconfig.json that governs these files reads it.`, with the file that holds the key as `<path>`. `<folder>/` is the folder of the stopped file: the nearest `tsconfig.json` for a chain, the file with the key for a key that no chain reads. It reads `the top of the repository` when that's where it is |

**Java** is drafted one level under each project's base package, the longest package that its main files share, and a test root is one layer ([Java draft](java-draft.md), accepted 2026-12-22). **C#** isn't drafted: its layers are written by hand.

**TypeScript under a `tsconfig`.** The draft reads the `tsconfig` files as `proctor check` does ([TypeScript path aliases](ts-aliases.md)), so an import through an alias (`@/lib/money`) is an arrow like a relative one, and a TypeScript file under a `tsconfig` with `"paths"` is drafted. **A TypeScript file under a `tsconfig` that one of the rows of "When proctor can't read it" stops is left out**, for the reason "A rule that would see nothing" gives: with those files in a layer, `proctor check` stops. The files are all the checked TypeScript files under the folder of the stopped file (see the last row of "The lines at the top"). Such a file makes no folder a layer. Where a drafted folder holds some of them beside files that do count, the layer gets one `except` glob for each TypeScript ending that's present there, in byte order: `<folder>/**/*.ts`, `<folder>/**/*.tsx`, and so on. `<folder>` is the folder of the stopped file when that's inside the layer's folder, and the layer's own folder when the stopped file sits above it. A `tsconfig` that can't be read at all (a file the operating system refuses) isn't a row: the draft stops with exit code 2 and the message of `proctor check`. A TypeScript repository whose one `tsconfig.json` isn't valid JSON therefore gets the first three lines, that review line, and no table.

**Two marks on an entry, and only two.** A mark is a `# review:` comment after an entry. It changes nothing in the table. An entry with both gets both, in this order, joined by `; `.

| Mark | When |
|---|---|
| `on a cycle: a → b → a` | The arrow is on a cycle, by L2's definition, with L2's way of spelling the way back |
| `` a layer named `X` doesn't usually import one named `Y` `` | The folder of the importing layer is named `domain`, `model` or `entities`, and the folder of the imported one is named `web`, `api`, `http`, `ui`, `cli`, `controllers`, `handlers`, `db`, `storage`, `persistence`, `infrastructure` or `infra`. The whole folder name, in any letter case. `X` and `Y` are printed as the final layer names |

The second mark is the only place the draft has an opinion, so it's kept where you can see it: one fixed list, written here and printed by `proctor explain layers`, and each mark says the convention in words. It's the direction Martin's Dependency Rule gives (§ L1). The storage names are on it though Fowler would let that import stand, because a mark is a question, not a verdict. The arrow stays in the list either way.

**What the draft doesn't do.**

- It doesn't read an existing `[layers]` table or merge with one.
- It doesn't draft `banned-packages`: a ban is pure intent, and there's nothing in the code to read it from.
- It doesn't see what proctor can't follow ("What proctor can't see"). In a Rust workspace with one crate per layer, each crate's `src/` is a root of its own. So the draft isn't one layer for each crate: it's the folders inside each crate, with labels where names clash, and lists that hold only the imports inside a crate. A person who wants a crate to be a layer joins its layers into one by hand.

### How we'll know it works

1. The command, run twice on one repository, prints the same bytes, and creates or changes no file. A repository with no `.proctor/` folder still has none. Outside a git repository, it exits 2. A wrong `[layers]` table doesn't stop it.
2. The draft is valid TOML. Saved as a repository's `[layers]`, with the `layers` pack on, a draft of two or more layers gives no configuration error and no L1 finding, and its L2 findings are exactly the arrows it marked as on a cycle.
3. Deleting one line from a `may-import` list in the draft makes each import behind that line an L1 finding.
4. The draft of the example tree matches its snapshot: the three fixed lines, then its review lines in the table's order, then the layers in byte order, one entry to a line.
5. A Rust module's first file is in its layer's `paths`. Files directly in `src/` are in `root`, with those first files under `except`.
6. A tree laid out as proctor is (`src/` with files and two folders, and `tests/`) gives the four layers of the worked case, none named `src`, and saved as the map it passes test 2.
7. Two roots with a folder of the same name give labelled names. A folder named `root` beside a `root` layer gives `root-2`. A folder named `any` gives `any-folder`. A source root inside a layer's folder is under that layer's `except`. A top-level TypeScript file beside `packages/orders/src/` gives a `root` layer with `paths = ["*"]` and no layer named `packages`.
8. Each line of "The lines at the top" appears when its condition holds, with its exact words, and not otherwise. One folder, and no folder, each give one layer. Each of these exits 0.
9. A TypeScript file under a `tsconfig*.json` that a row of "When proctor can't read it" stops is in no drafted layer, also where its folder is one, and the draft saved as the map passes test 2. A relative import of such a file from a drafted one is the one L1 finding the saved draft can give. A TypeScript file under a `tsconfig` with `"paths"` that proctor reads is drafted: an import through an alias is an arrow, and the saved map gives no L1 finding and the L2 findings of its marked arrows.
10. The naming mark appears for each pair on the fixed list, in any letter case, and for no other pair. An arrow with both marks has both, joined by `; `. A marked arrow is still in its list.
11. A Rust or TypeScript file in a hidden folder (`.tools/a.ts`, and `app/.cache/b.ts` under a drafted folder) is in no drafted layer and makes no layer, also a `src` root under a hidden folder (`.design/src/c.ts`); no layer's name starts with `-` because of it; `app` has `except = ["app/.cache/**"]`, and a hidden folder inside a nested root gets no glob; the draft saved as the map passes test 2, also when `b.ts` imports a layer that `app` doesn't list, apart from the one L1 finding that "The promise, exactly" names.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere first. Run `proctor layers draft` for a first map. Edit the map until it says what you mean, and get it past its errors: a wrong map stops the run at every level, `report-only` included, because a map has to be right before any finding means anything. Then start the pack at `level = "report-only"`, read the findings and the import count line for about a week, and raise the level if fewer than one finding in ten is a false alarm. That's the bar the limits design set.
- **In proctor's own repository.** Later than usual, for the reason packs.md gives: agents working on proctor are gated by the *released* proctor, and a released proctor that doesn't know `[layers]` would call the whole file broken and refuse their tool calls. So proctor's own `.proctor/config.toml` gets a `[layers]` table only after a release that understands it is the one installed. Until then, the example repositories are what prove the rules, and CI runs them.

## The work

Each ticket lists the behaviours above that it must prove. "Packs 1" and "packs 2" are the tickets of [packs](packs.md).

| # | Ticket | Depends on |
|---|---|---|
| 1 | **The layer map.** `[layers]`, added to the one list of permitted top-level keys so the hooks accept it, and every row of "The map itself". The error for an unknown top-level key then lists four: "the `[rules]`, `[check]`, `[packs]` and `[layers]` tables", and the two existing tests that assert its words change again. Test 6 of "The pack's own behaviour" | packs 1, which pins the three-table words this ticket extends |
| 2 | **Boundary rules, and L1 in Rust and TypeScript,** in one ticket, so the rule ships whole. The `layers` pack at edition 1. The boundary kind, findings whose words name their layers, the two import readers, the rows of "A rule that would see nothing" for L1, the import count line, the two stderr lines about Java and C# files and about Rust crates, the example-repository test, and the first row of the § Speed table, measured on ticket 2a's benchmark repository. The pack's block in `proctor packs`, with the fixed `found` line `not counted yet`, and the snapshot of `proctor packs` changes with it | 1, 2a, and packs 1 |
| 2a | **The benchmark repository.** The script of § Speed that writes it: 2,000 source files, 500 in each language, in eight layers, each file with ten imports, and its `[layers]` table. Split from ticket 2 to keep that ticket inside one context; it holds no rule | 1 |
| 3 | **L2 `no-layer-cycle`,** in Rust and TypeScript. It proves the trial through `proctor check`, as packs.md asks of the first edition 2 of any pack. It does so also when C1 ([a catch of every error](catch-all.md)) gave `core` its edition 2 first: C1 is `report-only`, so only L2 can show a rule that rises when `reviewed` moves on. Tests 1, 2, 4 and 8 of "The pack's own behaviour", and test 5 for every line but the "waiting" line | 2 |
| 4 | **L3 `no-banned-package-import`,** in all four languages, with `banned-packages` and its two error rows. It's the first rule whose design gives it a "waiting" line, so by the rule in packs.md it builds the line: test 3 of "The pack's own behaviour", and the "waiting" line's part of test 5 | 2 and 3. It's edition 3, and the editions test needs edition 2 to exist |
| 5 | **`proctor layers draft`.** The draft, its two marks, the review lines at its top, and the fixed list of names in `proctor explain layers` | 2 and 3 |
| 6 | **The `layers` block of `proctor packs`,** with its `found` line, and `; on trial:` shown for a rule of `layers`. It uses ticket 5's code for roots and layers. A bad `check.exclude` now stops `proctor packs`, so test 9 of packs.md changes with it. Test 7 of "The pack's own behaviour" | 4 and 5, and packs 2 |
| 7 | **proctor's own repository** declares its layers and switches the `layers` pack on, beside `core`. The ticket starts from `proctor layers draft` on proctor itself, and a maintainer edits and accepts the map, because the map is a statement about proctor's architecture | a release that holds 1 to 6, installed, and packs 3 |

No rule in this design gains a language after the ticket that adds it.

No ticket needs a new dependency, and none touches the release flow. A ticket that finds it wants a crate stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, the entry-point table.** The row of maintainers' commands gains `layers draft`: human text, read-only.
- **`docs/foundations.md`, Scope rule 3.** After the sentence packs.md adds: "`proctor layers draft` prints a first layer map from the code as it is. It never writes."
- **`docs/foundations.md`, Scope rule 4.** In the list of what a repository configures, "layers" becomes "the layer map: each layer's files, what it may import and which packages it bans".
- **`docs/foundations.md`, Rule and language decisions.** A second dated exception to "a rule ticket covers every supported language": "L1 and L2 cover Rust and TypeScript, where an import names a file. Java and C# wait for a design of their own (layers)."
- **[The check engine](check-engine.md).**
  - The list of permitted top-level keys gains `[layers]`, after `[packs]`.
  - § Explaining a rule: for `layers`, the pack form also prints the draft's list of names.
  - § The fingerprint gains L2's: the rule and the two layer names.
  - "For the implementer" gains the boundary kind, and a finding that fills the gaps in its rule's words.
- **[Pattern rules](pattern-rules.md).**
  - § Languages gains the L1 and L2 exception, beside R7b's.
  - § What a rule is made of gains the boundary rule's folder: no YAML, and an example tree for each language.

## Not in this design

- The rules, packs and languages in the "Out" table above.
- **An `event-sourcing` pack.** Deferred by the maintainer's decision, as the "Out" table says.
- Reading build files. Until then, TypeScript aliases and crate-to-crate imports aren't followed.
- A rule that every source file must be in a layer. L1 already keeps layer code from importing a file outside the map; what's left is that such a file isn't checked itself.
- Boundary rules in a per-edit hook, and a cache of the import notes.
- A gate that refuses edits to `.proctor/`.

## Questions for the maintainer

**Ruled, 2026-12-12.** The maintainer took the recommended answer to each of the eleven. They stay below as the record of what was asked. Nothing in this design is open.

1. **Do L1 and L2 ship for Rust and TypeScript only?** It's a second exception to "a rule covers every supported language", and it leaves Java and C# repositories with L3 alone from the `layers` pack. Recommended: yes. Those two languages need a design that argues their false alarms one by one, and L3 covers all four meanwhile.
2. **Do TypeScript aliases and Rust crate-per-layer workspaces wait?** For TypeScript, proctor stops with an error, and the way out is to keep those files out of the layers. For a Rust workspace with one crate per layer, L1 and L2 pass without checking anything between the crates, and only a stderr note says so. That's the most common way to layer Rust, so it's the larger cost of the two. An error there would leave such a workspace no way to use the pack at all, which is why it's a note. L3 can ban a sibling crate or workspace package by name, which covers part of the gap by hand. The alternative is a hand-kept table of aliases in proctor's configuration, which an earlier draft had and two reviews found holes in. Recommended: wait for the design that reads build files.
3. **Is a glob that matches no source file an error (exit 2), or a warning?** An error stops CI on the commit that deletes a layer's last file. Recommended: an error. A warning in a CI log is a typo nobody reads.
4. **Does layer code importing a file in no layer count as an L1 finding?** It closes the bridge-file door. It also means a repository can't map only part of its code without a catch-all layer, and a Rust crate's first file has to be on the map. Recommended: yes.
5. **The slugs.** The research called these rules `closed-layers`, `no-module-cycles` and `domain-imports-no-framework`. This design names them `no-undeclared-layer-import`, `no-layer-cycle` and `no-banned-package-import`. "Closed" means something narrower in the books, the unit here is the layer, and the third rule works for any layer and any package, so a name that says "domain" and "framework" would promise less than it does. Slugs are permanent. Recommended: the new names.
6. **The codes.** L1, L2 and L3 take their letter from the pack. The R and F codes took theirs from the level a rule was meant for, which is now a fact of its own. Recommended: the pack letter for new rules, and leave R and F as they are. Codes are nicknames and can change.
7. **The `check` budget of "at most double" on the benchmark repository.** It's a first number, picked before anything was measured. Recommended: accept it, and let ticket 2's measurement overrule it.
8. **Must a `banned-packages` entry match an import somewhere in the repository?** It's what catches a typo in the list. It has three prices: a package can't be banned before the first file uses it, the commit that removes the last import must remove the entry, and a package used only in forms L3 can't read can't be banned at all. Recommended: yes. A ban that can't be checked against anything is a ban nobody can trust.
9. **Does the draft cover Rust and TypeScript only?** Java and C# layers would be written by hand, because proctor can't follow their imports and would have to guess which folder level is a layer. Recommended: yes, for the reason L1 and L2 stop at those two languages.
10. **Is the list of names behind the draft's second mark right?** `domain`, `model` or `entities` importing `web`, `api`, `http`, `ui`, `cli`, `controllers`, `handlers`, `db`, `storage`, `persistence`, `infrastructure` or `infra`. It's the draft's only opinion. The storage names are the debatable part: Martin would mark them and Fowler wouldn't. Recommended: keep the list as written, since a mark only asks a question.
11. **One wording for people and agents, in `proctor layers draft`?** (packs.md asks the same of `proctor packs`, as its question 3.) The command has one output. Its own lines say that a maintainer adopts it and that an agent shows it. The cost: those lines name `.proctor/config.toml` and `may-import` to an agent, which the `agent` format of a finding never does. Here the agent is told what not to do with a draft it can already read, and a finding's rule is about not offering a way out of a finding. Recommended: one wording. A second one is a second text to keep true.
