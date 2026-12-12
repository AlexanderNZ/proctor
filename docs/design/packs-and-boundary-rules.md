# Design: packs, and rules that know your architecture (boundary rules)

Status: **proposed** 2026-12-12, revised twice the same day after two blind reviews. The second revision made the design smaller (§ What's in, and what's out). A third rule, L3, joined the `layers` pack afterwards, when *Clean Architecture* was added to the research. The maintainer has read it, accepts packs and layers, and took the recommended answer to all eleven questions. He also found a gap, which § Bootstrapping a repository now fills; that section is new and carries three questions of its own. The design adds no dependency. A change to the design is a change to this document first.

proctor's rule list is about to grow from five to dozens, and the next rules worth having can't be checked from one file. This design answers both: rules come in **packs** that a repository switches on as a group, and a new kind of rule, the **boundary rule**, reads a map of the repository's architecture from its configuration.

## The problem

**One: growth.** Today proctor has one rule built and four designed ([limits, flags and sleeps](limits-flags-and-sleeps.md)). A review of twelve books for rule candidates (2026-12-12) found 38 more that a tool can check, in nine groups. A repository turns a rule on with one line in the `[rules]` table of its `.proctor/config.toml`. At five rules that's fine. At forty, the configuration is a wall of names, and nobody can say at a glance what a repository has chosen. Every new rule also means an edit in every repository that wants it.

**Two: architecture.** Some of the best candidates aren't about the shape of a line of code. They're about where the line is:

- "The domain layer doesn't import the web layer."
- "Nothing deletes a stored event."
- "Only the code that builds a query table writes to it."

`use crate::web::Session;` is a perfectly good line. It's wrong only in a file under `src/domain/`. A pattern rule looks at one file's syntax tree and can't know which code is which. `docs/foundations.md` already lists "layers" as something a repository configures (Scope rule 4). Nobody has designed them.

An agent takes the shortest path: a web controller that calls the database, or business code that patches a query table directly because that made the test pass. The architecture document that says not to is prose. *Software Architecture: The Hard Parts* (Ford et al., "Using Fitness Functions") has the answer in one sentence:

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
core           = { level = "required", reviewed = 1 }
layers         = { level = "required", reviewed = 3 }
event-sourcing = { level = "required", reviewed = 2 }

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

[layers.projections]
paths = ["src/projections/**"]
may-import = ["domain", "storage"]

[event-sourcing]
event-tables = ["events"]
read-model-tables = ["order_summary"]
read-model-writers = ["projections"]
```

(This example repository keeps each Rust module's first file inside its folder, as `src/web/mod.rs`. § The layer map says what changes when it's `src/web.rs`.) Nobody writes that map from a blank page: `proctor layers draft` prints a first one from the code as it is (§ Bootstrapping a repository). And `proctor check` reports the code that's in the wrong place:

```
src/application/place_order.rs:41:9: flagged E2[read-model-written-by-projections] this SQL writes the read-model table `order_summary`, which only `projections` may write; fix: record an event, and let a projection update the table
src/domain/order.rs:3:5: required L1[no-undeclared-layer-import] layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`
src/domain/order.rs:5:5: required L3[no-banned-package-import] layer `domain` imports `sqlx::FromRow`, and its `banned-packages` list names `sqlx`; fix: keep `sqlx` out of this layer, and use it from a layer that may
src/web/admin.rs:88:9: required E1[no-event-update-or-delete] this SQL deletes from the event table `events`; fix: record a new event that reverses or corrects the old one
```

## The words this design uses

Words from the accepted designs, in one line each:

- **Rule, slug, code.** A rule is one check. Its **slug** is its permanent name (`no-swallowed-error`), and its **code** is a short nickname (`R1`).
- **Registry.** The one table inside proctor that lists every rule.
- **Level.** What a finding does. `required` fails the build. `flagged` is printed for a person to judge, and fails the build only when the command is run with `--strict`. `report-only` is written to a log, shown to no agent, and printed only when the command is run with `--include-report-only`. `off` means the rule doesn't run.
- **`allow`.** A comment in the code that names one rule and gives a reason, so that one finding is a visible, argued exception.
- **Fingerprint.** A finding's id, which stays the same when the code around it moves.
- **Hook and gate.** A hook is proctor run by a coding harness around each tool call. A gate is a hook's rule that refuses some tool calls until the agent has done something first.
- **SARIF.** The output format that GitHub code scanning reads.

The existing rules, by code:

| Code | Slug |
|---|---|
| R1 | `no-swallowed-error` |
| R7a | `no-endless-loop` |
| R7b | `no-call-without-timeout` |
| F2 | `no-flag-argument` |
| F7 | `no-sleep-to-wait` |

(R2, "use every result", is the rule the limits design set aside: it has to read build files, which proctor can't do yet.)

New words:

- **Pack.** A named group of rules, defined inside proctor. `core` is a pack.
- **Recommended level.** The level a rule's design argues for: `required` for R1, `flagged` for F2. Until now it was advice in the rule's explanation. This design makes it a fact that proctor holds for each rule.
- **Edition.** A pack's count of how many times it has grown. (Nothing to do with a Rust edition.) A pack starts at edition 1, and each rule added to it later makes the next edition.
- **Layer.** A named set of a repository's files: `domain`, `web`, `projections`. The books use "layer" for a tier of an architecture. Here it's any part that the repository gives a name to.
- **Layer map.** The `[layers]` table: every layer, the files in it, the layers it may import, and the packages it bans.
- **Boundary rule.** A rule of the form "code in place A must not depend on, or write to, thing B", where the repository's configuration says what A and B are.
- **Import.** The line where one file names other code: `use` in Rust, `import` in Java and TypeScript, `using` in C#.
- **Package.** What an import names when the code isn't the file's own: a Rust crate, an npm package, a Java package, a C# namespace.
- **Checked file.** A file that `proctor check` reads: one that git would commit, in a language proctor supports, that `check.exclude` doesn't skip.
- **Event, read model, projection.** In an event-sourced system, an **event** is a stored record of something that happened, and the events are the source of truth. A **read model** is a table built from the events so that queries are fast. A **projection** is the code that builds it. A **command handler** is the code that takes a request and decides which events to record.
- **ORM.** A library that maps objects to database rows, so the code calls `repository.save(order)` and never writes SQL.

## What's in, and what's out

| In | Why |
|---|---|
| The pack mechanism, and the `core` pack with R1, R7a, R7b, F2 and F7 | It solves problem one, and it changes nothing for a repository that doesn't use it |
| The boundary rule kind and the layer map | They solve problem two |
| The `layers` pack. L1 `no-undeclared-layer-import` and L2 `no-layer-cycle`, **for Rust and TypeScript**. L3 `no-banned-package-import`, for all four languages | L1 and L2 are the smallest proof of "depends on": in Rust and TypeScript an import names a file, so proctor can follow it from the list of files alone. L3 only reads the name an import is written with, so it follows nothing, and it works the same in every language |
| The `event-sourcing` pack, for all four languages: E1 `no-event-update-or-delete` and E2 `read-model-written-by-projections` | The smallest proof of "writes to". Same kind, same layer map, a different B. It reads strings and calls, which are the same job in every language |

| Out | Why, and what it costs |
|---|---|
| **L1 and L2 for Java and C#** | A Java import names a package and a C# `using` names a namespace. Neither names a file. Following one needs an index of every file's package or namespace, and brings its own false alarms: code that's in scope with no import at all, a `using` that applies to a whole project, a namespace shared with a library. That's an argued design of its own. The cost: in a repository with only Java or C# in its layers, L1 and L2 can't run, and `proctor check` stops with an error that says so (§ When the map is wrong). Such a repository gets L3 by naming it in `[rules]`, or by switching the pack on and turning L1 and L2 `off` in `[rules]`. In a mixed repository, a note says how many files the layer rules skipped. This is a new exception to "a rule covers every supported language", and it's a question for the maintainer |
| **TypeScript path aliases, and one Rust crate importing another by name** | Both are set in a build file (`tsconfig.json`, `Cargo.toml`), and proctor doesn't read build files yet. R2 is waiting for the same capability. An earlier draft had a table where a repository copied those names out by hand. It was cut: a hand-kept copy that proctor can't check is a new way to be wrong. Two costs. A TypeScript codebase that uses aliases can't put those files in layers yet, and proctor stops and says so. And in a Rust workspace with one crate per layer, which is the most common way to layer Rust, L1 and L2 check nothing *between* the crates: they pass, and a note says why (§ What proctor can't see). Cargo's manifests are what hold the line there until proctor reads them |
| **Putting a rule's new language, or new form, on trial** | A pack gives a new *rule* a trial (below). An earlier draft did the same for a rule that learns a language. It was cut, because no rule in this design learns a language after it ships. The cost is named in "A rule that arrives later" |
| `no-config-secret-in-code` | It's the top-ranked candidate, and it's a pattern rule. It needs its own argued design (a word list, placeholder values, test paths), as each rule in the limits design got. It depends on nothing here except a `core` pack to join, so it's the right first rule to arrive in a pack *after* the pack exists |
| A `ddd` pack, and `domain-layer-isolated` | A domain layer with `may-import = []` is L1 already. A second rule would be a second copy of it |
| `immutable-event-types` | It's a pattern rule that runs only on some files. The layer map gives it the files, and that's the easy part. The four-language "what is immutable" shape is a pattern design of its own |
| The `services`, `messaging`, `observability`, `api` and `containers` packs | Each needs facts this design doesn't hold yet, or a different kind of check |
| Packs that a repository defines itself | `[rules]` already lets a repository list any rules it likes |

## Packs

### What a pack is

A pack is a list of rules that belong together, built into proctor. Every rule that a repository can switch on is in exactly one pack. (The three rules about `allow` comments can't be switched, so they're in none, and they're always on, as before.) The pack is part of the rule's own entry in the registry, next to two more facts: its recommended level, and the edition at which it joined. There's no second list to drift.

| Pack | For | Needs from the repository | Rules in this design |
|---|---|---|---|
| `core` | any code in a supported language | nothing | R1, R7a, R7b, F2, F7 (all edition 1) |
| `layers` | a repository that names its layers | `[layers]` | L1 (edition 1), L2 (edition 2), L3 (edition 3) |
| `event-sourcing` | a repository that stores events and builds read models from them | `[event-sourcing]`, and `[layers]` for the layers it names | E1 (edition 1), E2 (edition 2) |

**How an edition gets its number.** The rules a pack is created with are edition 1. A ticket that adds a rule to a pack gives it the next number. A test fails unless each pack's editions run 1, 2, 3 with no gap, and each edition after the first holds exactly one rule. So the number never depends on when a release is cut, and two tickets that add a rule to the same pack at once can't both pass.

`proctor explain core` prints the pack: what it's for, what it needs, its edition, and each rule with its code, slug, recommended level and edition. For `layers` it also prints the list of folder names behind the draft's naming mark (§ Bootstrapping a repository). `proctor explain <rule>` prints the rule's pack, recommended level and edition above its explanation; for one of the three `allow` rules, that line says "always on, in no pack". Those facts come from the registry, so the explanation text stops stating the level in prose: one fact, one place. The SARIF help is the same text as `explain`, so it gains the same lines. Pack names and rule slugs never clash; a test checks it.

### Switching a pack on

```toml
[packs]
core = { level = "required", reviewed = 1 }
```

- **`level`** is `required`, `flagged` or `report-only`. It's a ceiling on what the pack does to its rules: each rule runs at the lower of the pack's level and its own recommended level. To switch a pack off, remove its line.
- **`reviewed`** is an edition: a whole number, 1 or more. It says: "we've looked at this pack as it was at edition 1".

Both keys are required. A pack name, a key or a level that proctor doesn't know is an error, like an unknown rule name today.

Why a ceiling? Because a pack's rules don't share a level. R7a is recommended at `flagged`, because a pattern can't tell a server's main loop from a bug. Forcing it to `required` because its neighbour R7b is `required` would fail builds on correct code. So `level = "required"` means "each rule at its recommended level", `level = "flagged"` means "this pack fails no build, unless you run with `--strict`", and `level = "report-only"` means "log it all".

Two things the ceiling doesn't cover. A `[rules]` line is the repository naming one rule, and it's outside the pack's say (next section). And a broken `allow` comment is always `required`, whatever the pack's level, because an exception that nobody argued must not pass.

### The level of one rule

For each rule, the first line that applies decides:

1. **`[rules]` names it.** It runs at that level, or it's `off`. A single rule's line always beats its pack, up or down.
2. **Its pack is on, and the rule's edition is later than `reviewed`.** It runs **on trial**, which means at `report-only` (next section).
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

Here's the collision. The limits design says proctor never turns a rule on by itself, and the check engine design says every rule is off until a repository names it. Both say a new rule runs `report-only` first, and the limits design sets the bar for moving it up: fewer than one false alarm in ten findings. And now a repository says "switch on `core`", and six months later proctor ships a release with a new rule in `core`.

If the new rule ran at its recommended level, an upgrade of proctor could turn a green build red with a rule nobody there has seen. If it stayed off, "switch on a pack" would mean "switch on the rules it had one day, and edit every repository again for each new one", which is problem one again.

`reviewed` is the way through. **Switching on a pack chooses the rules it holds at the edition you reviewed. A rule that joins later gets its trial, and nothing more, until you say so.**

- **Later means on trial.** A rule whose edition is later than the pack's `reviewed` runs `report-only`. That's silent to the agent, isn't printed, and can't fail a build. Its findings go to the log.
- **A rule on trial never stops the run.** If it needs configuration that the repository hasn't written (E2 arriving where only `event-tables` is set), it doesn't run, and a line of its own, after the note below, says which keys it's waiting for. The errors in "A rule that would see nothing" are for rules the repository asked for.
- **proctor says so,** on stderr, once per run, while any rule is on trial:

  ```
  proctor: core is at edition 2 and you reviewed edition 1. On trial, running report-only: no-config-secret-in-code. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 2
  ```

  With several rules on trial, the note lists them all, and names the pack's edition as the number to set.

- **A person moves it up.** A maintainer reads the findings. If fewer than one in ten is a false alarm, they set `reviewed = 2`, and the rule moves to its level under the ceiling. If the rule cries wolf, they still move `reviewed` on, and add one `[rules]` line that keeps that rule at `report-only` or `off`.

So the trial that the accepted designs ask for happens without anyone remembering to start it, and moving a rule up is still an edit that a person makes in their own repository.

**The promise, exactly.** In a repository that uses packs, an upgrade of proctor never runs a new rule above `report-only`, and never stops the run over configuration that only a rule on trial needs. Three things an upgrade can still do. None of them is new with packs, and no rule in this design does the first two:

- An existing rule can learn a new **form** (R7b learning another HTTP library), or a new **language**. Its findings arrive at the rule's level. The day a fifth language joins proctor, or L1 learns Java, that design has to say how its findings get a trial.
- A new language also makes new checked files. A map that put two of them in one layer by accident was always wrong, and "a file in two layers" counts every file for that reason (§ When the map is wrong).
- A bug fix in a rule can add or remove findings.

The same reasoning binds proctor's side:

- **A rule never changes pack or edition, is never renamed and never leaves.** Any of those would switch it on or off in repositories that didn't ask, or turn a `[rules]` line into an error. A rule that's retired keeps its slug and finds nothing.
- **A rule's recommended level never changes.** Up could fail a build, and down would weaken a check without a word. If one has to change, that's a change to this design first, and it says how repositories are told.

Two limits on mixing releases of proctor:

- **`reviewed` may be later than the pack's edition in the proctor that reads it,** because a laptop and CI can be a release apart. That proctor runs every rule it knows at its level, and prints a note: `packs.core.reviewed is 3, and this proctor's core is at edition 2`. The note is also what catches a typo.
- **Rule names may not run ahead.** On a proctor that doesn't know a rule, a `[rules]` line that names it is an error (exit 2), and an `allow` comment that names it is a `required` finding. Both are as today. So a repository names a new rule only when every proctor that checks it knows that rule.

Neither note is printed with `--format agent`: `report-only` is silent to an agent, and choosing a level is a person's call.

### R1 and the four designed rules

They become the `core` pack at edition 1, with the recommended levels their designs give.

**For a repository that lists them one by one, nothing changes.** `[rules]` works exactly as it does now. With no `[packs]` table, a rule that `[rules]` doesn't name is off. Such a repository can stay as it is for good, or swap its lines for one `core` line when it likes. If it keeps both, its `[rules]` lines win.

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
- **`banned-packages`** is optional: a list of packages that this layer's files may not import (§ L3).
- A layer's name is ASCII letters, digits, `-` and `_`. `any` is taken.

**A Rust module's first file.** In Rust, the folder `src/web/` often has its first file beside it, as `src/web.rs`, and that file is where the module's public names live. The glob `src/web/**` doesn't match it. So when a Rust file `x.rs` sits beside a folder `x/` that holds a file in a layer, and `x.rs` is in no layer, that's an error that names the file. The fix is one more glob: `paths = ["src/web.rs", "src/web/**"]`. proctor doesn't add the file to the layer by itself, because which layer it's in should be something you can read in the map.

### When the map is wrong

A wrong map is the dangerous failure, because a check that silently matches nothing looks exactly like a clean repository. The read-first gate design set the principle: a typo must never quietly switch a check off. So every one of these stops `proctor check` with exit code 2 and a message that names the file and the key. A message says what's wrong and what's missing. It never says how to switch a rule off, because an agent that runs `proctor check` reads it too.

**The map itself.** Checked whenever `[layers]` exists, whether or not a rule uses it yet. The entries about `[event-sourcing]` are checked whenever that table exists, and a layer named there is an error when there's no `[layers]` at all:

| What's wrong | Why it's an error, not a shrug |
|---|---|
| A glob that isn't valid, is absolute, holds `..`, or is empty; a layer with no `paths`; a layer named `any` | The same rule as a gate's paths |
| A `paths` glob that matches no source file | `src/damain/**` guards nothing. So does `src/web/**` a week after someone renames the folder to `src/http/`, and so does a layer of only Markdown. A **source file** here is a file git would commit in a language proctor supports, or in JavaScript, whether or not `check.exclude` skips it: every file that can be the source or the target of a finding. So a layer for `src/generated/**` is fine when that folder is excluded |
| An `except` glob that takes no file git would commit out of its layer | A typo there leaves files in a layer you meant to carve out |
| A file that falls in two layers | proctor would have to guess which rules apply. This one counts every file git would commit, checked or not. The message names the first such file and both layers. `except` is how you carve one layer out of another |
| A Rust module's first file in no layer, beside a folder that's in one | See above |
| A `may-import`, `read-model-writers` or `event-rewriters` entry that names no layer | A typo in a layer name |
| A missing `may-import` | See above |
| An unknown key in `[layers.<name>]` or `[event-sourcing]` | As everywhere else in the file |

**A rule that would see nothing.** Checked for each rule that runs because the repository asked for it. Not for a rule on trial, and not for a rule that `[rules]` turns `off`:

| What's wrong | Why |
|---|---|
| L1 or L2 runs, and `[layers]` is missing or has fewer than two layers | Nothing to check |
| L3 runs, and no layer has a `banned-packages` list | Nothing to check |
| L3 runs, and a `banned-packages` entry matches no import in any checked file of the repository, in a layer or not | A ban on something nobody imports is a typo, or a ban with nothing to guard. Only checked files count, because a file that `check.exclude` skips isn't read. Three prices. You can't ban a package before the first file uses it. The commit that removes the last import of a package must remove its entry too. And a package that the code uses only in forms L3 can't read (a derive, a name written in full, an implicit using) stops the run on a ban that's correct; there the rule would pass for ever and prove nothing, as with a table that no SQL names |
| L1 or L2 runs, and across all the layers together, not one import in a Rust or TypeScript file leads to a file | The rule is blind here. This is what a Java or C# repository gets, and a TypeScript codebase whose every import is an alias. It's one count for the whole map, not one for each layer, so a layer with only library imports is fine. Two layers that are meant never to import each other don't trip it either: an import *inside* a layer counts |
| L1 or L2 runs, and a `tsconfig*.json` with a `"paths"` key sits in the folder of a TypeScript file that's in a layer, or in a folder above it | That file's imports may use aliases that proctor can't follow, and a clean result would prove nothing. proctor looks for the key's name in the file's text and reads nothing else from it. `check.exclude` doesn't apply: a `tsconfig` isn't a source file. The way out, until proctor reads build files, is to keep every TypeScript file under that `tsconfig` out of the layers |
| E1 runs with no `event-tables` and no `event-rewrite-calls` | Nothing to check |
| E2 runs with no `read-model-writers`, or with no `read-model-tables` and no `read-model-write-calls` | Nothing to check |
| A table in `event-tables` or `read-model-tables` that no SQL in the checked files names | proctor finds writes by their SQL text (below). "Names" means the table as a whole word, in any letter case, right after a write verb, `FROM` or `JOIN`. If no SQL names it, the name is misspelt, or the code reaches the table some way proctor can't see. Either way the rule would pass for ever and prove nothing |

**What proctor can't catch here:** a misspelt call name in `event-rewrite-calls` or `read-model-write-calls`. A call nobody makes is the good state, so there's nothing to check the name against.

**A wrong map never breaks a gate.** The hooks read the same file for their gates. They accept the new tables and don't look inside them.

**An older proctor stops on the new tables,** with "unknown top-level key". That's the existing rule doing its job. Upgrade proctor on every machine and in CI before you add `[packs]`, `[layers]` or `[event-sourcing]` to a repository, or the `banned-packages` key to a layer.

## What "depends on" means

A file **depends on** a layer when one of its imports names a file in that layer. proctor works this out **lexically**: from the text of the import and the paths of the files git would commit. It runs no compiler and reads no build file. It never opens the file an import names; the path is enough. That's what keeps it fast and the same on every machine. It's also where every miss below comes from.

Each import has at most one **target**: the file it names. An import with no target (a library, or something proctor can't follow) is never an L1 or L2 finding.

| Language | What proctor reads | How it finds the target |
|---|---|---|
| Rust | Every path that starts with `crate::`, `super::`, `self::`, or the name of a module that the same file declares with `mod name;`. In a `use` line or anywhere else in the code. A `use` group (`use crate::{a, b::c}`) is one import for each path in it. A path inside a visibility marker, `pub(in crate::a)`, isn't an import | `crate` is the nearest `src/` folder above the file. `super` and `self` are worked out from where the path is written: the file's own module, plus any `mod name { … }` blocks around the path. So `use super::*` inside `mod tests { … }` is the file itself. `crate::a::b::Item` is the file of the longest leading part that is a module: `src/a/b.rs` or `src/a/b/mod.rs`, else `src/a.rs` or `src/a/mod.rs`, else the crate's first file: `src/lib.rs`, or `src/main.rs` when there's no `lib.rs`. A Rust file with no `src/` folder above it has no targets |
| TypeScript | `import … from "x"`, `import "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` when `x` is written out as a string | Only a relative `x` (`./`, `../`), resolved against the importing file's folder. The target is the first of these that exists: `x` as written, when it ends as a TypeScript or JavaScript file does (`./order.ts`, and `./order.js` is `order.js` when that file exists, even beside an `order.ts`; the TypeScript compiler may choose the other one, which only matters if a map puts the two in different layers); then `x.ts`, `x.tsx`, `x.mts`, `x.cts`, `x.d.ts`, `x/index` with one of those endings (an ending of `.js`, `.jsx`, `.mjs` or `.cjs` on `x` is read as its TypeScript twin), and then `x` with `.js`, `.jsx`, `.mjs` or `.cjs` added. A file of any other kind (a stylesheet, a JSON file) is never a target |

**`check.exclude` and files proctor doesn't read.** A file that `check.exclude` skips is never the *source* of a finding, and L2 doesn't count its imports. It can still be a *target*, because a target is found by its path. The same goes for a JavaScript file. So an import of a file under `**/generated/**`, or of a `.js` file, leads to whichever layer that path is in, or to none.

### What proctor can't see

Named once here, because they apply to both rules that follow imports, L1 and L2.

**Missed, by design:**

- **Java and C#.** L1 and L2 don't read their imports at all (§ What's in, and what's out). When L1 or L2 runs and a Java or C# file is in a layer, proctor says so on stderr (not with `--format agent`): `proctor: 212 Java and C# files are in layers; L1 and L2 don't follow their imports yet`.
- **A file in no layer.** Nothing it imports is checked.
- **Dependency injection.** A web class that asks for an `OrderStore` interface from `domain` imports only `domain`. That the object it gets at run time comes from `storage` is the point of the technique, and it isn't a finding. The file that wires the two together imports both: put it in a layer that may, or in no layer.
- **Names in strings:** a framework that finds its parts by name, or a module path built at run time.
- **Re-exports.** If `shared` re-exports something from `web`, a file that imports it from `shared` depends on `shared` as far as proctor can tell. The re-export line itself is an import, and it's checked when it's in a form the table above reads.
- **Rust paths proctor doesn't follow:** a path that starts with anything the table doesn't list, such as a name brought in by an earlier `use`; another crate's name, as `main.rs` or another crate of a workspace writes it; and a file outside `src/` (`tests/`, `examples/`, `benches/`) or in `src/bin/`, which is its own crate.
- **Rust crates as layers.** This is the big one for Rust. When each layer is its own crate, every import between layers is by a crate's name, and none is followed. L1 and L2 still check the imports inside each crate, so the run isn't blind and doesn't stop, but a `may-import` list that the code contradicts will pass. Cargo's manifests say which crate may use which, and proctor doesn't read them yet. When L1 or L2 runs and the Rust files in layers sit under more than one `src/` folder, proctor says so on stderr (not with `--format agent`): `proctor: the Rust files in layers sit under 4 src/ folders; an import from one crate to another isn't followed yet`. The note counts `src/` folders, because that's what proctor can see. A file in `src/bin/` is its own crate under the same `src/` folder, so it isn't counted, and its imports aren't followed either. L3 gives a partial answer by hand: a layer can ban a sibling crate by its name (`banned-packages = ["example_storage"]`), and the same goes for a TypeScript workspace package.
- **Rust macros.** A path inside a macro call isn't read. The limits design explains why: a macro's content reaches the syntax tree as loose tokens. A path is several tokens (`crate`, `::`, `web`), and nothing joins them. A string is one token, which is why SQL inside a macro *is* read (§ What "writes to" means).
- **TypeScript imports that aren't relative.** A path alias or a workspace package name has no target. The `tsconfig` error above catches the common cause. These slip past it: a `baseUrl` with no `paths`; a `tsconfig` that `extends` a base file kept somewhere other than a folder above; the `"imports"` map of a `package.json`; and an alias set only in a bundler's configuration.
- **Generated code that isn't committed.** An import of a file that a build step writes has no target.

**False alarms, named:**

- **An unused import** is still an import. The answer is to delete it.
- **A Rust module with no file of its own.** A module written inline in its parent (`mod a { … }`), moved with `#[path]`, or pulled in with `include!`, is read as its parent's file, down to the crate's first file. If the parent is in another layer, or in none, that's a finding the code doesn't deserve. The answer is an `allow`.

**The count.** When L1 or L2 runs, `proctor check` prints one line on stderr (not with `--format agent`):

```
proctor: 412 imports: 96 to another layer, 181 inside one layer, 4 to no layer, 131 not followed
```

"Not followed" is libraries plus everything in the list above, and proctor can't tell the two apart. The line isn't the guard; the errors in "A rule that would see nothing" are. It's there for the week you spend reading a new pack's findings: if "not followed" is most of the total and you don't use many libraries, something in the list above is hiding your imports.

## L1 `no-undeclared-layer-import`

**The rule in one line:** a layer imports only the layers its `may-import` list names. Recommended level: `required`. Languages: Rust and TypeScript.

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

That's `may-import = []` on the domain layer, or `["shared"]`. Whether your domain may import your storage layer is where the books part. Martin says no (his line on entities is under L3), and Fowler's own layering puts the data source below the domain. It's your list's call.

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

**The rule in one line:** layers don't import each other in a circle. Recommended level: `required`. Languages: Rust and TypeScript.

Martin states the rule flat, in *Clean Architecture* ("Eliminating Dependency Cycles"):

> There can be no cycles. If there are cycles in the dependency structure, then the “morning after syndrome” cannot be avoided.

It's also the rule for a repository that isn't ready to write its lists. Name your folders as layers, give each `may-import = "any"`, and L2 still finds the circles. *Fundamentals of Software Architecture* ("Fitness Functions: Cyclic dependencies") on why it can't wait for review:

> If an architect allows a development team to rampantly import across the code base for a week until the code review, serious damage has already occurred in the code base.

**How it works.** proctor draws an arrow from layer A to layer B when an import in a checked file of A has its target in B. An arrow is **on a cycle** when you can follow arrows from B back to A.

**Flagged:** each arrow on a cycle, once, at the first import that makes it (first by file path, then by line). The message spells out the shortest way back, and where two are equally short, the first by layer name:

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

## What "writes to" means

The event-sourcing rules aren't about imports. Their B is a database table, or a call. They read strings and calls, so they run in all four languages. The repository names the tables and calls:

```toml
[event-sourcing]
event-tables           = ["events"]              # the tables that hold stored events
event-rewrite-calls    = ["deleteStream"]        # calls that change or remove stored events
event-rewriters        = ["erasure"]             # optional: layers that may do either
read-model-tables      = ["order_summary"]       # the tables built from the events
read-model-write-calls = ["upsertOrderSummary"]  # calls that write a read model
read-model-writers     = ["projections"]         # the layers that may write them
```

The layers named here are layers of the map, and a file of any language can be in one.

proctor recognises a write in two ways.

**SQL text.** proctor reads every string in the code (plain, raw, multi-line, a template or an interpolated string) and looks for a write verb followed by a listed table:

| Kind of write | Verbs |
|---|---|
| add | `INSERT INTO`, `INSERT IGNORE INTO`, `INSERT OR IGNORE INTO` |
| change | `UPDATE`, `MERGE INTO`, `REPLACE INTO`, `INSERT OR REPLACE INTO` |
| remove | `DELETE FROM`, `TRUNCATE`, `TRUNCATE TABLE`, `DROP TABLE`, `DROP TABLE IF EXISTS` |

- Letter case doesn't matter, in the verb or the table.
- The table may have quotes around it (`"events"`, `` `events` ``, `[events]`) and a schema in front. In a dotted name the table is the last part: `app.events` is `events`, and `events.snapshots` is `snapshots`.
- It must be the whole name: `events_archive` isn't `events`.
- A string inside a Rust macro call, such as `sqlx::query!("DELETE FROM events …")`, is checked too.

**A named call.** A call whose function or method name is exactly a listed name, whatever it's called on:

| Language | Counts |
|---|---|
| Rust | `x.name(..)`, `Type::name(..)`, `name(..)`, and each with `::<T>` |
| Java | `x.name(..)`, `Type.name(..)`, `name(..)`, and `x.<T>name(..)` |
| TypeScript | `x.name(..)`, `x?.name(..)`, `name(..)`, and each with `<T>` |
| C# | `x.Name(..)`, `x?.Name(..)`, `Name(..)`, and each with `<T>` |

A call after `await` counts. These don't: the declaration of a method with that name; the method passed as a value and not called (`store::deleteStream`, `store.deleteStream`); a name looked up by a string (`x["deleteStream"]()`); and, in Rust, a call inside a macro.

**Missed, by design, for both rules:**

- **A write through an ORM or a query builder with a general name** (`repository.save(order)`, `db.Events.Remove(e)`, `.update(events)`). There's no SQL text, and `save` in a call list would match half the codebase. A read-model store with its own method names (`upsertOrderSummary`) is what the call lists are for. In Rust and TypeScript, where the write code lives in its own folder, L1 covers the rest: make that folder a layer, and let only the right layers import it.
- **SQL in a `.sql` file,** which proctor doesn't read.
- **SQL that isn't spelt as the table says.** A word between the verb and the table: `UPDATE ONLY events`, `DELETE FROM ONLY events`, `UPDATE OR IGNORE events`. A dropped keyword: `DELETE events WHERE …` and `MERGE events …`, which SQL Server allows. An alias after the verb: `UPDATE e SET … FROM events e`. Other statements that write: `SELECT … INTO order_summary`, `COPY events FROM …`, `ALTER TABLE events …`. And a query language that names a class, not a table.
- **SQL glued together** so the verb and the table are in different strings, or a table name worked out at run time.
- **An `INSERT … ON CONFLICT … DO UPDATE`** on an event table, which overwrites through an "add".
- **A call through a wrapper** with another name.
- **The positive half.** These rules stop code writing where it mustn't. Neither checks that a command handler *does* record an event.

**False alarms, named, for both:**

- **A sentence that reads like SQL,** such as a log message `"update events failed"`. The answer is an `allow`, or better words.
- **Test code.** `DELETE FROM events` between test runs, or an `INSERT INTO order_summary` that sets a test up, is a finding, because these two rules check every checked file, in a layer or not. The answer is a layer for the test code, named in `event-rewriters` and `read-model-writers`, with `may-import = "any"`. A Rust test module inside a source file (`#[cfg(test)] mod tests`) can't be put in a layer, because a layer is a set of files. The answer there is an `allow`, or a test under `tests/`.
- **A method with the same name on another type.** `cache.deleteStream()` matches `deleteStream`.

## E1 `no-event-update-or-delete`

**The rule in one line:** code never changes or removes a stored event. Recommended level: `required`. Languages: all four.

**Flagged:** in any checked file that isn't in an `event-rewriters` layer: SQL that changes or removes rows of an `event-tables` table, or an `event-rewrite-calls` call. Adding is what an event store is for, so `INSERT INTO events` is never a finding. The finding starts at the string, or at the call's name. A string gives one finding for a rule, however many listed tables it writes, and the message names the first. For a call, the message is "this call changes or removes stored events: `deleteStream`", with the same fix. A call has that one text, for a person and for an agent.

**The book.** *Software Architect's Handbook* (Ingeno, "Event-sourcing") gives the rule:

> If an update or cancellation of an event is necessary, a compensating event should be created.

The same section gives the reason, in a line the research files under the event *types*:

> Events should be immutable as they represent something that has already taken place.

**The exception is real.** A law that says "erase this person's data" outranks an architecture book. `event-rewriters` names the layers where that code lives, so the exception is one folder that everyone can see, not a scatter of `allow` comments.

**Agent words.** Message: "this code changes or deletes a stored event in `events`", or for a call, the one text above. Fix: "record a new event that reverses or corrects the old one; if the events must be removed, such as to erase personal data, say so in your report".

## E2 `read-model-written-by-projections`

**The rule in one line:** only a projection writes a read model. Recommended level: `flagged`. Languages: all four.

If a command handler also writes the read model, the table is no longer something you can throw away and rebuild from the events.

**Flagged:** in any checked file that isn't in a `read-model-writers` layer: SQL that adds to, changes or removes rows of a `read-model-tables` table, or a `read-model-write-calls` call.

**The book, and how far it goes.** Be clear about this one: the support is weak. The nearest thing in the research is Kleppmann, in *Designing Data-Intensive Applications* ("Replaying old messages"):

> This aspect makes log-based messaging more like the batch processes of the last chapter, where derived data is clearly separated from input data through a repeatable transformation process.

That describes the model. It doesn't say "a command handler must never write a read model", and the research found no book in the library that does. No book on event sourcing is in the research. So E2 doesn't rest on an authority. It rests on your own configuration: a repository that lists its read-model tables and names their writers has made this rule for itself, and E2 holds it to that. That's why it's recommended at `flagged`, and why it needs a second look once an event-sourcing book is in the research.

**False alarm, named:** a system that updates a read model in the same transaction as the event, on purpose, so that a user reads their own write straight away. The answer is to name that layer in `read-model-writers`, or an `allow` with the reason.

**The words.** When several layers may write, the message lists them all, in the order of the configuration: "which only `projections` and `replay` may write". For a call, the message is "this call writes a read model, which only `projections` may do: `upsertOrderSummary`", with the same fix.

**Agent words.** Message: "this code writes the read-model table `order_summary`, which only `projections` may write", or for a call, the message above. Fix: "record an event, and let a projection update the table; if the write must happen here, say so in your report".

## How a boundary finding reads

A boundary finding is a finding like any other: one rule, one place, a level, a message and a fix. The one new thing is that its words name the layers, the file, the table or the call. So a rule's words keep their one home in its `rule.rs`, with named gaps that each finding fills.

| Format | What a reader gets |
|---|---|
| `concise` | The usual line, as in the examples above |
| `full` | The import, the string or the call's name underlined in its file, the message, a `help:` line with the fix, and `see: proctor explain <slug>` |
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

**The fingerprint** is made as the check engine design says: the rule, the file, the enclosing function (often none, for an import) and the offending code, which is the import's path, the string or the call. L2 is the exception. Its finding sits on "the first import", which changes file and line when someone adds an earlier one. So its fingerprint is made from the rule and the two layer names of the arrow, and nothing else: no file, no function, no code.

### `allow`

It works as it does for a pattern rule, with nothing new to learn:

```rust
// proctor: allow no-undeclared-layer-import: the health check reads the pool size, and moves in the next ticket
use crate::storage::pool::size;
```

The comment covers a finding of the named rule that starts on its line, the reason is required, a stale one is a finding, and the summary counts it. In a multi-line `use` group or a multi-line call, the comment goes on the line before the path or the string where the finding starts.

One limit, which is the existing rule and not a new one. A comment alone on its line covers only the next line, so two findings of two rules on one line (L1 and L2 on one import, E1 and E2 on one string) take one comment on the line before and one at the end of the line. A line that ends inside a multi-line string can't take the second. There, only one of the two findings can be allowed, and the other has to be fixed.

Two things to know:

- **An `allow` on an L2 finding can go stale** when someone adds an earlier import across the same two layers: the finding moves up to the new import, and the old comment is reported as covering nothing. That's noisy, and it's honest. The better answer to a cycle you mean to keep is one layer, not an `allow`.
- **The other way out is the configuration.** An agent that can't fix an L1 finding could add a layer to a `may-import` list, or a folder to a layer. The agent words never suggest it, and the error messages never say how to switch a rule off, but nothing in this design stops the edit. What catches it is review: the map is one small file, and a change to it is a change to the architecture, in plain sight in the diff. proctor has no gate today that refuses an edit outright. The read-first gate only makes an agent read before it edits. A gate that keeps agents out of `.proctor/` is a design of its own.

## Speed

Two budgets. Each ticket that adds a boundary rule measures both and adds a row to the table below.

**A hook call stays inside 50 milliseconds.** No hook runs a rule today, and this design doesn't change that. The hooks parse the file as they do now and never look inside the new tables. It's measured as the pattern rules design measures it. Passing: 50 ms. Failing: 51 ms.

**`proctor check` at most doubles.** proctor's own repository is too small to measure this on: three runs of its 32 files took between 0.16 and 0.36 seconds, so the noise is bigger than any limit. The first boundary ticket adds a script that writes a **benchmark repository**: 2,000 source files, 500 in each language, in eight layers, each file with ten imports and two SQL strings. The measure is two runs of `hyperfine` (the command-line timing tool the pattern rules design uses), with `-N --warmup 3 --runs 20`, mean against mean. Both runs have the same files and the same `[layers]` and `[event-sourcing]` tables. One has every pack on. The other has only `core` on. Passing: 2.0 times. Failing: 2.1 times.

| Ticket | Hook call | `check`, `core` only | `check`, every pack | Ratio |
|---|---|---|---|---|
| (first row: ticket 3) | | | | |

How the work stays small:

- **One pass collects, one pass judges.** As proctor reads each checked file, it notes the file's imports, and its strings and calls. Then it judges every finding from those notes. A file is read for this once, however many boundary rules run. The work grows in step with the number of files.
- **The file list is the one `check` already has** (`git ls-files`). Finding a target is a lookup in that list. Nothing is read from the disk that `check` doesn't already read, apart from the search for `"paths"` in a `tsconfig*.json`.
- **No cache.** A cache is a second copy of the truth that can go stale. If the budget fails on a big repository, that's a design of its own.

**Each rule says how far it has to look.** L1, L3, E1 and E2 judge one file with the map and the file list beside it. L2 needs every file. Two things follow:

- The check engine design leaves "checking as the agent works" (a hook that checks the file just edited) to a later design with a time budget per edit. When it comes, it starts from this fact: a rule that needs every file runs in `proctor check`, at commit time and in CI, and never in a per-edit hook.
- `proctor check` doesn't take `PATH` arguments yet. The slice that adds them must keep this: with paths given, proctor still collects its notes from every checked file and checks the whole map, and prints only the findings in the named paths.

## How boundary rules are tested

A pattern rule is tested with one bad file and one good file. A boundary rule can't be, because its whole meaning is in where the files are. So each boundary rule has, for each language it covers, an **example repository**: a small folder tree under `src/rules/<slug>/examples/<language>/`, with a `config.toml` that holds its layer map and source files in several layers. A boundary rule's folder has no YAML: the code that finds its findings is Rust. TypeScript has one tree, which holds `.ts` and `.tsx` files: imports, strings and calls are written the same way in both.

**The marker has two forms.** Pattern rules mark a line by ending it with `// proctor: expect`. That can't be written where a finding starts on a line that ends inside a multi-line string. So a comment alone on its line, `// proctor: expect-next`, marks the next line that isn't a comment. An `allow` comment can sit between the two. Both forms work for every rule.

The **example test** runs the rule on the tree with its `config.toml`, and fails unless the flagged lines are exactly the marked lines, in every file. An unmarked line that looks like a finding is a **near miss**.

There's one thing a boundary rule has that a pattern rule lacks. Mutation testing changes proctor's Rust code and checks that a test notices. It can't change a pattern's YAML, but the code that reads imports and finds targets is Rust, so here it can prove the tests bite.

For every boundary rule:

1. The example test passes in each language the rule covers. For each form this design lists (each form in "What proctor reads", each write verb, each kind of string, each call form), a marked line uses it, so a reader that stops seeing that form fails the test.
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
| E1 | `INSERT INTO events`; `SELECT … FROM events`; `DELETE FROM events_archive`; `DELETE FROM events.snapshots`; a delete in an `event-rewriters` layer; the SQL in a comment; a call named `deleteStreams`; a method declared with the name `deleteStream`; `store.deleteStream` passed as a value |
| E2 | a write in a `read-model-writers` layer; `SELECT … FROM order_summary`; a write to a table that isn't listed |

Marked lines that the examples must hold, because they're easy to get wrong:

- **L1, both languages:** an import of a file in no layer; an import of a file that `check.exclude` skips and that is in no layer.
- **L1, Rust:** a type imported from a module's first file (`src/web.rs`, with `use crate::web::Session`); a `use` group with one bad path among good ones; `pub use web::Session;` in a file that declares `mod web;`; `crate::Error` where `src/lib.rs` is in no layer.
- **L1, TypeScript:** `import "./x"`; an `export … from`; an `import type`; a target that is `x/index.mts`; an import of a `.js` file in no layer.
- **L2:** a cycle through three layers; a cycle whose every arrow is on a `may-import` list; a cycle with L1 off.
- **L3, each of the four languages:** the entry's own name, and a name under it. And a Java `.*` import and `import static`; a C# `using static`, an alias and a `global using`; a TypeScript `import type` and a `require("x/sub")`; a Rust path in the code with no `use` (`sqlx::query(..)`), one path in a `use` group, an attribute (`#[tokio::main]`), a macro's own path (`sqlx::query!(..)`), `::sqlx::query(..)`, and `extern crate sqlx;`.
- **E1 and E2, each of the four languages:** SQL in lower case, with a schema, with quotes, and across the lines of a multi-line string (marked with `expect-next`); a call with `<T>`. And a string inside `sqlx::query!` in Rust, and `x?.deleteStream()` in TypeScript and C#.

**Packs** are tested through `proctor check`, as the check engine is:

1. Each row of the table in "The level of one rule" gives the level it says.
2. A rule whose edition is later than `reviewed` runs `report-only`: it isn't printed, it's in the log, the exit code is 0, and the stderr note names the rule, both editions and `--include-report-only`. Moving `reviewed` on makes it run at its level. (L2, with `layers` reviewed at 1, is the subject.)
3. A rule on trial that lacks its configuration doesn't run, and the run isn't an error. proctor prints one more stderr line for each such rule, after the trial note and apart from it, and not with `--format agent`. It names every key the rule lacks: `proctor: event-sourcing: read-model-written-by-projections is on trial and isn't running yet; it needs event-sourcing.read-model-writers, and event-sourcing.read-model-tables or event-sourcing.read-model-write-calls`. (E2, with `event-sourcing` reviewed at 1 and only `event-tables` set.) For L3 on trial where no layer has a list, the line ends: `it needs banned-packages in at least one layer`.
4. A `[rules]` line beats the pack for that rule, also for a rule on trial, also with `off`. A pack that's on with every one of its rules `off` needs no table.
5. An unknown pack, an unknown level, `level = "off"`, a missing `reviewed` and a `reviewed` that isn't a whole number of 1 or more each exit 2 and name the key.
6. A `reviewed` later than the pack's edition is accepted, with its note.
7. With `--format agent`, the two pack notes, the import count line, the Java and C# line, the Rust crates line and the "waiting" lines of test 3 aren't printed.
8. A configuration with `[rules]` and no `[packs]` gives the same output, byte for byte, as before this design, in every format. The one exception is the rule help inside `sarif`, which gains the pack line.
9. `proctor explain core` lists the pack's rules with their recommended levels and editions, `proctor explain allow-needs-reason` says "always on, in no pack", and an unknown name lists the rules and the packs.
10. Each pack's editions run from 1 with no gap, and each edition after the first holds one rule.
11. With `[packs]`, `[layers]` and `[event-sourcing]` in the file, a hook call still reads its gates, and a broken layer map doesn't break a gate.

## Bootstrapping a repository

Everything above assumes the repository already has its map. Where does `paths = ["src/projections/**"]` come from? If a person writes the map from memory, it'll be wrong the way memory is wrong. If an agent guesses it, the map is the agent's opinion of the architecture, and every finding after that is an argument with a guess.

So proctor writes the first draft from the one thing nobody has to guess: the code as it is today. Two commands do it. Both read, and neither writes a file. Both work before a repository has a `.proctor/` folder, and both give the same output, byte for byte, for the same repository. Outside a git repository, or with a `.proctor/config.toml` that isn't valid TOML or has a bad `check.exclude`, each stops with exit code 2 and the error `proctor check` gives. A wrong `[layers]` table doesn't stop them: neither command reads it. (All they take from the configuration is `check.exclude`, and for `proctor packs` the `[packs]` and `[rules]` tables.)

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

**The promise, exactly.** Saved as the repository's `[layers]` table, a draft of two or more layers gives no error from "The map itself", and no L1 finding, because every import that exists is on a list. L2 still reports today's cycles, and they're exactly the arrows the draft marks. Three cases stop `proctor check` anyway, and all are in "A rule that would see nothing", doing their job: a draft with no layer, a draft with one, and a repository where proctor can follow no import at all. And there's one limit on "no L1 finding": a file in the draft that imports, by a relative path, a TypeScript file the draft left out (below) imports a file in no layer, and L1 says so.

**What becomes a layer.** The draft covers Rust and TypeScript files, because those are the imports proctor can follow.

- Each file has one **source root**: the nearest folder named `src` above it, or the top of the repository when there's none. A file counts only for its own root. So with `src/` and `tests/`, the files under `src/` belong to the root `src`, the files under `tests/` belong to the top, and `src` itself is never a layer of the top.
- **A folder layer.** For each root, each folder directly under it that holds a file of that root, at any depth, is one layer, named after the folder. Its `paths` is `<folder>/**`, plus, in Rust, the module's first file beside the folder (`src/web.rs`). The files that count are checked Rust and TypeScript files, and any file one of them imports (a JavaScript file, or one that `check.exclude` skips), so that no import in the draft leads outside the map.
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

(That's its shape on 2026-12-12; the file count will move.) It's honest about what it finds: most of proctor sits flat in `src/`, so most of its structure is inside `root`, and the draft says so on its fourth line. `tests` lists nothing, because a test file imports the library by its crate name, which proctor doesn't follow. Ticket 10 starts from here.

**The lines at the top.** The first three are fixed, and the first holds the number of layers. After them come the `# review:` lines whose condition holds, in this order:

| Line | When |
|---|---|
| `# review: no Rust or TypeScript files, so there is nothing to draft.` | There are none. No table follows |
| `# review: one layer only. A map needs two, and proctor doesn't invent folders.` | The draft has exactly one layer |
| `# review: N files sit directly in <root>/ and are one layer, <name>.` | Once for each `root` layer, in the byte order of its name. For the top of the repository, `<root>/` reads `the top of the repository`. With one file, it reads `1 file sits` |
| `# review: N Java and C# files aren't in this draft. Their layers are written by hand.` | The repository has checked Java or C# files |
| `# review: <path> sets "paths", so the N TypeScript files under <folder>/ aren't in this draft. proctor can't follow path aliases yet.` | Once for each such `tsconfig*.json`, in the byte order of its path. `<folder>/` is the folder that holds it, and reads `the top of the repository` when that's where it is |

**Java and C#** aren't drafted because their folder that means something is several levels down a package path (`src/main/java/com/example/orders/domain`), and picking the level would be a guess.

**TypeScript under a `tsconfig` with `"paths"`** is left out for the reason "A rule that would see nothing" gives: with those files in a layer, `proctor check` stops. So such a file makes no folder a layer. Where a drafted folder holds some of them beside files that do count, the layer gets one `except` glob for each TypeScript ending that's present there, in byte order: `<folder>/**/*.ts`, `<folder>/**/*.tsx`, and so on. A TypeScript repository whose one `tsconfig.json` sets `"paths"` therefore gets the first three lines, that review line, and no table.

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

### `proctor packs`

It lists every pack, in the order of the table in "What a pack is", with what the pack needs, whether it's on here, and what proctor can see in this repository that bears on it:

```
core (edition 1): any code in a supported language
  needs: nothing
  here: on, level required, reviewed 1
  found: nothing to set up

layers (edition 3): a repository that names its layers
  needs: [layers]
  here: on, level required, reviewed 2; on trial: no-banned-package-import
  found: 143 Rust and TypeScript files; a draft has 5 layers; 2 arrows on a cycle today. See `proctor layers draft`

event-sourcing (edition 2): a repository that stores events and builds read models from them
  needs: [event-sourcing], and [layers] for the layers it names
  here: off
  found: SQL in strings writes 3 tables: events (12 add, 0 change, 1 remove), order_summary (4 add, 6 change, 0 remove), sessions (2 add, 0 change, 2 remove)

A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.
```

- **`here`** is `off`, or the level and `reviewed` from `[packs]`, then `; on trial:` and the slugs of its rules on trial, when there are any. When `[rules]` names rules of a pack, they follow as `; named in [rules]: no-swallowed-error (required)`, so a pack that's `off` with one of its rules running doesn't read as nothing.
- **`found`** is a fixed line for each pack. A pack that needs nothing says `nothing to set up`. A pack that needs something, where proctor sees nothing that bears on it, says `nothing found`. For `layers`: the number of files the draft covers, its number of layers and its number of arrows on a cycle.
- **For `event-sourcing`:** each table that SQL in the checked files writes, in the byte order of its name, with the number of strings that add to it, change it and remove from it. At most twenty, then `and N more`. With no list of tables to look for, proctor takes the name from the SQL: the longest verb of the table in "What \"writes to\" means" that fits, then the next word, read as that section reads a table (quotes off, the last part of a dotted name). A word that isn't letters, digits and `_` isn't a name, so `INSERT INTO ${table}` and a verb at the end of a string count for nothing. Names are compared and printed in lower case. A string counts once for each table and kind of write, as E1 counts a string once.
- **It sorts nothing for you.** A table that's only ever added to looks like an event table, and proctor doesn't say so. Which tables are events and which are read models is the person's call. The list gives the candidates for the two table keys of `[event-sourcing]`, and no more: the call lists, and the layers that may write, are written by hand. It doesn't say where each write sits, because the only folders proctor could name are the draft's, and those exist for Rust and TypeScript alone.
- **Its false alarms are the SQL reader's.** A sentence that reads like SQL shows up as a table called `the`.

### How we'll know it works

1. Each command, run twice on one repository, prints the same bytes, and neither creates or changes a file. A repository with no `.proctor/` folder still has none. Outside a git repository, each exits 2.
2. The draft is valid TOML. Saved as a repository's `[layers]`, with the `layers` pack on, a draft of two or more layers gives no configuration error and no L1 finding, and its L2 findings are exactly the arrows it marked as on a cycle.
3. Deleting one line from a `may-import` list in the draft makes each import behind that line an L1 finding.
4. The draft of the example tree matches its snapshot: the three fixed lines, then its review lines in the table's order, then the layers in byte order, one entry to a line.
5. A Rust module's first file is in its layer's `paths`. Files directly in `src/` are in `root`, with those first files under `except`.
6. A tree laid out as proctor is (`src/` with files and two folders, and `tests/`) gives the four layers of the worked case, none named `src`, and saved as the map it passes test 2.
7. Two roots with a folder of the same name give labelled names. A folder named `root` beside a `root` layer gives `root-2`. A folder named `any` gives `any-folder`. A source root inside a layer's folder is under that layer's `except`. A top-level TypeScript file beside `packages/orders/src/` gives a `root` layer with `paths = ["*"]` and no layer named `packages`.
8. Each line of "The lines at the top" appears when its condition holds, with its exact words, and not otherwise. One folder, and no folder, each give one layer. Each of these exits 0.
9. A TypeScript file under a `tsconfig*.json` with `"paths"` is in no drafted layer, also where its folder is one, and the draft saved as the map passes test 2. A relative import of such a file from a drafted one is the one L1 finding the saved draft can give.
10. The naming mark appears for each pair on the fixed list, in any letter case, and for no other pair. An arrow with both marks has both, joined by `; `. A marked arrow is still in its list.
11. `proctor packs` prints the packs in order, with `here` right for a pack that's off, on, on with a rule on trial, and off with a rule named in `[rules]`, and with the `found` line of each pack. Its snapshot follows the registry as it is when the ticket lands. It prints the same with and without a `.proctor/` folder, apart from `here`.
12. The `found` line for `event-sourcing` reads `TRUNCATE TABLE events` as `events`, and `DROP TABLE IF EXISTS x` as `x`; counts `Events` and `events` as one table; counts nothing for `INSERT INTO ${t}`; and counts a string with two `UPDATE events` once.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere first. Run `proctor packs` to see what applies, and `proctor layers draft` for a first map. Edit the map until it says what you mean, and get it past its errors: a wrong map stops the run at every level, `report-only` included, because a map has to be right before any finding means anything. Then start the pack at `level = "report-only"`, read the findings for about a week (and, for the `layers` pack, the import count line), and raise the level if fewer than one finding in ten is a false alarm. That's the bar the limits design set, applied to a pack.
- **In proctor's own repository.** Later than usual, and that's deliberate. The accepted designs say proctor turns each rule on in its own repository in the ticket that adds it. But agents working on proctor are gated by the *released* proctor, and a released proctor that doesn't know `[packs]` or `[layers]` would call the whole file broken and refuse their tool calls. So proctor's own `.proctor/config.toml` gets the new tables only after a release that understands them is the one installed. Until then, the example repositories are what prove the rules, and CI runs them.

## The work

Each ticket lists the behaviours above that it must prove. Tickets 1 and 2 don't depend on each other. A ticket that adds a table to the configuration (1, 2 and 6) adds it to the one list of permitted top-level keys, so the hooks accept it from the same change.

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Packs.** Each rule gets its pack, its recommended level and its edition. The `[packs]` table, the level of one rule, the two notes, `proctor explain <pack>` | The four rules of the limits design (#28 to #31), so each rule is touched once |
| 2 | **The layer map.** `[layers]`, and every row of "The map itself" that needs no other table. The entries about `[event-sourcing]` belong to ticket 6 | none |
| 3 | **Boundary rules, and L1 in Rust and TypeScript,** in one ticket, so the rule ships whole. The boundary kind, findings whose words name their layers, the two import readers, the rows of "A rule that would see nothing" for L1, the import count line, the two stderr lines about Java and C# files and about Rust crates, the example-repository test with both marker forms, the benchmark repository | 1, 2 |
| 4 | **L2 `no-layer-cycle`,** in Rust and TypeScript | 3 |
| 5 | **L3 `no-banned-package-import`,** in all four languages, with `banned-packages` and its two error rows | 3 and 4. It's edition 3, and the editions test needs edition 2 to exist |
| 6 | **E1 `no-event-update-or-delete`,** in all four languages. The whole `[event-sourcing]` table is read and checked here, E2's keys included, so the file in "Before and after" is valid from this ticket on. SQL text and named calls | 3 |
| 7 | **E2 `read-model-written-by-projections`,** in all four languages | 6 |
| 8 | **`proctor layers draft`.** The draft, its two marks, the review lines at its top, and the fixed list of names in `proctor explain layers` | 3 and 4 |
| 9 | **`proctor packs`.** The list, `here`, and the `found` line of each pack. The `layers` line uses ticket 8's code for roots and layers | 1, 4, 6 and 8 |
| 10 | **proctor's own repository** moves to `[packs]` and declares its layers. The ticket starts from `proctor layers draft` on proctor itself, and a maintainer edits and accepts the map, because the map is a statement about proctor's architecture | a release that holds 1 to 9, installed |

No rule in this design gains a language after the ticket that adds it.

No ticket needs a new dependency, and none touches the release flow. SQL is found by its words. A ticket that finds it wants a crate stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, the entry-point table.** `explain <rule>` becomes `explain <rule or pack>`, and the same row gains `packs` and `layers draft`: human text, read-only, for the maintainers of the repository that uses proctor.
- **`docs/foundations.md`, Scope rule 3.** After `proctor init`: "`proctor packs` and `proctor layers draft` show what a repository could switch on and print a first layer map. Neither writes."
- **`docs/foundations.md`, Scope rule 4.** The list of what a repository configures gains "which packs are on, at which ceiling, and reviewed at which edition", and "layers" becomes "the layer map: each layer's files, what it may import and which packages it bans; and the tables and calls of the event store and the read models".
- **`docs/foundations.md`, Rule and language decisions.** Three lines. "A rule is in one pack, and never changes pack, edition, name or recommended level. A rule that joins a pack after the edition a repository reviewed runs `report-only` there until the repository moves `reviewed` on." And a second dated exception to "a rule ticket covers every supported language": "L1 and L2 cover Rust and TypeScript, where an import names a file. Java and C# wait for a design of their own (packs and boundary rules)." And: "proctor's own configuration can use a new configuration table only after a release that knows the table is installed."
- **`docs/foundations.md`, Docs site: no edit.** "Each rule carries a `since` field" stays as it is. `since` is the release a rule first shipped in, for the documentation. An edition is a different fact, and the two don't replace each other.
- **[The check engine](check-engine.md).**
  - "Every rule is `off` until a repository names it" becomes "until a repository names it or switches on its pack; a rule that joins a pack later runs `report-only` until the repository has reviewed it".
  - The list of permitted top-level keys gains `[packs]`, `[layers]` and `[event-sourcing]`.
  - § Explaining a rule gains the pack form (for `layers`, with the draft's list of names), and the facts printed above a rule's explanation.
  - § Proctor checks proctor gains the exception from "Turning it on" above.
  - § The fingerprint gains L2's: the rule and the two layer names.
  - "For the implementer" gains the three new facts of a rule, the boundary kind, and a finding that fills the gaps in its rule's words.
- **[Limits, flags and sleeps](limits-flags-and-sleeps.md).**
  - "The recommended level is advice, written in each rule's explanation" becomes "a fact that proctor holds for each rule; a pack uses it as that rule's level".
  - In "Turning the rules on", "proctor never turns a rule on by itself" becomes "proctor never runs a rule above `report-only` by itself; in a pack that's switched on, a rule that joins later runs `report-only` until the repository has reviewed it (packs and boundary rules)".
  - The line about proctor's own repository gains the same exception as the check engine's.
- **[Pattern rules](pattern-rules.md).**
  - § Languages gains the L1 and L2 exception, beside R7b's.
  - § What a rule is made of gains the boundary rule's folder (no YAML, an example tree for each language) and the second marker form, `// proctor: expect-next`.
  - In "A rule that does not run", "a rule that is `off`, or that the repository does not name" becomes "a rule that is off, by `[rules]` or because no pack that is on holds it".

## Not in this design

- The rules, packs and languages in the "Out" table above.
- Reading build files. Until then, TypeScript aliases and crate-to-crate imports aren't followed.
- A trial for a rule's new language or new form.
- A rule that every source file must be in a layer. L1 already keeps layer code from importing a file outside the map; what's left is that such a file isn't checked itself.
- Writes through an ORM with general method names, and SQL in `.sql` files.
- A check that a command handler does record an event.
- Boundary rules in a per-edit hook, and a cache of the import notes.
- A gate that refuses edits to `.proctor/`.

## Questions for the maintainer

**Ruled, 2026-12-12.** The maintainer took the recommended answer to each of questions 1 to 11. They stay below as the record of what was asked. Questions 12 to 14 are new, and they're about bootstrapping.

1. **Does a rule that joins a switched-on pack run `report-only` by itself, or stay off until someone moves `reviewed`?** It's the one place where proctor starts running something nobody named, and it rewrites a sentence in the limits design and one in the check engine design. Recommended: `report-only`. It can't fail a build or reach an agent, and it's the only way the trial happens without each repository remembering to start it.
2. **Is `reviewed`, as an edition number, worth a second key on every pack line?** Without it, either an upgrade can fail a build, or a pack is frozen at the day it was switched on. An edition is a plain count that a ticket can write down, so it needs nothing from the release flow. Recommended: keep it.
3. **Do L1 and L2 ship for Rust and TypeScript only?** It's a second exception to "a rule covers every supported language", and it leaves Java and C# repositories with L3 alone from the `layers` pack. Recommended: yes. Those two languages need a design that argues their false alarms one by one, and the event-sourcing rules cover all four meanwhile.
4. **Do TypeScript aliases and Rust crate-per-layer workspaces wait?** For TypeScript, proctor stops with an error, and the way out is to keep those files out of the layers. For a Rust workspace with one crate per layer, L1 and L2 pass without checking anything between the crates, and only a stderr note says so. That's the most common way to layer Rust, so it's the larger cost of the two. An error there would leave such a workspace no way to use the pack at all, which is why it's a note. L3 can ban a sibling crate or workspace package by name, which covers part of the gap by hand. The alternative is a hand-kept table of aliases in proctor's configuration, which an earlier draft had and two reviews found holes in. Recommended: wait for the design that reads build files.
5. **Is a glob that matches no source file an error (exit 2), or a warning?** An error stops CI on the commit that deletes a layer's last file. Recommended: an error. A warning in a CI log is a typo nobody reads.
6. **Does layer code importing a file in no layer count as an L1 finding?** It closes the bridge-file door. It also means a repository can't map only part of its code without a catch-all layer, and a Rust crate's first file has to be on the map. Recommended: yes.
7. **Does E2 ship with weak support from the books?** Recommended: yes, at `flagged`, because it enforces a choice the repository wrote down itself, and it costs almost nothing on top of E1. The alternative is to hold it until an event-sourcing book is in the research.
8. **The slugs.** The research called these rules `closed-layers`, `no-module-cycles` and `domain-imports-no-framework`. This design names them `no-undeclared-layer-import`, `no-layer-cycle` and `no-banned-package-import`. "Closed" means something narrower in the books, the unit here is the layer, and the third rule works for any layer and any package, so a name that says "domain" and "framework" would promise less than it does. Slugs are permanent. Recommended: the new names.
9. **The codes.** L1, L2, E1 and E2 take their letter from the pack. The R and F codes took theirs from the level a rule was meant for, which is now a fact of its own. Recommended: the pack letter for new rules, and leave R and F as they are. Codes are nicknames and can change.
10. **The `check` budget of "at most double" on the benchmark repository.** It's a first number, picked before anything was measured. Recommended: accept it, and let ticket 3's measurement overrule it.
11. **Must a `banned-packages` entry match an import somewhere in the repository?** It's what catches a typo in the list. It has three prices: a package can't be banned before the first file uses it, the commit that removes the last import must remove the entry, and a package used only in forms L3 can't read can't be banned at all. Recommended: yes. A ban that can't be checked against anything is a ban nobody can trust.
12. **Does the draft cover Rust and TypeScript only?** Java and C# layers would be written by hand, because proctor can't follow their imports and would have to guess which folder level is a layer. Recommended: yes, for the reason L1 and L2 stop at those two languages.
13. **Is the list of names behind the draft's second mark right?** `domain`, `model` or `entities` importing `web`, `api`, `http`, `ui`, `cli`, `controllers`, `handlers`, `db`, `storage`, `persistence`, `infrastructure` or `infra`. It's the draft's only opinion. The storage names are the debatable part: Martin would mark them and Fowler wouldn't. Recommended: keep the list as written, since a mark only asks a question.
14. **One wording for people and agents?** The two commands have one output each. Its own lines say that a maintainer adopts it and that an agent shows it. The cost: those lines name `.proctor/config.toml` and `may-import` to an agent, which the `agent` format of a finding never does. Here the agent is told what not to do with a draft it can already read, and a finding's rule is about not offering a way out of a finding. Recommended: one wording. A second one is a second text to keep true.
