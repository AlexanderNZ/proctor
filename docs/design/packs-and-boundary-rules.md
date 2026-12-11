# Design: packs, and rules that know your architecture (boundary rules)

Status: **proposed** 2026-12-12. It adds no dependency. A change to the design is a change to this document first.

proctor's rule list is about to grow from five to dozens, and the next rules worth having can't be checked from one file. This design answers both: rules come in **packs** that a repository switches on as a group, and a new kind of rule, the **boundary rule**, reads a map of the repository's architecture from its configuration.

## The problem

**One: growth.** Today proctor has one rule built (R1) and four designed ([limits, flags and sleeps](limits-flags-and-sleeps.md)). A review of twelve books for rule candidates (2026-12-12) found 38 more that a tool can check, in nine groups. A repository turns a rule on with one line in `[rules]`. At five rules that's fine. At forty, the configuration is a wall of slugs, and nobody can say at a glance what a repository has chosen. Every new rule also means an edit in every repository that wants it.

**Two: architecture.** Some of the best candidates aren't about the shape of a line of code. They're about where the line is:

- "The domain layer doesn't import the web layer."
- "Nothing deletes a stored event."
- "Only a projection writes a read model."

`use crate::web::Session;` is a perfectly good line. It's wrong only in a file under `src/domain/`. A pattern rule looks at one file's syntax tree and can't know which code is which. `docs/foundations.md` already lists "layers" as something a repository configures (Scope rule 4). Nobody has designed them.

An agent takes the shortest path: a controller that calls the database, a command handler that patches the read model because that made the test pass. The architecture document that says not to is prose. *Software Architecture: The Hard Parts* (Ford et al., "Using Fitness Functions") has the answer in one sentence:

> By codifying rules about code quality, structure, and other safeguards against decay into fitness functions that run continually, architects build a quality checklist that developers can't skip.

## Before and after

**Before.** Every rule is a line, and the architecture is a document that a reviewer holds in their head:

```toml
[rules]
no-swallowed-error = "required"
no-endless-loop = "flagged"
no-call-without-timeout = "required"
no-flag-argument = "flagged"
no-sleep-to-wait = "flagged"
# ...and one more line for each rule after this
```

**After.** The repository says which packs it wants, and describes itself once:

```toml
[packs]
core           = { level = "required", reviewed = "0.4.0" }
layers         = { level = "required", reviewed = "0.4.0" }
event-sourcing = { level = "required", reviewed = "0.4.0" }

[layers.web]
paths = ["src/web/**"]
may-import = ["application"]

[layers.application]
paths = ["src/application/**"]
may-import = ["domain", "storage"]

[layers.domain]
paths = ["src/domain/**"]
may-import = []

[layers.storage]
paths = ["src/storage/**"]
may-import = ["domain"]

[layers.projections]
paths = ["src/projections/**"]
may-import = ["domain", "storage"]

[event-sourcing]
event-tables = ["events"]
read-model-tables = ["order_summary"]
read-model-writers = ["projections"]
```

(The release numbers in this document are examples.) And `proctor check` reports the code that's in the wrong place:

```
src/application/place_order.rs:41:9: flagged E2[read-model-written-by-projections] this SQL writes the read-model table `order_summary`, which only `projections` may write; fix: record an event, and let a projection update the table
src/domain/order.rs:3:5: required L1[no-undeclared-layer-import] layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`
src/web/admin.rs:88:9: required E1[no-event-update-or-delete] this SQL deletes from the event table `events`; fix: record a new event that reverses or corrects the old one
```

## The words this design uses

- **Pack.** A named group of rules, defined inside proctor. `core` is a pack.
- **Recommended level.** The level a rule's design argues for: `required` for R1, `flagged` for F2. Until now it was advice in the rule's explanation. This design makes it a fact that proctor holds for each rule.
- **Layer.** A named set of a repository's files: `domain`, `web`, `projections`. The books use "layer" for a tier of an architecture. Here it's any part that the repository gives a name to.
- **Layer map.** The `[layers]` table: every layer, the files in it, and the layers it may import.
- **Boundary rule.** A rule of the form "code in place A must not depend on, or write to, thing B", where the repository's configuration says what A and B are.
- **Import.** The line where one file names another part of the code: `use` in Rust, `import` in Java and TypeScript, `using` in C#.
- **Reviewed.** The proctor release at which a repository's maintainers last looked at what a pack holds.

## What's in, and what's out

| In | Why |
|---|---|
| The pack mechanism, and the `core` pack with R1, R7a, R7b, F2 and F7 | It solves problem one, and it changes nothing for a repository that doesn't use it |
| The boundary rule kind and the layer map | It solves problem two |
| The `layers` pack: L1 `no-undeclared-layer-import` and L2 `no-layer-cycle` | The smallest proof of "depends on". They need a layer map and nothing else |
| The `event-sourcing` pack: E1 `no-event-update-or-delete` and E2 `read-model-written-by-projections` | The smallest proof of "writes to". Same kind, same layer map, a different B |

| Out | Why |
|---|---|
| `no-config-secret-in-code` | It's the top-ranked candidate, and it's a pattern rule. It needs its own argued design (a word list, placeholder values, test paths), as each rule in the limits design got. It depends on nothing here except a `core` pack to join, so it's the right first rule to arrive in a pack *after* the pack exists |
| A `ddd` pack, and `domain-layer-isolated` | A domain layer with `may-import = []` is L1 already. A second rule would be a second copy of it. The pack waits for the aggregate rules, which need more configuration than a layer map |
| `immutable-event-types` | It's a pattern rule that runs only on some files. The layer map gives it the files, and that's the easy part. The four-language "what is immutable" shape is a pattern design of its own |
| The `services`, `messaging`, `observability`, `api` and `containers` packs | Each needs facts this design doesn't hold yet (who owns which table, which calls publish) or a different kind of check (manifests, API descriptions) |
| Packs that a repository defines itself | `[rules]` already lets a repository list any rules it likes |

## Packs

### What a pack is

A pack is a list of rules that belong together, built into proctor. Every rule is in exactly one pack. The pack is part of the rule's own entry in the registry (the one table of every rule), next to two more facts: its recommended level, and **since**, the release in which it joined the pack. There's no second list to drift.

| Pack | For | Needs from the repository | Rules in this design |
|---|---|---|---|
| `core` | any code in a supported language | nothing | R1, R7a, R7b, F2, F7 |
| `layers` | a repository that names its layers | `[layers]` | L1, L2 |
| `event-sourcing` | a repository that stores events and builds read models from them | `[layers]` and `[event-sourcing]` | E1, E2 |

The three rules about `allow` comments are in no pack. They're always on, as before.

`proctor explain core` prints the pack: what it's for, what it needs, and each rule with its code, slug, recommended level and `since`. `proctor explain <rule>` gains a line with the same three facts, taken from the registry. Pack names and rule slugs never clash; a test checks it.

### Switching a pack on

```toml
[packs]
core = { level = "required", reviewed = "0.4.0" }
```

- **`level`** is a ceiling: the most that any rule of the pack does. It's `required`, `flagged` or `report-only`. To switch a pack off, remove its line.
- **`reviewed`** is a proctor release, written as three numbers. It says: "we've looked at this pack as it was in 0.4.0".

Both keys are required. A pack name, a key or a level that proctor doesn't know is an error, like an unknown rule name today.

Why a ceiling? Because a pack's rules don't share a level. R7a is recommended at `flagged`, because a pattern can't tell a server's main loop from a bug. Forcing it to `required` because its neighbour R7b is `required` would fail builds on correct code. So `level = "required"` means "each rule at its recommended level", `level = "flagged"` means "nothing in this pack fails the build", and `level = "report-only"` means "log it all, print nothing".

### The level of one rule

For each rule, the first line that applies decides:

1. **`[rules]` names it.** It runs at that level, or it's `off`. A single rule's line always beats its pack, up or down.
2. **Its pack is on, and the rule is newer than `reviewed`.** It runs `report-only`.
3. **Its pack is on.** It runs at the lower of the pack's level and its own recommended level.
4. **Otherwise** it's off.

| Config | R7b (recommended `required`) | R7a (recommended `flagged`) |
|---|---|---|
| `core` at `required` | required | flagged |
| `core` at `flagged` | flagged | flagged |
| `core` at `report-only` | report-only | report-only |
| `core` at `required`, and `[rules] no-endless-loop = "required"` | required | required |
| `core` at `required`, and `[rules] no-endless-loop = "off"` | required | off |
| no `[packs]`, and `[rules] no-endless-loop = "flagged"` | off | flagged |

### A rule that arrives later

Here's the collision. foundations says proctor never turns a rule on by itself. The accepted designs say a new rule runs `report-only` first, and moves up only when fewer than one finding in ten is a false alarm. And now a repository says "switch on `core`", and six months later proctor ships a release with a new rule in `core`.

If the new rule ran at its recommended level, an upgrade of proctor could turn a green build red with a rule nobody there has seen. If it stayed off, "switch on a pack" would mean "switch on the rules it had one day, and edit every repository again for each new one", which is problem one again.

`reviewed` is the way through. **Switching on a pack chooses the rules it holds at the release you reviewed. A rule that joins later gets its trial, and nothing more, until you say so.**

- A rule whose `since` is later than the pack's `reviewed` runs `report-only`. That's silent to the agent, prints nothing, and can't fail a build. Its findings go to the log.
- While any such rule exists, `proctor check` says so on stderr, once per run:

  ```
  proctor: core has 1 rule newer than your review (0.4.0), running report-only: no-config-secret-in-code (0.5.0). Read its findings, then set packs.core.reviewed = "0.5.0"
  ```

- A maintainer reads the log. If fewer than one finding in ten is a false alarm, they set `reviewed = "0.5.0"`, and the rule moves to its level under the ceiling. If the rule cries wolf, they still move `reviewed` on, and add one `[rules]` line that keeps that rule at `report-only` or `off`.

So the trial that the accepted designs ask for happens without anyone remembering to start it, and moving a rule up is still an edit that a person makes in their own repository. An upgrade alone never fails a build.

The same reasoning binds proctor's side:

- **A rule never changes pack.** Moving one would switch it on or off in repositories that didn't ask.
- **A rule's recommended level never goes up.** It can go down. If a rule ever has to get stricter, that's a change to this design first.
- **`reviewed` may be later than the proctor that reads it.** A laptop and CI can be a release apart, and each simply runs every rule it knows.

### R1 and the four designed rules

They become the `core` pack, with the recommended levels their designs give. `since` is the release each one shipped in.

**For a repository that lists them one by one, nothing changes.** `[rules]` works exactly as it does now. With no `[packs]` table, a rule that `[rules]` doesn't name is off. Such a repository can stay as it is for good, or swap its lines for one `core` line when it likes. If it keeps both, its `[rules]` lines win.

## The layer map

```toml
[layers.domain]
paths = ["src/domain/**"]
except = ["src/domain/generated/**"]   # optional
may-import = ["shared"]
```

- **`paths`** and **`except`** are globs, relative to the top of the repository, with the same rules as `check.exclude`: `*` matches within one folder name, `**` across folders. A file is in the layer when it matches a `paths` glob and no `except` glob.
- **`may-import`** is the list of layers that this layer's files may import, or the word `"any"`. A layer may always import itself. Every layer must say one or the other: a missing `may-import` is an error, because "I forgot" and "anything goes" must not look the same.
- **A file is in one layer or in none.** A file in no layer is fine: tests, scripts and the file that wires everything together often belong to no layer.
- A layer's name is ASCII letters, digits, `-` and `_`.

### When the map is wrong

A wrong map is the dangerous failure, because a check that silently matches nothing looks exactly like a clean repository. The read-first gate design set the principle: a typo must never quietly switch a check off. So every one of these stops `proctor check` with exit code 2 and a message that names the file and the key:

| What's wrong | Why it's an error, not a shrug |
|---|---|
| A glob that isn't valid, is absolute, holds `..`, or is empty; a layer with no `paths` | The same rule as a gate's paths |
| A glob that matches no file git would commit | `src/damain/**` guards nothing. So does `src/web/**` a week after someone renames the folder to `src/http/` |
| A file that falls in two layers | proctor would have to guess which rules apply. The message names the first such file and both layers. `except` is how you carve one layer out of another |
| A `may-import`, `read-model-writers` or `may-delete` entry that names no layer | A typo in a layer name |
| A missing `may-import` | See above |
| A pack that's on while a table it needs is missing | `layers` without `[layers]` checks nothing |
| A boundary rule that's on with nothing to check: `[layers]` with fewer than two layers for L1 or L2; no `event-tables` and no `delete-calls` for E1; no `read-model-tables` or no `read-model-writers` for E2 | The message says what to add, or how to turn that one rule off in `[rules]` |
| A table in `event-tables` or `read-model-tables` that no string in the checked code names | proctor finds writes by their SQL text (below). If nothing names the table, the name is misspelt, or the code reaches it some way proctor can't see. Either way the rule would pass for ever and prove nothing |
| An unknown key in `[layers.<name>]` or `[event-sourcing]` | As everywhere else in the file |

The map is checked whenever `[layers]` exists, whether or not a rule uses it yet, so a repository can write its map first and switch the pack on second.

One typo proctor can't catch: a misspelt name in `delete-calls`. Nothing else in the code should name that call, so there's nothing to check it against.

**A wrong map never breaks a gate.** The hooks read the same file for their gates. They accept the new tables and don't look inside them.

**An older proctor stops on the new tables,** with "unknown top-level key". That's the existing rule doing its job. Upgrade proctor on every machine and in CI before you add `[packs]`, `[layers]` or `[event-sourcing]` to a repository.

## What "depends on" means

A file **depends on** a layer when one of its imports names code in that layer. proctor works this out **lexically**: from the text of the import and the paths of the repository's files. It runs no compiler and reads no build file. That's what keeps it fast and the same on every machine. It's also where every miss below comes from.

Each import has a **target**: the file, or files, it names. A target outside the repository (a library) or in no layer is never a finding.

| Language | What proctor reads | How it finds the target |
|---|---|---|
| Rust | Every path that starts with `crate::`, `super::` or `self::`, in a `use` line or anywhere else in the code. A `use` group (`use crate::{a, b::c}`) is one import for each path in it | `crate` is the nearest `src/` folder above the file, and `super` and `self` are worked out from the file's own place in it. `crate::a::b::Item` is the file of the longest leading part that is a module: `src/a/b.rs` or `src/a/b/mod.rs`, else `src/a.rs` or `src/a/mod.rs`, else the crate's root file |
| Java | `import`, `import static`, and both with `.*` | proctor reads the `package` line of every Java file. The target is the longest leading part of the import that is one of those packages. If the next word is a type with its own file in that package (`Order.java`), the target is that file. Otherwise it's every file of the package |
| TypeScript | `import … from "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` when `x` is written out as a string. `import type` counts | Only a relative `x` (`./`, `../`). It's resolved against the importing file's folder, and matches `x.ts`, `x.tsx`, `x.mts`, `x.cts`, `x/index.ts` or `x/index.tsx`. An ending of `.js`, `.jsx`, `.mjs` or `.cjs` is read as its TypeScript twin |
| C# | `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each with `global` | proctor reads the `namespace` of every C# file. The target is every file that declares the longest leading part of the `using` that is one of those namespaces |

### What proctor can't see

Named once here, because they apply to every rule that reads imports.

**Missed, by design:**

- **Dependency injection.** A web class that asks for an `OrderStore` interface from `domain` imports only `domain`. That the object it gets at run time comes from `storage` is the point of the technique, and it isn't a finding. The file that wires the two together imports both: put it in a layer that may, or in no layer.
- **Reflection and names in strings:** `Class.forName("…")`, `Type.GetType("…")`, a framework that scans for components.
- **Re-exports.** If `shared` re-exports something from `web`, a file that imports it from `shared` depends on `shared` as far as proctor can tell. The re-export line itself is an import, and it's checked.
- **A name written in full with no import:** `com.example.web.Session s` in Java, `Example.Web.Session` in C#.
- **Code that's in scope with no import:** two Java files in one package, and C# code in `Example.Orders.Web`, which sees `Example.Orders` without a `using`.
- **Rust:** a path that doesn't start with `crate::`, `super::` or `self::`; anything inside a macro call (the limits design explains why); a module moved with `#[path]`; a file outside `src/` (`tests/`, `examples/`, `benches/`) or in `src/bin/`, which is its own crate; and an import by the crate's own name, as `main.rs` or another crate of the workspace writes it.
- **TypeScript:** every import that isn't relative. That includes path aliases from `tsconfig.json` (`@/domain/order`) and the package names of a monorepo's workspaces. In a codebase that uses aliases everywhere, this is most of the imports.
- **Dependencies in build files:** a Cargo workspace member, a `.csproj` project reference, a Gradle module. Reading build files is the capability R2 is waiting for too, and it's a design of its own.
- **Generated code that isn't committed.** proctor sees the files git would commit. An import of a file that a build step writes has no target.

**The tell.** Misses are silent, and the TypeScript one is big. So when a rule that reads imports is on, `proctor check` prints one more line on stderr:

```
proctor: 163 of 412 imports point into a layer
```

If that says 3 of 400, the rule isn't seeing your code, and you know before you trust a clean result.

**False alarms, named:**

- **An unused import.** A C# `using` or a Java `import` that nothing uses is still an import. The answer is to delete it.
- **A package or namespace spread over two layers.** A Java `.*` import, an import of a type with no file of its own, or a C# `using`, targets every file of the package or namespace. If some of those files are in a layer the importer may not use, that's a finding, even when the importer uses only the others. The answer is one package, one layer.

`check.exclude` works as before: an excluded file is never checked, so it's never the source of a finding. It's still a file, so it can be a target, and it still counts when proctor asks whether a glob matches anything.

## L1 `no-undeclared-layer-import`

**The rule in one line:** a layer imports only the layers its `may-import` list names. Recommended level: `required`.

**Flagged:** an import in a file of layer A whose target is in layer B, when B isn't A and isn't in A's `may-import`. A layer with `may-import = "any"` has no L1 findings. The finding starts at the path or the string of the import, so in a multi-line `use` group it's on the line of the offending path.

**Where the books stand.** They agree that layers should limit who calls whom, and they disagree on how strictly. *Fundamentals of Software Architecture* (Richards and Ford, "Layers of Isolation") gives the case for strict:

> If the presentation layer can directly access the persistence layer, then changes made to the persistence layer would impact both the business layer and the presentation layer, producing a very tightly coupled application with layer interdependencies between components.

*Software Architect's Handbook* (Ingeno, "Open versus closed layers") leaves it to the architect:

> It is not necessary to make all of the layers open or closed. You may selectively choose which layers, if any, are open.

And Fowler, in *Patterns of Enterprise Application Architecture*, accepts the shortcut the first quote warns about:

> More often, however, the presentation accesses the data store directly. While this is less pure, it tends to work better in practice.

So L1 doesn't pick a side. **It enforces the repository's own list, whatever that list says.** If `web` lists `storage`, a controller may read the database. There's no "open" or "closed" switch, because the lists already say it.

The same goes for the domain layer. Evans writes, in *Domain-Driven Design*:

> Isolating the domain implementation is a prerequisite for domain-driven design.

That's `may-import = []` on the domain layer, or `["shared"]`. But the research found no line in the twelve books that says "the domain must not depend on storage", and Fowler's own layering puts the data source below the domain. Whether your domain may import your storage layer is your list's call.

**False alarms and misses:** those of "What proctor can't see", above. One more false alarm: a shared helper folder that every layer uses. The answer is a layer for it, named in each list that needs it.

**Agent words.** Message: "this file is in layer `domain`, which must not depend on layer `web`". Fix: "remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report".

## L2 `no-layer-cycle`

**The rule in one line:** layers don't import each other in a circle. Recommended level: `required`.

This is the rule for a repository that isn't ready to write its lists. Name your top-level folders as layers, give each `may-import = "any"`, and L2 still finds the circles. *Fundamentals of Software Architecture* ("Fitness Functions: Cyclic dependencies") on why it can't wait for review:

> If an architect allows a development team to rampantly import across the code base for a week until the code review, serious damage has already occurred in the code base.

**How it works.** proctor draws an arrow from layer A to layer B when any file of A depends on a file of B. An arrow is **on a cycle** when you can follow arrows from B back to A.

**Flagged:** each arrow on a cycle that leaves a layer with `may-import = "any"`, once, at the first import that makes it (first by file path, then by line). The message spells out the shortest way back, and where two are equally short, the first by layer name:

```
src/storage/orders.rs:2:5: required L2[no-layer-cycle] layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways
```

A cycle between two layers gives two findings, one for each direction. proctor can't know which direction is the mistake, so it shows you both ends.

**Why only `"any"` layers?** An arrow that leaves a layer with a list is either on the list, so someone chose it, or it's an L1 finding already. Reporting it again would put two rules on one line for one mistake. L2 reads the lists whether or not L1 is on.

**It needs the whole repository.** Every other rule here can judge one file at a time. L2 can't: whether an import closes a circle depends on every other file. § Speed says what follows from that.

**False alarm, named:** two layers that really are one. If `orders` and `pricing` can't be pulled apart, they aren't two layers. The answer is one layer with both folders in its `paths`.

**Missed, by design:** a cycle between folders inside one layer, and everything in "What proctor can't see".

**Agent words.** Message: "this import completes a cycle between layers: storage → domain → storage". Fix: "make one of these layers depend on the other, never both ways; if you can't, say so in your report".

## What "writes to" means

The event-sourcing rules aren't about imports. Their B is a database table, or a call. The repository names them:

```toml
[event-sourcing]
event-tables       = ["events"]                 # the tables that hold stored events
delete-calls       = ["deleteStream"]           # calls that remove or rewrite stored events
may-delete         = ["erasure"]                # optional: layers that may do both
read-model-tables  = ["order_summary"]          # the tables built from the events
read-model-writers = ["projections"]            # the layers that may write them
```

proctor recognises a write in two ways.

**SQL text.** proctor reads every string in the code (plain, raw, multi-line, a template or an interpolated string) and looks for a write verb followed by a listed table:

| Kind of write | Verbs |
|---|---|
| add | `INSERT INTO` |
| change | `UPDATE`, `MERGE INTO`, `REPLACE INTO` |
| remove | `DELETE FROM`, `TRUNCATE`, `TRUNCATE TABLE` |

Letter case doesn't matter. The table may have a schema in front (`app.events`) and quotes around it (`"events"`, `` `events` ``, `[events]`). It must be the whole name: `events_archive` isn't `events`. A string inside a Rust macro call, such as `sqlx::query!("DELETE FROM events …")`, is checked too: a string is still a string there.

**A named call.** A call whose function or method name is exactly a `delete-calls` entry, on any receiver: `store.deleteStream(id)`, `EventStore::deleteStream(id)`, `await store.deleteStream(id)`.

**Missed, by design, for both rules:**

- A write through an ORM or a query builder (`repository.save(order)`, `db.Events.Remove(e)`, `.update(events)`). There's no SQL text to read. Where the write side lives in its own folder, L1 can cover this instead: make that folder a layer, and let only the right layers import it.
- SQL in a `.sql` file, which proctor doesn't read.
- SQL glued together so the verb and the table are in different strings, or a table name worked out at run time.
- An `INSERT … ON CONFLICT … DO UPDATE` on an event table, which overwrites through an "add".
- A call through a method reference or a wrapper with another name.

**False alarms, named, for both:**

- **A sentence that reads like SQL**, such as a log message `"update events failed"`. The answer is an `allow`, or better words.
- **Test code that cleans up.** `DELETE FROM events` between test runs is a finding, because these two rules check every file, in a layer or not. The answer is a layer for the test code, named in `may-delete` and `read-model-writers`.
- **A method with the same name on another type.** `cache.deleteStream()` matches `deleteStream`.

## E1 `no-event-update-or-delete`

**The rule in one line:** code never changes or removes a stored event. Recommended level: `required`.

**Flagged:** in any file that isn't in a `may-delete` layer: SQL that changes or removes rows of an `event-tables` table, or a `delete-calls` call. Adding is what an event store is for, so `INSERT INTO events` is never a finding. The finding starts at the string, or at the call's name. A string gives one finding for a rule, however many listed tables it writes, and the message names the first.

**The book.** *Software Architect's Handbook* (Ingeno, "Event-sourcing"):

> Events should be immutable as they represent something that has already taken place.

> If an update or cancellation of an event is necessary, a compensating event should be created.

**The exception is real.** A law that says "erase this person's data" outranks an architecture book. `may-delete` names the layers where that code lives, so the exception is one folder that everyone can see, not a scatter of `allow` comments.

**Agent words.** Message: "this code changes or deletes a stored event in `events`". Fix: "record a new event that reverses or corrects the old one; if the events must be removed, such as to erase personal data, say so in your report".

## E2 `read-model-written-by-projections`

**The rule in one line:** only a projection writes a read model. Recommended level: `flagged`.

A **read model** is a table built from the events so that queries are fast. A **projection** is the code that builds it. If a command handler also writes the table, the table is no longer something you can throw away and rebuild from the events.

**Flagged:** in any file that isn't in a `read-model-writers` layer: SQL that adds to, changes or removes rows of a `read-model-tables` table.

**The book, and how far it goes.** Be clear about this one: the support is weak. The nearest thing in the twelve books is Kleppmann, in *Designing Data-Intensive Applications* ("Replaying old messages"):

> This aspect makes log-based messaging more like the batch processes of the last chapter, where derived data is clearly separated from input data through a repeatable transformation process.

That describes the model. It doesn't say "a command handler must never write a read model", and the research found no book in the library that does. None of the twelve is a book on event sourcing. So E2 doesn't rest on an authority. It rests on your own configuration: a repository that lists its read-model tables and names their writers has made this rule for itself, and E2 holds it to that. That's why it's recommended at `flagged`, and why it needs a second look once an event-sourcing book is in the research.

**False alarm, named:** a system that updates a read model in the same transaction as the event, on purpose, so that a user reads their own write straight away. The answer is to name that layer in `read-model-writers`, or an `allow` with the reason.

**Agent words.** Message: "this code writes the read-model table `order_summary`, which only `projections` may write". Fix: "record an event, and let a projection update the table; if the write must happen here, say so in your report".

## How a boundary finding reads

A boundary finding is a finding like any other: one rule, one place, a level, a message and a fix. The one new thing is that its words name the layers, the table or the call. So a rule's words keep their one home in its `rule.rs`, with named gaps that each finding fills.

| Format | What a reader gets |
|---|---|
| `concise` | The usual line, as in the examples above |
| `full` | The import, the string or the call's name underlined in its file, the message, a `help:` line with the fix, and `see: proctor explain <slug>` |
| `agent` | The usual block, with the rule's agent words. It never names `allow`, and it never names `.proctor/config.toml` |
| `jsonl` | The usual line with the usual fields. The layer names are in `message`. No new field |
| `sarif` | The usual result. The rule's help is its explanation |

The `agent` block for the L1 finding above:

```
L1 no-undeclared-layer-import (required) at src/domain/order.rs:3:5
fact: this file is in layer `domain`, which must not depend on layer `web`
code: use crate::web::Session;
fix: remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report
```

**The fingerprint** is made as today: the rule, the file, the enclosing function (often none, for an import) and the offending code, which is the import's path, the string or the call. L2 is the exception. Its finding sits on "the first import", which changes when someone adds an earlier one, so its fingerprint is made from the rule and the two layer names.

### `allow`

It works as it does for a pattern rule, with nothing new to learn:

```rust
// proctor: allow no-undeclared-layer-import: the health check reads the pool size, and moves in the next ticket
use crate::storage::pool::size;
```

The comment covers a finding of the named rule that starts on its line, the reason is required, a stale one is a finding, and the summary counts it. In a multi-line `use` group or a multi-line call, the comment goes on the line before the path or the string where the finding starts.

Two things to know:

- **An `allow` on an L2 finding can go stale** when someone adds an earlier import across the same two layers: the finding moves up to the new import, and the old comment is reported as covering nothing. That's noisy, and it's honest. The better answer to a cycle you mean to keep is one layer, not an `allow`.
- **The other way out is the configuration.** An agent that can't fix an L1 finding could add a layer to a `may-import` list. The agent words never suggest it, but nothing in this design stops the edit. What catches it is review: the map is one small file, and a change to it is a change to the architecture, in plain sight in the diff. A gate on edits to `.proctor/` would close the hole, and the read-first gate's `source-edit` guard can already express one.

## Speed

Two budgets, both measured by the tickets and recorded in the [pattern rules](pattern-rules.md) table.

**A hook call stays inside 50 milliseconds.** No hook runs a rule today, and this design doesn't change that. The hooks parse the file as they do now and never look inside the new tables. The ticket measures again to prove it. Passing: 50 ms. Failing: 51 ms.

**`proctor check` at most doubles.** Today it takes about 0.2 seconds on proctor's own 32 source files. With every boundary rule on, the same run takes no more than twice the time it takes with them off. Passing: 2.0 times. Failing: 2.1 times.

How the work stays small:

- **One pass collects, one pass judges.** As proctor reads each file, it notes the file's imports, its `package` or `namespace` line, and its strings and calls. Then it judges every finding from those notes. A file is read for this once, however many boundary rules are on.
- **The file list is the one `check` already has** (`git ls-files`). Finding an import's target is a lookup in that list, and nothing more is read from the disk.
- **No cache.** A cache is a second copy of the truth that can go stale. If the budget fails on a big repository, that's a design of its own.

**Each rule says how far it has to look.** L1, E1 and E2 judge one file with the map and the file list beside it. L2 needs every file. The check engine design leaves "checking as the agent works" (a hook that checks the file just edited) to a later design with a time budget per edit. When it comes, it starts from this fact: a rule that needs every file runs in `proctor check`, at commit time and in CI, and never in a per-edit hook.

## How boundary rules are tested

A pattern rule is tested with one bad file and one good file. A boundary rule can't be, because its whole meaning is in where the files are. So each boundary rule has, for each language, an **example repository**: a small folder tree under `src/rules/<slug>/examples/<language>/`, with a `config.toml` that holds its layer map and source files in several layers.

It uses the marker that pattern rules use: each line the rule must flag ends with `// proctor: expect`. The **example test** runs the rule on the tree with its `config.toml`, and fails unless the flagged lines are exactly the marked lines, in every file. An unmarked line that looks like a finding is a **near miss**.

There's one thing a boundary rule has that a pattern rule lacks. The code that reads imports and finds targets is Rust, not YAML, so mutation testing can break it and prove the tests notice.

For every boundary rule:

1. The example test passes in each of the four languages. For each form this design lists (each row of "What proctor reads", each write verb, each kind of string), a marked line uses it, so a reader that stops seeing that form fails the test.
2. `proctor check` on a copy of the example repository, with the rule `required`, reports every marked line with its layers named, and exits 1. With the marked lines removed, it reports nothing and exits 0.
3. Each row of "When the map is wrong" exits 2 and names the file and the key.
4. Each output format has a snapshot of one boundary finding. The `agent` snapshot holds no `allow` and no `.proctor`.
5. An `allow` with a reason on a marked line suppresses that finding, and the summary counts it.

Near misses that each example repository holds:

| Rule | Near misses |
|---|---|
| L1 | an import of a layer on the list; an import inside one layer; an import of a file in no layer; an import *from* a file in no layer; a library import; a file under an `except` glob; an import from a layer with `"any"`; the same words in a comment and in a string |
| L1, by language | Rust: a path with no `crate::` (missed by design, so a change that starts resolving it is noticed), and `super::` that stays inside the layer. Java: a type's own file in an allowed layer, when its package also has files in another. TypeScript: a non-relative import (missed by design), and `./order.js` that names `order.ts`. C#: a `using` of a library namespace |
| L2 | a one-way arrow between two `"any"` layers; a cycle whose every arrow leaves a layer with a list |
| E1 | `INSERT INTO events`; `SELECT … FROM events`; `DELETE FROM events_archive`; a delete in a `may-delete` layer; the SQL in a comment; a call named `deleteStreams` |
| E2 | a write in a `read-model-writers` layer; `SELECT … FROM order_summary`; a write to a table that isn't listed |

Marked lines that the examples must hold, because they're easy to get wrong: a Rust `use` group with one bad path among good ones; a Java `.*` import; a TypeScript `export … from` and an `import type`; a C# `using static`; SQL in lower case, with a schema, with quotes, and across the lines of a multi-line string; a string inside `sqlx::query!`; and for L2, a cycle through three layers.

**Packs** are tested through `proctor check`, as the check engine is:

1. Each row of the table in "The level of one rule" gives the level it says.
2. A rule whose `since` is later than `reviewed` runs `report-only`: it isn't printed, it's in the log, the exit code is 0, and the stderr note names the rule and both releases. Moving `reviewed` on makes it run at its level. (R1 with a `reviewed` older than R1 tests this today, with no new rule needed.)
3. A `[rules]` line beats the pack for that rule, also for a newer rule, also with `off`.
4. An unknown pack, an unknown level, `level = "off"`, a missing `reviewed` and a `reviewed` that isn't three numbers each exit 2 and name the key.
5. A `reviewed` later than the running proctor is accepted.
6. A configuration with `[rules]` and no `[packs]` gives the same output, byte for byte, as before this design.
7. `proctor explain core` lists the pack's rules with their recommended levels, and an unknown name lists the rules and the packs.
8. With `[packs]`, `[layers]` and `[event-sourcing]` in the file, a hook call still reads its gates, and a broken layer map doesn't break a gate.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere first. Start a pack at `level = "report-only"`, read the log for about a week (and, for the `layers` pack, the "imports point into a layer" line), then raise the level if fewer than one finding in ten is a false alarm. That's the bar the limits design set, applied to a pack.
- **In proctor's own repository.** Later than usual, and that's deliberate. Agents working on proctor are gated by the *released* proctor, and a released proctor that doesn't know `[packs]` would call the whole file broken and refuse their tool calls. So proctor's own `.proctor/config.toml` gets `[packs]` and a layer map only after a release that understands them is the one installed. Until then, the example repositories are what prove the rules, and CI runs them.

## The work

Each ticket lists the behaviours above that it must prove. Tickets 1 and 2 don't depend on each other. A ticket that adds a table to the configuration (1, 2 and 8) adds it to the one list of permitted top-level keys, so the hooks accept it from the same change.

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Packs.** Each rule gets its pack, its recommended level and its `since`. The `[packs]` table, the level of one rule, the note for a newer rule, `proctor explain <pack>` | The four rules of the limits design (#28 to #31), so each rule is touched once |
| 2 | **The layer map.** `[layers]`, and every row of "When the map is wrong" that needs no rule | none |
| 3 | **Boundary rules, and L1 in Rust.** The boundary kind, findings whose words name their layers, the Rust import reader, the "imports point into a layer" line, the example-repository test | 1, 2 |
| 4, 5, 6 | **Java, TypeScript and C# join the boundary rules.** One ticket each. Each brings its import reader and every boundary rule that exists by then | 3 |
| 7 | **L2 `no-layer-cycle`,** in every language that has joined | 3 |
| 8 | **E1 `no-event-update-or-delete`,** with `[event-sourcing]`, SQL text and named calls, in every language that has joined | 3 |
| 9 | **E2 `read-model-written-by-projections`** | 8 |
| 10 | **proctor's own repository** moves to `[packs]` and declares its layers. The ticket proposes a map from the imports as they are today, and a maintainer accepts it, because the map is a statement about proctor's architecture | a release that holds 1 to 9, installed |

Tickets 3 to 6 follow what R1 did: the first rule of a new kind starts in Rust, and each language joins in its own ticket and brings every rule of that kind with it.

No ticket needs a new dependency. Releases are compared as three numbers, and SQL is found by its words. A ticket that finds it wants a crate for either stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, Scope rule 4.** The list of what a repository configures gains "which packs are on, at which ceiling, and reviewed at which release", and "layers" becomes "the layer map: each layer's files and what it may import; and the tables and calls of the event store and the read models".
- **`docs/foundations.md`, Rule and language decisions.** Two lines. "A rule is in one pack, and never changes pack. A rule that joins a pack after a repository's `reviewed` release runs `report-only` there until the repository moves `reviewed` on." And: "The first rule of a new rule kind may start in Rust, with each other language joining in its own ticket, as R1 did."
- **`docs/foundations.md`, Docs site.** "Each rule carries a `since` field" gains "and a pack and a recommended level; `since` is what a pack's `reviewed` is compared with".
- **[The check engine](check-engine.md).** "Every rule is `off` until a repository names it" becomes "until a repository names it or switches on its pack". The list of permitted top-level keys gains `[packs]`, `[layers]` and `[event-sourcing]`. "For the implementer" gains the three new facts of a rule, the boundary kind, and a finding that fills the gaps in its rule's words.
- **[Limits, flags and sleeps](limits-flags-and-sleeps.md).** "The recommended level is advice, written in each rule's explanation" becomes "a fact that proctor holds for each rule; a pack uses it as that rule's level". "Turning the rules on" points here for packs.
- **[Pattern rules](pattern-rules.md).** In "A rule that does not run", "a rule that is `off`, or that the repository does not name" becomes "a rule that is off, by `[rules]` or because no pack that is on holds it". The size and speed table gets the rows from tickets 3 to 6.

## Not in this design

- The rules and packs in the "Out" table above.
- Reading build files: TypeScript path aliases, workspace package names, Cargo, Gradle and .NET project references. It's the biggest gap in what the import readers see, and R2 needs the same capability.
- A rule that every source file must be in a layer.
- Writes through an ORM, and SQL in `.sql` files.
- Boundary rules in a per-edit hook, and a cache of the import notes.
- A gate on edits to `.proctor/`.
- A new form or a new language for an existing rule arriving in a later release. That can add findings to a rule that's already `required`, packs or no packs, and it's as true today as it will be after this design.

## Questions for the maintainer

1. **Does a rule that joins a switched-on pack run `report-only` by itself, or stay off until someone moves `reviewed`?** It's the one place where proctor starts running something nobody named. Recommended: `report-only`. It can't fail a build or reach an agent, and it's the only way the trial happens without each repository remembering to start it. This rewrites a sentence of foundations, so it's your ruling.
2. **Is `reviewed` worth a second key on every pack line?** Without it, either an upgrade can fail a build, or a pack is frozen at the day it was switched on. Recommended: keep it.
3. **Is a glob that matches no file an error (exit 2), or a warning?** An error stops CI on the commit that deletes a layer's last file. Recommended: an error. A warning in a CI log is a typo nobody reads.
4. **Does E2 ship with weak support from the books?** Recommended: yes, at `flagged`, because it enforces a choice the repository wrote down itself, and it costs almost nothing on top of E1. The alternative is to hold it until an event-sourcing book is in the research.
5. **The slugs.** The research called these rules `closed-layers` and `no-module-cycles`. This design names them `no-undeclared-layer-import` and `no-layer-cycle`, because "closed" means something narrower in the books, and the unit here is the layer. Slugs are permanent. Recommended: the new names.
6. **The codes.** L1, L2, E1 and E2 take their letter from the pack. The R and F codes took theirs from the level a rule was meant for, which is now a fact of its own. Recommended: the pack letter for new rules, and leave R and F as they are. Codes are nicknames and can change.
7. **The `check` budget of "at most double".** It's a first number, picked before anything was measured. Recommended: accept it, and let ticket 3's measurement overrule it.
