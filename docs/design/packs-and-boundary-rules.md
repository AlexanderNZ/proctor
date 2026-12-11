# Design: packs, and rules that know your architecture (boundary rules)

Status: **proposed** 2026-12-12, revised the same day after the first blind review. It adds no dependency. A change to the design is a change to this document first.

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

(The release numbers in this document are examples. This example repository keeps each Rust module's first file inside its folder, as `src/web/mod.rs`. § The layer map says what changes when it's `src/web.rs`.) And `proctor check` reports the code that's in the wrong place:

```
src/application/place_order.rs:41:9: flagged E2[read-model-written-by-projections] this SQL writes the read-model table `order_summary`, which only `projections` may write; fix: record an event, and let a projection update the table
src/domain/order.rs:3:5: required L1[no-undeclared-layer-import] layer `domain` imports layer `web`, which isn't in its `may-import` list; fix: remove the dependency, or have `web` call `domain`
src/web/admin.rs:88:9: required E1[no-event-update-or-delete] this SQL deletes from the event table `events`; fix: record a new event that reverses or corrects the old one
```

## The words this design uses

Words from the accepted designs, in one line each:

- **Rule, slug, code.** A rule is one check. Its **slug** is its permanent name (`no-swallowed-error`), and its **code** is a short nickname (`R1`).
- **Level.** What a finding does. `required` fails the build. `flagged` is printed for a person to judge. `report-only` is written to a log, printed nowhere and shown to no agent. `off` means the rule doesn't run.
- **`allow`.** A comment in the code that names one rule and gives a reason, so that one finding is a visible, argued exception.
- **Fingerprint.** A finding's id, which stays the same when the code around it moves.
- **Hook and gate.** A hook is proctor run by a coding harness around each tool call. A gate is a hook's rule that refuses some tool calls until the agent has done something first.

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
- **Layer.** A named set of a repository's files: `domain`, `web`, `projections`. The books use "layer" for a tier of an architecture. Here it's any part that the repository gives a name to.
- **Layer map.** The `[layers]` table: every layer, the files in it, and the layers it may import.
- **Boundary rule.** A rule of the form "code in place A must not depend on, or write to, thing B", where the repository's configuration says what A and B are.
- **Import.** The line where one file names another part of the code: `use` in Rust, `import` in Java and TypeScript, `using` in C#.
- **Checked file.** A file that `proctor check` reads: one that git would commit, in a language proctor supports, that `check.exclude` doesn't skip.
- **Since, and reviewed.** **Since** is the release in which a rule first ran for a language. **Reviewed** is the release at which a repository's maintainers last looked at what a pack holds.
- **Event, read model, projection.** In an event-sourced system, an **event** is a stored record of something that happened, and the events are the source of truth. A **read model** is a table built from the events so that queries are fast. A **projection** is the code that builds it. A **command handler** is the code that takes a request and decides which events to record.

## What's in, and what's out

| In | Why |
|---|---|
| The pack mechanism, and the `core` pack with R1, R7a, R7b, F2 and F7 | It solves problem one, and it changes nothing for a repository that doesn't use it |
| The boundary rule kind, the layer map and the `[imports]` table | They solve problem two |
| The `layers` pack: L1 `no-undeclared-layer-import` and L2 `no-layer-cycle` | The smallest proof of "depends on". They need a layer map and nothing else |
| The `event-sourcing` pack: E1 `no-event-update-or-delete` and E2 `read-model-written-by-projections` | The smallest proof of "writes to". Same kind, same layer map, a different B |

| Out | Why |
|---|---|
| `no-config-secret-in-code` | It's the top-ranked candidate, and it's a pattern rule. It needs its own argued design (a word list, placeholder values, test paths), as each rule in the limits design got. It depends on nothing here except a `core` pack to join, so it's the right first rule to arrive in a pack *after* the pack exists |
| A `ddd` pack, and `domain-layer-isolated` | A domain layer with `may-import = []` is L1 already. A second rule would be a second copy of it. The pack waits for the aggregate rules, which need more configuration than a layer map |
| `immutable-event-types` | It's a pattern rule that runs only on some files. The layer map gives it the files, and that's the easy part. The four-language "what is immutable" shape is a pattern design of its own |
| The `services`, `messaging`, `observability`, `api` and `containers` packs | Each needs facts this design doesn't hold yet (who owns which table, which calls publish) or a different kind of check (manifests, API descriptions) |
| Packs that a repository defines itself | `[rules]` already lets a repository list any rules it likes |
| Reading build files (`tsconfig.json`, `Cargo.toml`, `.csproj`, Gradle) | It's a new capability, and R2 is waiting for it too. The `[imports]` table below is how a repository tells proctor the two facts it would have read there |

## Packs

### What a pack is

A pack is a list of rules that belong together, built into proctor. Every rule that a repository can switch on is in exactly one pack. (The three rules about `allow` comments can't be switched, so they're in none, and they're always on, as before.) The pack is part of the rule's own entry in the registry, the one table of every rule, next to two more facts: its recommended level, and its `since` for each language it covers. There's no second list to drift.

| Pack | For | Needs from the repository | Rules in this design |
|---|---|---|---|
| `core` | any code in a supported language | nothing | R1, R7a, R7b, F2, F7 |
| `layers` | a repository that names its layers | `[layers]` | L1, L2 |
| `event-sourcing` | a repository that stores events and builds read models from them | `[event-sourcing]`, and `[layers]` for the layers it names | E1, E2 |

`proctor explain core` prints the pack: what it's for, what it needs, and each rule with its code, slug, recommended level and `since`. `proctor explain <rule>` prints the rule's pack, recommended level and `since` above its explanation. Those three facts come from the registry, so the explanation text stops stating the level in prose; one fact, one place. The SARIF help is the same text as `explain`, so it gains the same lines. Pack names and rule slugs never clash; a test checks it.

### Switching a pack on

```toml
[packs]
core = { level = "required", reviewed = "0.4.0" }
```

- **`level`** is `required`, `flagged` or `report-only`. It's a ceiling on what the pack does to its rules: each rule runs at the lower of the pack's level and its own recommended level. To switch a pack off, remove its line.
- **`reviewed`** is a proctor release, written as three numbers. It says: "we've looked at this pack as it was in 0.4.0".

Both keys are required. A pack name, a key or a level that proctor doesn't know is an error, like an unknown rule name today.

Why a ceiling? Because a pack's rules don't share a level. R7a is recommended at `flagged`, because a pattern can't tell a server's main loop from a bug. Forcing it to `required` because its neighbour R7b is `required` would fail builds on correct code. So `level = "required"` means "each rule at its recommended level", `level = "flagged"` means "no rule fails the build because of this pack", and `level = "report-only"` means "log it all, print nothing".

Two things the ceiling doesn't cover. A `[rules]` line is the repository naming one rule, and it's outside the pack's say (next section). And a broken `allow` comment is always `required`, whatever the pack's level, because an exception that nobody argued must not pass.

### The level of one rule

For each rule, the first line that applies decides:

1. **`[rules]` names it.** It runs at that level, or it's `off`. A single rule's line always beats its pack, up or down.
2. **Its pack is on, and the rule is newer than `reviewed`.** It runs on trial, at `report-only`.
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

`reviewed` is the way through. **Switching on a pack chooses the rules it holds at the release you reviewed. A rule that joins later gets its trial, and nothing more, until you say so.**

- **`since` is per language.** A rule has one `since` for each language it covers: the release in which it first ran for that language. That matters when a rule learns a language later, and it matters most on the day a fifth language joins proctor and brings every rule with it.
- **Newer means on trial.** In a file of some language, a rule whose `since` for that language is later than the pack's `reviewed` runs `report-only`. That's silent to the agent, prints nothing, and can't fail a build. Its findings go to the log.
- **A rule on trial never stops the run.** If it needs configuration that the repository hasn't written (E2 arriving where only `event-tables` is set), it doesn't run, and the note below says what it's waiting for. The errors in "When the map is wrong" are for rules the repository asked for.
- **proctor says so,** on stderr, once per run, while any rule is on trial:

  ```
  proctor: core has 1 rule on trial, running report-only: no-config-secret-in-code (since 0.5.0; you reviewed 0.4.0). See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = "0.5.0"
  ```

  With several, the note lists each with its `since`, and names the latest of them as the release to set. With `--format agent` the note isn't printed: report-only is silent to an agent, and choosing a level is a person's call.

- **A person moves it up.** A maintainer reads the findings. If fewer than one in ten is a false alarm, they set `reviewed = "0.5.0"`, and the rule moves to its level under the ceiling. If the rule cries wolf, they still move `reviewed` on, and add one `[rules]` line that keeps that rule at `report-only` or `off`.

So the trial that the accepted designs ask for happens without anyone remembering to start it, and moving a rule up is still an edit that a person makes in their own repository.

**The promise, exactly.** In a repository that uses packs, an upgrade of proctor never runs a new rule, or an old rule in a new language, above `report-only`, and never stops the run over configuration that only a rule on trial needs. Three things an upgrade can still do, and none of them is new with packs:

- An existing rule can learn a new **form** (R7b learning another HTTP library). Its findings arrive at the rule's level.
- A rule named in `[rules]` runs at that level in every language it covers, a new one included. The repository named the rule, as it does today.
- A bug fix in a rule can add or remove findings.

**How `since` gets its number.** A release number is picked when the release is cut, so a ticket can't know it. In the source, a new rule or a new language carries the marker `next`. In any build, `next` is newer than every release. The release script already writes the version into the build's copy of the source (`set-version`) and into the release commit (`apply`); both steps now also replace every `next` with that version, and `check-record` fails the release if one is left. A test fails when any `since` is later than the crate's own version. So a `since` can't be too low, which is the mistake that would skip a rule's trial.

The same reasoning binds proctor's side:

- **A rule never changes pack, is never renamed and never leaves.** Any of those would switch it on or off in repositories that didn't ask, or turn a `[rules]` line into an error. A rule that's retired keeps its slug and finds nothing.
- **A rule's recommended level never changes.** Up could fail a build, and down would weaken a check without a word. If one has to change, that's a change to this design first, and it says how repositories are told.

Two limits on mixing releases:

- **`reviewed` may be later than the proctor that reads it,** because a laptop and CI can be a release apart. Each runs every rule it knows at its level, and prints a note: `packs.core.reviewed is 0.5.0, later than this proctor (0.4.0)`. The note is also what catches `4.0.0` typed for `0.4.0`.
- **Rule names may not run ahead.** A `[rules]` line or an `allow` comment that names a rule is an error on a proctor that doesn't know the rule, as it is today. So a repository adds a line for a new rule only when every proctor that checks it knows that rule.

### R1 and the four designed rules

They become the `core` pack, with the recommended levels their designs give. `since` is the release each one shipped in, for each language.

**For a repository that lists them one by one, nothing changes.** `[rules]` works exactly as it does now. With no `[packs]` table, a rule that `[rules]` doesn't name is off. Such a repository can stay as it is for good, or swap its lines for one `core` line when it likes. If it keeps both, its `[rules]` lines win.

## The layer map

```toml
[layers.domain]
paths = ["src/domain/**"]
except = ["src/domain/generated/**"]   # optional
may-import = ["shared"]
```

- **`paths`** and **`except`** are globs, relative to the top of the repository, with the same rules as `check.exclude`: `*` matches within one folder name, `**` across folders. A file is in the layer when it matches a `paths` glob and no `except` glob.
- **`may-import`** is the list of layers that this layer's files may import, or the word `"any"`, which means any layer. A layer may always import itself. Every layer must say one or the other: a missing `may-import` is an error, because "I forgot" and "anything goes" must not look the same.
- **A file is in one layer or in none.** Tests, scripts and the file that wires everything together often belong to no layer. A file in no layer isn't checked by L1 or L2, and layer code may not import it (§ L1).
- A layer's name is ASCII letters, digits, `-` and `_`. `any` is taken.

**A Rust module's first file.** In Rust, the folder `src/web/` often has its first file beside it, as `src/web.rs`, and that file is where the module's public names live. The glob `src/web/**` doesn't match it. So when a Rust file `x.rs` sits beside a folder `x/` that holds a file in a layer, and `x.rs` is in no layer, that's an error that names the file. The fix is one more glob: `paths = ["src/web.rs", "src/web/**"]`. proctor doesn't add the file to the layer by itself, because which layer it's in should be something you can read in the map.

### The `[imports]` table

Two kinds of import can't be followed from the code alone, because the name they use is set in a build file:

```toml
[imports]
typescript = { "@/" = "src/", "@example/pricing" = "packages/pricing/src" }
rust = { example_domain = "crates/domain/src" }
```

- **TypeScript.** A key is a path alias or a workspace package name. An import that is the key, or starts with the key up to a `/`, is read as a file under the folder. The longest key wins.
- **Rust.** A key is a crate's name as code writes it. A path that starts with it is read as `crate::` of that `src` folder.

The table is optional. It's also a second copy of facts from `tsconfig.json` and `Cargo.toml`, and proctor can't check the two agree. "When the map is wrong" has the trip-wires that catch the table being absent.

### When the map is wrong

A wrong map is the dangerous failure, because a check that silently matches nothing looks exactly like a clean repository. The read-first gate design set the principle: a typo must never quietly switch a check off. So every one of these stops `proctor check` with exit code 2 and a message that names the file and the key. A message says what's wrong and what's missing. It never says how to switch a rule off, because an agent that runs `proctor check` reads it too.

**The map itself.** Checked whenever `[layers]` exists, whether or not a rule uses it yet:

| What's wrong | Why it's an error, not a shrug |
|---|---|
| A glob that isn't valid, is absolute, holds `..`, or is empty; a layer with no `paths`; a layer named `any` | The same rule as a gate's paths |
| A `paths` glob that matches no checked file | `src/damain/**` guards nothing. So does `src/web/**` a week after someone renames the folder to `src/http/`, and so does a layer that holds only files proctor doesn't read |
| An `except` glob that takes no file out of its layer | A typo there leaves files in a layer you meant to carve out |
| A file that falls in two layers | proctor would have to guess which rules apply. The message names the first such file and both layers. `except` is how you carve one layer out of another |
| A Rust module's first file in no layer, beside a folder that's in one | See above |
| A `may-import`, `read-model-writers` or `event-rewriters` entry that names no layer | A typo in a layer name |
| A missing `may-import` | See above |
| An unknown key in `[layers.<name>]`, `[imports]` or `[event-sourcing]` | As everywhere else in the file |
| An `[imports]` folder that holds no checked file, or a key that no import in the repository uses | A typo in either half |

**A rule that would see nothing.** Checked for each rule that runs because the repository asked for it (not for a rule on trial, and not for a rule that `[rules]` turns `off`):

| What's wrong | Why |
|---|---|
| L1 or L2 runs, and `[layers]` is missing or has fewer than two layers | Nothing to check |
| L1 or L2 runs, and in some language with checked files in two or more layers, no import goes from one layer to another | The rule isn't seeing that language's imports. In a TypeScript codebase that uses path aliases with no `[imports]` table, this is what you get |
| L1 or L2 runs, a `tsconfig*.json` that git would commit holds a `"paths"` key, and `[imports]` has no `typescript` | The repository uses aliases that proctor wasn't told about. proctor looks for the key's name in the file's text, and reads nothing else from it |
| L1 or L2 runs, the Rust files in layers sit under more than one `src/` folder, and `[imports]` has no `rust` | The layers are separate crates, and one crate imports another by name |
| E1 runs with no `event-tables` and no `event-rewrite-calls` | Nothing to check |
| E2 runs with no `read-model-writers`, or with no `read-model-tables` and no `read-model-write-calls` | Nothing to check |
| A table in `event-tables` or `read-model-tables` that no SQL in the checked files names | proctor finds writes by their SQL text (below). "Names" means the table as a whole word, in any letter case, right after a write verb, `FROM` or `JOIN`. If no SQL names it, the name is misspelt, or the code reaches the table some way proctor can't see. Either way the rule would pass for ever and prove nothing |

**What proctor can't catch here:**

- A misspelt call name in `event-rewrite-calls` or `read-model-write-calls`. A call nobody makes is the good state, so there's nothing to check the name against.
- An `[imports]` table that exists and is incomplete: one alias of three, or one crate of four.

**A wrong map never breaks a gate.** The hooks read the same file for their gates. They accept the new tables and don't look inside them.

**An older proctor stops on the new tables,** with "unknown top-level key". That's the existing rule doing its job. Upgrade proctor on every machine and in CI before you add `[packs]`, `[layers]`, `[imports]` or `[event-sourcing]` to a repository.

## What "depends on" means

A file **depends on** a layer when one of its imports names code in that layer. proctor works this out **lexically**: from the text of the import, the paths of the checked files, and the `[imports]` table. It runs no compiler. That's what keeps it fast and the same on every machine. It's also where every miss below comes from.

Each import has a **target**: the checked file, or files, it names. An import with no target (a library, or something proctor can't follow) is never a finding.

| Language | What proctor reads | How it finds the target |
|---|---|---|
| Rust | Every path that starts with `crate::`, `super::`, `self::`, an `[imports]` crate name, or the name of a module that the same file declares with `mod name;`. In a `use` line or anywhere else in the code. A `use` group (`use crate::{a, b::c}`) is one import for each path in it. A path inside a visibility marker, `pub(in crate::a)`, isn't an import | `crate` is the nearest `src/` folder above the file. `super` and `self` are worked out from where the path is written: the file's own module, plus any `mod name { … }` blocks around the path. So `use super::*` inside `mod tests { … }` is the file itself. `crate::a::b::Item` is the file of the longest leading part that is a module: `src/a/b.rs` or `src/a/b/mod.rs`, else `src/a.rs` or `src/a/mod.rs`, else the crate's first file (`lib.rs` or `main.rs`) |
| Java | `import`, `import static`, and both with `.*` | proctor reads the `package` line of every checked Java file. An import names a package in full and then, usually, a type. The target is the type's own file (`Order.java`) in a checked package of exactly that name, the longest one when two fit. `import p.*` targets every file of the package `p`, when `p` is exactly a checked package. Words after the type (a nested type, a static member) are ignored. Anything else has no target: a leading part that merely looks like one of your packages doesn't count |
| TypeScript | `import … from "x"`, `import "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` when `x` is written out as a string | A relative `x` (`./`, `../`) is resolved against the importing file's folder. An `x` that matches an `[imports]` key is resolved under that key's folder. Either way it then matches `x.ts`, `x.tsx`, `x.mts`, `x.cts`, `x.d.ts`, or `x/index` with one of those endings. An ending of `.js`, `.jsx`, `.mjs` or `.cjs` is read as its TypeScript twin |
| C# | `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each with `global` | A file **declares** a namespace when a type is written directly inside it: one file can declare several, a nested `namespace` block is its full dotted name, and a file with no namespace declares none. `using N;` targets every checked file that declares exactly `N`. `using static` and an alias target every file that declares the longest leading part that is a checked namespace |

### What proctor can't see

Named once here, because they apply to every rule that reads imports.

**Missed, by design:**

- **A file in no layer.** Nothing it imports is checked. L1 stops layer code from importing it, so it can't be used as a bridge between two layers. It can still do anything itself.
- **Dependency injection.** A web class that asks for an `OrderStore` interface from `domain` imports only `domain`. That the object it gets at run time comes from `storage` is the point of the technique, and it isn't a finding. The file that wires the two together imports both: put it in a layer that may, or in no layer.
- **Reflection and names in strings:** `Class.forName("…")`, `Type.GetType("…")`, a framework that scans for components.
- **Re-exports.** If `shared` re-exports something from `web`, a file that imports it from `shared` depends on `shared` as far as proctor can tell. The re-export line itself is an import, and it's checked when it's in a form the table above reads.
- **A name written in full with no import:** `com.example.web.Session s` in Java, `Example.Web.Session` in C#.
- **Code that's in scope with no import:** two Java files in one package, and C# code in `Example.Orders.Web`, which sees `Example.Orders` without a `using`.
- **C# usings that apply to a whole project:** a `global using` in one file is checked as that file's import, and its effect on every other file of the project isn't seen. Nor is a `<Using Include="…">` or implicit usings in a `.csproj`.
- **Rust:** a path that starts with anything the table doesn't list, such as a name brought in by an earlier `use`; a module moved with `#[path]`; a file outside `src/` (`tests/`, `examples/`, `benches/`) or in `src/bin/`, which is its own crate; and another crate's name that `[imports]` doesn't list.
- **Rust macros.** A path inside a macro call isn't read. The limits design explains why: a macro's content reaches the syntax tree as loose tokens. A path is several tokens (`crate`, `::`, `web`), and nothing joins them. A string is one token, which is why SQL inside a macro *is* read (§ What "writes to" means).
- **TypeScript:** an alias or a package name that `[imports]` doesn't list.
- **Other languages in the same repository.** An import of a Kotlin file from Java, or of a JavaScript file from TypeScript, has no target, because proctor doesn't read those files.
- **Dependencies in build files:** a Cargo workspace member, a `.csproj` project reference, a Gradle module.
- **Generated code that isn't committed.** An import of a file that a build step writes has no target.

**The count.** When a rule that reads imports runs, `proctor check` prints one line on stderr:

```
proctor: 412 imports: 96 to another layer, 181 inside one layer, 4 to no layer, 131 not followed
```

"Not followed" is libraries plus everything in the list above, and proctor can't tell the two apart. The line isn't the guard; the errors in "A rule that would see nothing" are. It's there for the week you spend reading a new pack's findings: if "not followed" is most of the total and you don't use many libraries, something in the list above is hiding your imports.

**False alarms, named:**

- **An unused import.** A C# `using` or a Java `import` that nothing uses is still an import. The answer is to delete it.
- **A package or namespace spread over two layers.** A Java `.*` import or a C# `using` targets every file of the package or namespace. If some of those files are in a layer the importer may not use, that's a finding, even when the importer uses only the others. The answer is one package, one layer.
- **A namespace you share with a library.** A C# project that declares its own extension class in `namespace Microsoft.Extensions.DependencyInjection` makes every `using Microsoft.Extensions.DependencyInjection;` in the repository target that file. The answer is to keep such a file in a layer that the others may import, or an `allow`.

**`check.exclude` takes a file out of everything.** An excluded file isn't read. So it's never the source of a finding, never a target, never one end of an L2 arrow, and it doesn't count when proctor asks whether a glob matches a checked file.

## L1 `no-undeclared-layer-import`

**The rule in one line:** a layer imports only the layers its `may-import` list names. Recommended level: `required`.

**Flagged,** for an import in a file of layer A:

- a target in layer B, when B isn't A and isn't in A's `may-import` (never, when the list is `"any"`);
- a target in no layer, whatever the list says. `"any"` means any layer.

When an import has several targets (a Java `.*`, a C# `using`), the ones in no layer are ignored as long as one is in a layer. That keeps a Java test class, which shares its package with the code it tests, from making every `.*` import of that package a finding.

The finding starts at the path or the string of the import, so in a multi-line `use` group it's on the line of the offending path.

**Why a target in no layer is a finding.** Without it, the rule has a door. An agent that gets an L1 finding in `domain` could make `src/bridge/session.rs`, in no layer, re-export `web::Session` there, and import the bridge. With it, everything layer code depends on is on the map, and a new folder is a choice someone makes in the configuration. The cost is real: you can't map two folders and leave the rest. A catch-all layer (`paths = ["src/**"]`, with the mapped folders under `except`, and `may-import = "any"`) is the way to start small.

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

**Agent words.** For a target in another layer. Message: "this file is in layer `domain`, which must not depend on layer `web`". Fix: "remove the dependency: move the code to a layer that `domain` may use, or have `web` call `domain`; if the task can't be done without it, say so in your report". For a target in no layer. Message: "this file is in layer `domain`, and it imports `src/bridge/session.rs`, which belongs to no layer". Fix: "depend on code in a layer that `domain` may use; if the code needs a new place, say so in your report".

## L2 `no-layer-cycle`

**The rule in one line:** layers don't import each other in a circle. Recommended level: `required`.

This is the rule for a repository that isn't ready to write its lists. Name your folders as layers, give each `may-import = "any"`, and L2 still finds the circles. *Fundamentals of Software Architecture* ("Fitness Functions: Cyclic dependencies") on why it can't wait for review:

> If an architect allows a development team to rampantly import across the code base for a week until the code review, serious damage has already occurred in the code base.

**How it works.** proctor draws an arrow from layer A to layer B when any file of A imports a file of B. An arrow is **on a cycle** when you can follow arrows from B back to A. An arrow is **listed** when A's `may-import` list names B. (`"any"` lists nothing.)

**The lists can't hold a circle.** While L2 runs, `may-import` lists that lead back to where they started (`web` lists `application`, and `application` lists `web`) are a configuration error, exit 2, with the circle spelt out. proctor can see that from the map alone. A repository that means it turns L2 off.

**Flagged:** each arrow on a cycle that isn't listed, once, at the first import that makes it (first by file path, then by line). Since the lists hold no circle, every real cycle has at least one arrow that isn't listed, so every real cycle gets a finding. The message spells out the shortest way back, and where two are equally short, the first by layer name:

```
src/storage/orders.rs:2:5: required L2[no-layer-cycle] layer `storage` imports layer `domain`, and `domain` leads back to it: storage → domain → storage; fix: make one of these layers depend on the other, never both ways
```

- A cycle between two `"any"` layers gives two findings, one for each direction. proctor can't know which direction is the mistake, so it shows you both ends.
- A listed arrow is one somebody chose, so the finding goes on the other side of the circle.
- An arrow that isn't listed and leaves a layer *with* a list is an L1 finding too, at every import that makes it. So its first import can carry two findings, one from each rule. They say two true things: this import isn't on the list, and it closes a circle. L2 reads the lists whether or not L1 runs.

**TypeScript `import type`.** L1 counts it: a type is a dependency. L2 doesn't: an `import type …` or `export type … from` line makes no arrow, because a circle of types alone doesn't break anything at run time, and the research names type-only imports as the cycle rule's false alarm in TypeScript. A line that mixes the two (`import { type A, b }`) makes an arrow.

**It needs the whole repository.** Every other rule here can judge one file at a time. L2 can't: whether an import closes a circle depends on every other file. § Speed says what follows from that.

**False alarm, named:** two layers that really are one. If `orders` and `pricing` can't be pulled apart, they aren't two layers. The answer is one layer with both folders in its `paths`.

**Missed, by design:** a cycle between folders inside one layer; a cycle that passes through a file in no layer (L1 flags the import of that file); and everything in "What proctor can't see".

**Agent words.** Message: "this import completes a cycle between layers: storage → domain → storage". Fix: "make one of these layers depend on the other, never both ways; if you can't, say so in your report".

## What "writes to" means

The event-sourcing rules aren't about imports. Their B is a database table, or a call. The repository names them:

```toml
[event-sourcing]
event-tables           = ["events"]              # the tables that hold stored events
event-rewrite-calls    = ["deleteStream"]        # calls that change or remove stored events
event-rewriters        = ["erasure"]             # optional: layers that may do either
read-model-tables      = ["order_summary"]       # the tables built from the events
read-model-write-calls = ["upsertOrderSummary"]  # calls that write a read model
read-model-writers     = ["projections"]         # the layers that may write them
```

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

- **A write through an ORM or a query builder with a general name** (`repository.save(order)`, `db.Events.Remove(e)`, `.update(events)`). There's no SQL text, and `save` in a call list would match half the codebase. A read-model store with its own method names (`upsertOrderSummary`) is what the call lists are for. Where the write code lives in its own folder, L1 covers the rest: make that folder a layer, and let only the right layers import it.
- **SQL in a `.sql` file,** which proctor doesn't read.
- **SQL that isn't spelt as the table says:** `DELETE events WHERE …` and `MERGE events …` (SQL Server lets you drop `FROM` and `INTO`), `UPDATE e SET … FROM events e` (the verb is followed by an alias), `SELECT … INTO order_summary`, and a query language that names a class, not a table (`DELETE FROM OrderEvent` in JPQL).
- **SQL glued together** so the verb and the table are in different strings, or a table name worked out at run time.
- **An `INSERT … ON CONFLICT … DO UPDATE`** on an event table, which overwrites through an "add".
- **A call through a wrapper** with another name.
- **The positive half.** These rules stop code writing where it mustn't. Neither checks that a command handler *does* record an event. proctor has no idea of "the stream" to check that against.

**False alarms, named, for both:**

- **A sentence that reads like SQL,** such as a log message `"update events failed"`. The answer is an `allow`, or better words.
- **Test code.** `DELETE FROM events` between test runs, or an `INSERT INTO order_summary` that sets a test up, is a finding, because these two rules check every checked file, in a layer or not. The answer is a layer for the test code, named in `event-rewriters` and `read-model-writers`. A Rust test module inside a source file (`#[cfg(test)] mod tests`) can't be put in a layer, because a layer is a set of files. The answer there is an `allow`, or a test under `tests/`.
- **A method with the same name on another type.** `cache.deleteStream()` matches `deleteStream`.

## E1 `no-event-update-or-delete`

**The rule in one line:** code never changes or removes a stored event. Recommended level: `required`.

**Flagged:** in any checked file that isn't in an `event-rewriters` layer: SQL that changes or removes rows of an `event-tables` table, or an `event-rewrite-calls` call. Adding is what an event store is for, so `INSERT INTO events` is never a finding. The finding starts at the string, or at the call's name. A string gives one finding for a rule, however many listed tables it writes, and the message names the first.

**The book.** *Software Architect's Handbook* (Ingeno, "Event-sourcing") gives the rule:

> If an update or cancellation of an event is necessary, a compensating event should be created.

The same section gives the reason, in a line the research files under the event *types*:

> Events should be immutable as they represent something that has already taken place.

**The exception is real.** A law that says "erase this person's data" outranks an architecture book. `event-rewriters` names the layers where that code lives, so the exception is one folder that everyone can see, not a scatter of `allow` comments.

**Agent words.** Message: "this code changes or deletes a stored event in `events`". Fix: "record a new event that reverses or corrects the old one; if the events must be removed, such as to erase personal data, say so in your report".

## E2 `read-model-written-by-projections`

**The rule in one line:** only a projection writes a read model. Recommended level: `flagged`.

If a command handler also writes the read model, the table is no longer something you can throw away and rebuild from the events.

**Flagged:** in any checked file that isn't in a `read-model-writers` layer: SQL that adds to, changes or removes rows of a `read-model-tables` table, or a `read-model-write-calls` call.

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

**The fingerprint** is made as the check engine design says: the rule, the file, the enclosing function (often none, for an import) and the offending code, which is the import's path, the string or the call. L2 is the exception. Its finding sits on "the first import", which changes file and line when someone adds an earlier one. So its fingerprint is made from the rule and the two layer names of the arrow, and nothing else: no file, no function, no code.

### `allow`

It works as it does for a pattern rule, with nothing new to learn:

```rust
// proctor: allow no-undeclared-layer-import: the health check reads the pool size, and moves in the next ticket
use crate::storage::pool::size;
```

The comment covers a finding of the named rule that starts on its line, the reason is required, a stale one is a finding, and the summary counts it. In a multi-line `use` group or a multi-line call, the comment goes on the line before the path or the string where the finding starts.

Two things to know:

- **An `allow` on an L2 finding can go stale** when someone adds an earlier import across the same two layers: the finding moves up to the new import, and the old comment is reported as covering nothing. That's noisy, and it's honest. The better answer to a cycle you mean to keep is one layer, not an `allow`.
- **The other way out is the configuration.** An agent that can't fix an L1 finding could add a layer to a `may-import` list, or a folder to a layer. The agent words never suggest it, and the error messages never say how to switch a rule off, but nothing in this design stops the edit. What catches it is review: the map is one small file, and a change to it is a change to the architecture, in plain sight in the diff. proctor has no gate today that refuses an edit outright. The read-first gate only makes an agent read before it edits. A gate that keeps agents out of `.proctor/` is a design of its own.

## Speed

Two budgets. Each ticket that adds a boundary rule or a language measures both and adds a row to the table below.

**A hook call stays inside 50 milliseconds.** No hook runs a rule today, and this design doesn't change that. The hooks parse the file as they do now and never look inside the new tables. It's measured as the pattern rules design measures it. Passing: 50 ms. Failing: 51 ms.

**`proctor check` at most doubles.** proctor's own repository is too small to measure this on: three runs of its 32 files took between 0.16 and 0.36 seconds, so the noise is bigger than any limit. Ticket 3 adds a script that writes a **benchmark repository**: 2,000 source files, 500 in each language, in eight layers, each file with ten imports and two SQL strings, and a configuration with every boundary rule on. The measure is `hyperfine -N --warmup 3 --runs 20` on it, mean against mean: every boundary rule on, against the same repository with only `core` on. Passing: 2.0 times. Failing: 2.1 times. Until a language has joined, its 500 files are left out.

| Ticket | Languages | Hook call | `check`, `core` only | `check`, every boundary rule | Ratio |
|---|---|---|---|---|---|
| (first row: ticket 3) | | | | | |

How the work stays small:

- **One pass collects, one pass judges.** As proctor reads each checked file, it notes the file's imports, its `package` or `namespace` lines, and its strings and calls. Then it judges every finding from those notes. A file is read for this once, however many boundary rules run. The work grows in step with the number of files.
- **The file list is the one `check` already has** (`git ls-files`). Finding a target is a lookup in that list and in the notes. Nothing is read from the disk that `check` doesn't already read, apart from the search for `"paths"` in a `tsconfig*.json`.
- **No cache.** A cache is a second copy of the truth that can go stale. If the budget fails on a big repository, that's a design of its own.

**Each rule says how far it has to look.** L1, E1 and E2 judge one file with the map and the notes beside it. L2 needs every file. Two things follow:

- The check engine design leaves "checking as the agent works" (a hook that checks the file just edited) to a later design with a time budget per edit. When it comes, it starts from this fact: a rule that needs every file runs in `proctor check`, at commit time and in CI, and never in a per-edit hook.
- `proctor check` doesn't take `PATH` arguments yet. The slice that adds them must keep this: with paths given, proctor still collects its notes from every checked file and checks the whole map, and prints only the findings in the named paths.

## How boundary rules are tested

A pattern rule is tested with one bad file and one good file. A boundary rule can't be, because its whole meaning is in where the files are. So each boundary rule has, for each language, an **example repository**: a small folder tree under `src/rules/<slug>/examples/<language>/`, with a `config.toml` that holds its layer map and source files in several layers. A boundary rule's folder has no YAML: the code that finds its findings is Rust.

**The marker has two forms.** Pattern rules mark a line by ending it with `// proctor: expect`. That can't be written where a finding starts on a line that ends inside a multi-line string. So a comment alone on its line, `// proctor: expect-next`, marks the line after it, as an `allow` comment on its own line covers the next line. Both forms work for every rule.

The **example test** runs the rule on the tree with its `config.toml`, and fails unless the flagged lines are exactly the marked lines, in every file. An unmarked line that looks like a finding is a **near miss**.

There's one thing a boundary rule has that a pattern rule lacks. Mutation testing changes proctor's Rust code and checks that a test notices. It can't change a pattern's YAML, but the code that reads imports and finds targets is Rust, so here it can prove the tests bite.

For every boundary rule:

1. The example test passes in each of the four languages. For each form this design lists (each form in "What proctor reads", each write verb, each kind of string, each call form), a marked line uses it, so a reader that stops seeing that form fails the test.
2. `proctor check` on a copy of the example repository, with the rule `required`, reports every marked line with its layers named, and exits 1. With the marked lines removed, it reports nothing and exits 0.
3. Each row of "When the map is wrong" exits 2 and names the file and the key. No message tells the reader to turn a rule off.
4. Each output format has a snapshot of one boundary finding. The `agent` snapshot holds no `allow` and no `.proctor`.
5. An `allow` with a reason on a marked line suppresses that finding, and the summary counts it.
6. A file under `check.exclude` is no source, no target and no end of an arrow.

Near misses that each example repository holds:

| Rule | Near misses |
|---|---|
| L1 | an import of a layer on the list; an import inside one layer; an import *from* a file in no layer; a library import; a file under an `except` glob; an import of another layer from a layer with `"any"`; the same words in a comment and in a string |
| L1, Rust | a path that starts with a name from an earlier `use` (missed by design, so a change that starts following it is noticed); `use super::*` inside `mod tests { … }`; `super::` that stays inside the layer; `pub(in crate::web)` in a file of another layer; a `crate::` path inside a macro call |
| L1, Java | `import com.example.orders.contracts.Foo;` where `com.example.orders` is a checked package and `contracts` is not; a `.*` import of a package with one file in an allowed layer and a test file in no layer |
| L1, TypeScript | a non-relative import that no `[imports]` key matches; `./order.js` that names `order.ts` in an allowed layer; an import of a `.js` file |
| L1, C# | a `using` of a library namespace; `using Example.Orders.Contracts;` where only `Example.Orders` is declared; a file with no namespace |
| L2 | a one-way arrow between two `"any"` layers; a listed arrow that is on a cycle (the finding is on the other arrow); in TypeScript, a circle closed only by `import type` |
| E1 | `INSERT INTO events`; `SELECT … FROM events`; `DELETE FROM events_archive`; `DELETE FROM events.snapshots`; a delete in an `event-rewriters` layer; the SQL in a comment; a call named `deleteStreams`; a method declared with the name `deleteStream`; `store.deleteStream` passed as a value |
| E2 | a write in a `read-model-writers` layer; `SELECT … FROM order_summary`; a write to a table that isn't listed |

Marked lines that the examples must hold, because they're easy to get wrong:

- **L1:** an import of a file in no layer; in Rust, a type imported from a module's first file (`src/web.rs`, with `use crate::web::Session`), a `use` group with one bad path among good ones, `pub use web::Session;` in a file that declares `mod web;`, and a path through an `[imports]` crate name; a Java `.*` import and an `import static`; a TypeScript `import "./x"`, an `export … from`, an `import type`, a target that is `x/index.mts`, and an import through an `[imports]` alias; a C# `using static`, and a `using` of a namespace declared in a nested block.
- **L2:** a cycle through three layers; an arrow that isn't listed, leaving a layer with a list, with L1 off.
- **E1 and E2:** SQL in lower case, with a schema, with quotes, and across the lines of a multi-line string (marked with `expect-next`); a string inside `sqlx::query!`; `x?.deleteStream()` in TypeScript and C#; a call with `<T>`.

**Packs** are tested through `proctor check`, as the check engine is:

1. Each row of the table in "The level of one rule" gives the level it says.
2. A rule whose `since` is later than `reviewed` runs `report-only`: it isn't printed, it's in the log, the exit code is 0, and the stderr note names the rule, both releases and `--include-report-only`. Moving `reviewed` on makes it run at its level. (R1 with a `reviewed` older than R1 tests this today, with no new rule needed.)
3. A rule that's newer for one language and not for another runs on trial in files of the first only.
4. A rule on trial that lacks its configuration doesn't run, the run isn't an error, and the note says what the rule is waiting for.
5. A `since` of `next` is newer than any `reviewed`. The release script's `set-version` and `apply` replace it, and `check-record` fails when one is left.
6. A `[rules]` line beats the pack for that rule, also for a newer rule, also with `off`. A pack that's on with every one of its rules `off` needs no table.
7. An unknown pack, an unknown level, `level = "off"`, a missing `reviewed` and a `reviewed` that isn't three numbers each exit 2 and name the key.
8. A `reviewed` later than the running proctor is accepted, with its note.
9. With `--format agent`, neither note is printed.
10. A configuration with `[rules]` and no `[packs]` gives the same output, byte for byte, as before this design.
11. `proctor explain core` lists the pack's rules with their recommended levels, and an unknown name lists the rules and the packs.
12. With `[packs]`, `[layers]`, `[imports]` and `[event-sourcing]` in the file, a hook call still reads its gates, and a broken layer map doesn't break a gate.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere first. Write the layer map, and get it past its errors: a wrong map stops the run at every level, `report-only` included, because a map has to be right before any finding means anything. Then start the pack at `level = "report-only"`, read the findings for about a week (and, for the `layers` pack, the import count line), and raise the level if fewer than one finding in ten is a false alarm. That's the bar the limits design set, applied to a pack.
- **In proctor's own repository.** Later than usual, and that's deliberate. The accepted designs say proctor turns each rule on in its own repository in the ticket that adds it. But agents working on proctor are gated by the *released* proctor, and a released proctor that doesn't know `[packs]` or `[layers]` would call the whole file broken and refuse their tool calls. So proctor's own `.proctor/config.toml` gets the new tables only after a release that understands them is the one installed. Until then, the example repositories are what prove the rules, and CI runs them. A rule that's still `next` when proctor's own repository wants it gets a `[rules]` line there, as today.

## The work

Each ticket lists the behaviours above that it must prove. Tickets 1 and 2 don't depend on each other. A ticket that adds a table to the configuration (1, 2, 3 and 8) adds it to the one list of permitted top-level keys, so the hooks accept it from the same change.

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Packs.** Each rule gets its pack, its recommended level and its `since` for each language, with `next` and the release script's stamping. The `[packs]` table, the level of one rule, the two notes, `proctor explain <pack>` | The four rules of the limits design (#28 to #31), so each rule is touched once |
| 2 | **The layer map.** `[layers]`, and every row of "The map itself" that needs no import reader | none |
| 3 | **Boundary rules, and L1 in Rust.** The boundary kind, findings whose words name their layers, the Rust import reader, `[imports] rust`, the rows of "A rule that would see nothing" for L1, the import count line, the example-repository test with both marker forms, the benchmark repository | 1, 2 |
| 4, 5, 6 | **Java, TypeScript and C# join the boundary rules.** One ticket each. Each brings its import reader, its own `since`, and every boundary rule that exists by then. TypeScript brings `[imports] typescript` and the `tsconfig` trip-wire | 3 |
| 7 | **L2 `no-layer-cycle`,** in every language that has joined, with the error for lists that hold a circle | 3 |
| 8 | **E1 `no-event-update-or-delete`.** The whole `[event-sourcing]` table is read and checked here, E2's keys included, so the file in "Before and after" is valid from this ticket on. SQL text and named calls, in every language that has joined | 3 |
| 9 | **E2 `read-model-written-by-projections`** | 8 |
| 10 | **proctor's own repository** moves to `[packs]` and declares its layers. The ticket proposes a map from the imports as they are today, and a maintainer accepts it, because the map is a statement about proctor's architecture | a release that holds 1 to 9, installed |

Tickets 3 to 6 follow what R1 did: the first rule of a new kind starts in Rust, and each language joins in its own ticket and brings every rule of that kind with it. Because `since` is per language, it doesn't matter which release each one lands in.

No ticket needs a new dependency. Releases are compared as three numbers, and SQL is found by its words. A ticket that finds it wants a crate for either stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, the entry-point table.** `explain <rule>` becomes `explain <rule or pack>`.
- **`docs/foundations.md`, Scope rule 4.** The list of what a repository configures gains "which packs are on, at which ceiling, and reviewed at which release", and "layers" becomes "the layer map: each layer's files and what it may import; how the repository's imports are spelt; and the tables and calls of the event store and the read models".
- **`docs/foundations.md`, Rule and language decisions.** Two lines. "A rule is in one pack, and never changes pack, name or recommended level. A rule, or a rule's language, that joins after a repository's `reviewed` release runs `report-only` there until the repository moves `reviewed` on." And: "The first rule of a new rule kind may start in Rust, with each other language joining in its own ticket, as R1 did. Its own repository's configuration can use a new configuration table only after a release that knows the table is installed."
- **`docs/foundations.md`, Docs site.** "Each rule carries a `since` field" becomes "a `since` for each language it covers, a pack and a recommended level; `since` is what a pack's `reviewed` is compared with".
- **[The check engine](check-engine.md).**
  - "Every rule is `off` until a repository names it" becomes "until a repository names it or switches on its pack; a rule that joins a pack later runs `report-only` until the repository has reviewed it".
  - The list of permitted top-level keys gains `[packs]`, `[layers]`, `[imports]` and `[event-sourcing]`.
  - § Explaining a rule gains the pack form, and the three facts printed above a rule's explanation.
  - § Proctor checks proctor gains the exception from "Turning it on" above.
  - § The fingerprint gains L2's: the rule and the two layer names.
  - "For the implementer" gains the three new facts of a rule, the boundary kind, and a finding that fills the gaps in its rule's words.
- **[Limits, flags and sleeps](limits-flags-and-sleeps.md).**
  - "The recommended level is advice, written in each rule's explanation" becomes "a fact that proctor holds for each rule; a pack uses it as that rule's level".
  - In "Turning the rules on", "proctor never turns a rule on by itself" becomes "proctor never runs a rule above `report-only` by itself; in a pack that's switched on, a rule that joins later runs `report-only` until the repository has reviewed it (packs and boundary rules)".
  - The line about proctor's own repository gains the same exception as the check engine's.
- **[Pattern rules](pattern-rules.md).**
  - § What a rule is made of gains the boundary rule's folder (no YAML, an example tree for each language) and the second marker form, `// proctor: expect-next`.
  - In "A rule that does not run", "a rule that is `off`, or that the repository does not name" becomes "a rule that is off, by `[rules]` or because no pack that is on holds it".
- **[The release flow](release.md).** `set-version` and `apply` also replace each `next` in the rules' `since` with the version, and `check-record` fails when one is left.

## Not in this design

- The rules and packs in the "Out" table above.
- Reading build files. Until then `[imports]` is a copy that a person keeps.
- A rule that every source file must be in a layer. L1 already keeps layer code from leaning on files outside the map; what's left is that such a file isn't checked itself.
- Writes through an ORM with general method names, and SQL in `.sql` files.
- A check that a command handler does record an event.
- Boundary rules in a per-edit hook, and a cache of the import notes.
- A gate that refuses edits to `.proctor/`.
- A way to put a rule's new *form* on trial, as `since` does for a new rule and a new language.

## Questions for the maintainer

1. **Does a rule that joins a switched-on pack run `report-only` by itself, or stay off until someone moves `reviewed`?** It's the one place where proctor starts running something nobody named, and it rewrites a sentence in the limits design and one in the check engine design. Recommended: `report-only`. It can't fail a build or reach an agent, and it's the only way the trial happens without each repository remembering to start it.
2. **Is `reviewed` worth a second key on every pack line?** Without it, either an upgrade can fail a build, or a pack is frozen at the day it was switched on. Recommended: keep it.
3. **Is a glob that matches no checked file an error (exit 2), or a warning?** An error stops CI on the commit that deletes a layer's last file. Recommended: an error. A warning in a CI log is a typo nobody reads.
4. **Does layer code importing a file in no layer count as an L1 finding?** It closes the bridge-file door, and it means a repository can't map only part of its code without a catch-all layer. Recommended: yes. The alternative is to name the door as a miss.
5. **Is `[imports]` acceptable as a hand-kept copy of two build-file facts?** The alternatives are to read `tsconfig.json` and `Cargo.toml` now, or to ship TypeScript and Rust workspaces with relative and `crate::` imports only and stop with an error on the rest. Recommended: `[imports]`, with the trip-wires, until build files are read.
6. **Does the release script stamp `since`?** It's the only step that knows the number. Recommended: yes. It adds one job to a script that already rewrites the version.
7. **Does E2 ship with weak support from the books?** Recommended: yes, at `flagged`, because it enforces a choice the repository wrote down itself, and it costs almost nothing on top of E1. The alternative is to hold it until an event-sourcing book is in the research.
8. **The slugs.** The research called these rules `closed-layers` and `no-module-cycles`. This design names them `no-undeclared-layer-import` and `no-layer-cycle`, because "closed" means something narrower in the books, and the unit here is the layer. Slugs are permanent. Recommended: the new names.
9. **The codes.** L1, L2, E1 and E2 take their letter from the pack. The R and F codes took theirs from the level a rule was meant for, which is now a fact of its own. Recommended: the pack letter for new rules, and leave R and F as they are. Codes are nicknames and can change.
10. **The `check` budget of "at most double" on the benchmark repository.** It's a first number, picked before anything was measured. Recommended: accept it, and let ticket 3's measurement overrule it.
