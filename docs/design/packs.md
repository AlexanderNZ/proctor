# Design: packs

Status: **accepted** 2026-12-12. It was first written as one document with the layer rules, and split from them the same day on the maintainer's decision, so that each can be read, accepted and built by itself. The maintainer has ruled on every question in it (§ Questions for the maintainer). It adds no dependency. A change to the design is a change to this document first.

proctor's rule list is about to grow from five to dozens. This design is how a repository chooses rules a group at a time: rules come in **packs**, and a repository switches a pack on with one line.

It stands alone and is built first. [Layers](layers.md) is the first design that adds a pack on top of it.

## The problem

Today proctor has one rule built and four designed ([limits, flags and sleeps](limits-flags-and-sleeps.md)). A review of twelve books for rule candidates (2026-12-12; the research is kept outside this repository) found 38 more that a tool can check, in nine groups. A repository turns a rule on with one line in the `[rules]` table of its `.proctor/config.toml`. At five rules that's fine. At forty, the configuration is a wall of names, and nobody can say at a glance what a repository has chosen. Every new rule also means an edit in every repository that wants it.

There's a second half to it. The accepted designs say a new rule must earn its place: it runs quietly first, and moves up only when its false alarms are rare. With one line per rule, a person starts that trial by hand, in every repository, for every rule. Nobody will.

## Before and after

**Before.** Every rule is a line:

```toml
[rules]
no-swallowed-error = "required"
no-endless-loop = "flagged"
no-call-without-timeout = "required"
no-flag-argument = "flagged"
no-sleep-to-wait = "flagged"
# ...and one more line for each rule after this
```

**After.** The repository says which packs it wants:

```toml
[packs]
core = { level = "required", reviewed = 1 }
```

That one line runs the five rules above, each at the level its own design argues for. When a later release of proctor adds a sixth rule to `core`, the line still works. The new rule runs quietly, proctor says so, and it moves up when a person has looked at what it finds.

## The words this design uses

Words from the accepted designs, in one line each:

- **Rule, slug, code.** A rule is one check. Its **slug** is its permanent name (`no-swallowed-error`), and its **code** is a short nickname (`R1`).
- **Registry.** The one table inside proctor that lists every rule.
- **Level.** What a finding does. `required` fails the build. `flagged` is printed for a person to judge, and fails the build only when the command is run with `--strict`. `report-only` is written to a log, shown to no agent, and printed only when the command is run with `--include-report-only`. `off` means the rule doesn't run.
- **`allow`.** A comment in the code that names one rule and gives a reason, so that one finding is a visible, argued exception.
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

New words:

- **Pack.** A named group of rules, defined inside proctor. `core` is a pack.
- **Recommended level.** The level a rule's design argues for: `required` for R1, `flagged` for F2. Until now it was advice in a rule's design. This design makes it a fact that proctor holds for each rule.
- **Edition.** A pack's count of how many times it has grown. (Nothing to do with a Rust edition.) A pack starts at edition 1, and each rule added to it later makes the next edition.
- **Reviewed.** The edition at which a repository's maintainers last looked at what a pack holds.
- **On trial.** A rule that joined its pack after the edition a repository reviewed, and that the repository's `[rules]` table doesn't name. It runs at `report-only` there until a person says otherwise.

## What's in, and what's out

| In | Why |
|---|---|
| The pack mechanism: `[packs]`, the level of one rule, editions, the trial | It solves the problem, and it changes nothing for a repository that doesn't use it |
| The `core` pack, with R1, R7a, R7b, F2 and F7 | The rules that exist, as the first pack |
| `proctor explain <pack>` and `proctor packs` | A person has to be able to see what a pack holds, and what applies to their repository, before they switch anything on |

| Out | Why, and what it costs |
|---|---|
| **Every other pack** | Each needs a design of its own. `layers` is next ([layers](layers.md)). An `event-sourcing` pack is deferred (§ Not in this design). The research also names `ddd`, `services`, `messaging`, `observability`, `api` and `containers` |
| **Putting a rule's new language, or new form, on trial** | A pack gives a new *rule* a trial. An earlier draft did the same for a rule that learns a language. It was cut, because no rule designed so far learns a language after it ships. The cost is named in "A rule that arrives later". (Now in for Java in the `layers` pack, by a language edition: [Java imports](java-imports.md), accepted 2026-12-21.) |
| `no-config-secret-in-code` | It's the research's top-ranked candidate, and it's a pattern rule. It needs its own argued design (a word list, placeholder values, test paths), as each rule in the limits design got. It depends on nothing here except a `core` pack to join, so it's a natural first rule to arrive in `core` *after* the pack exists. (Now designed as S1 `no-hardcoded-secret`, in `core`: [values and secrets](values-and-secrets.md), accepted 2026-12-26.) |
| Packs that a repository defines itself | `[rules]` already lets a repository list any rules it likes |

## Packs

### What a pack is

A pack is a list of rules that belong together, built into proctor. Every rule that a repository can switch on is in exactly one pack. (The three rules about `allow` comments can't be switched, so they're in none. As before, they apply whenever at least one rule runs. A rule **runs** when its level isn't `off`: by a `[rules]` line, by its pack, or on trial. A rule on trial that's waiting for configuration doesn't run, and neither does one whose languages have no checked file in the repository.) The pack is part of the rule's own entry in the registry, next to two more facts: its recommended level, and the edition at which it joined. There's no second list to drift.

| Pack | For | Needs from the repository | Rules in this design |
|---|---|---|---|
| `core` | any code in a supported language | nothing | R1, R7a, R7b, F2, F7 (all edition 1) |

`core` needs nothing from the repository. A later pack can need a table of its own in the configuration, as `layers` needs `[layers]`; the design that adds the pack says what.

**How an edition gets its number.** The rules a pack is created with are edition 1. A ticket that adds a rule to a pack gives it the next number. A test fails unless each pack's editions run 1, 2, 3 with no gap, and each edition after the first holds exactly one rule. The check takes the registry as an argument, so a unit test can hand it a gap and a doubled edition. So the number never depends on when a release is cut. Two tickets that add a rule to the same pack at once can't both land: the second fails when the gates run again after its rebase.

`proctor explain core` prints the pack: what it's for, what it needs, its edition, and each rule with its code, slug, recommended level and edition. `proctor explain <rule>` prints one line above the rule's explanation: `pack: core (edition 1); recommended level: required`. A pattern rule's line ends with its languages, as in `; languages: C#`, and so does its line in `proctor explain <pack>` ([rules for one language](language-rules.md)). For one of the three `allow` rules, that line is `always on, in no pack`. Those facts come from the registry, so an explanation that states its level in prose, as the four rules of the limits design would, leaves it out: one fact, one place. The SARIF help is the same text as `explain`, so it gains the same lines. Pack names and rule slugs never clash; a test checks it.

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
2. **Its pack is on, and the rule's edition is later than `reviewed`.** It runs **on trial**, which means at `report-only` (next section). A rule that line 1 caught is never on trial, and the note and `proctor packs` don't list it as one.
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
- **A rule on trial never stops the run.** Some packs need configuration, and a new rule can need something the repository hasn't written yet. Then the rule doesn't run, and a stderr line of its own, after the note below, says what it's waiting for: `proctor: <pack>: <slug> is on trial and isn't running yet; it needs <what>`. The design that adds such a rule writes the `<what>` and says when the need is met, or says that the rule waits without a line. A need that isn't met is an error only for a rule the repository asked for. No rule in `core` needs configuration, so this design promises the line and its words, and doesn't build it (§ The work).
- **A rule on trial needs a file in one of its languages.** A rule on trial whose languages have no checked file in the repository doesn't run, and neither the note nor `proctor packs` lists it. It appears on trial with the first such file, while `reviewed` is below its edition ([rules for one language](language-rules.md) § The policy).
- **proctor says so,** on stderr, once per run, with one line for each pack that has a rule on trial, in the order of the packs:

  ```
  proctor: core is at edition 2 and you reviewed edition 1. On trial, running report-only: no-config-secret-in-code. See its findings with `proctor check --include-report-only`, then set packs.core.reviewed = 2
  ```

  With several rules on trial, the note lists them all, and names the pack's edition as the number to set.

- **A person moves it up.** A maintainer reads the findings. If fewer than one in ten is a false alarm, they set `reviewed = 2`, and the rule moves to its level under the ceiling. If the rule cries wolf, they still move `reviewed` on, and add one `[rules]` line that keeps that rule at `report-only` or `off`.

So the trial that the accepted designs ask for happens without anyone remembering to start it, and moving a rule up is still an edit that a person makes in their own repository.

**The promise, exactly.** In a repository that uses packs, an upgrade of proctor never runs a rule that's later than `reviewed` above `report-only`, and never stops the run over configuration that only a rule on trial needs. Two things an upgrade can still do. Neither is new with packs, and no rule in this design does the first:

- An existing rule can learn a new **form** (R7b learning another HTTP library), or a new **language**. Its findings arrive at the rule's level. The day a fifth language joins proctor, that design has to say how its findings get a trial. Java in the `layers` pack does it by a language edition ([Java imports](java-imports.md)).
- A bug fix in a rule can add or remove findings.

The same reasoning binds proctor's side:

- **A rule never changes pack or edition, is never renamed and never leaves.** Any of those would switch it on or off in repositories that didn't ask, or turn a `[rules]` line into an error. A rule that's retired keeps its slug and finds nothing.
- **A rule's recommended level never changes, nor does its default threshold ([size limits](size-limits.md)).** Up could fail a build, and down would weaken a check without a word; for a threshold the directions swap, and either way a repository's result would change with no edit of its own. If one has to change, that's a change to this design first, and it says how repositories are told.

Three limits on mixing releases of proctor:

- **`reviewed` may be later than the pack's edition in the proctor that reads it,** because a laptop and CI can be a release apart. That proctor runs every rule it knows at its level, and prints a note: `packs.core.reviewed is 3, and this proctor's core is at edition 2`. The note is also what catches a typo. It's also how proctor's own repository names a rule the released proctor doesn't have yet: after ticket 3, a ticket that adds a rule to `core` moves `reviewed` on in proctor's own configuration, and the released proctor accepts it.
- **Rule names may not run ahead.** On a proctor that doesn't know a rule, a `[rules]` line that names it is an error (exit 2), and an `allow` comment that names it is a `required` finding. Both are as today. So a repository names a new rule only when every proctor that checks it knows that rule.
- **Pack names may not run ahead either.** A `[packs]` line that names a pack is an error on a proctor that doesn't know the pack.

Neither note is printed with `--format agent`, nor is the "waiting" line: `report-only` is silent to an agent, and choosing a level is a person's call.

### R1 and the four designed rules

They become the `core` pack at edition 1. R7a, R7b, F2 and F7 take the recommended levels the limits design gives them. No accepted design gives R1 a recommended level, so this one does: `required`, the level proctor's own repository runs it at.

**For a repository that lists them one by one, nothing changes.** `[rules]` works exactly as it does now. With no `[packs]` table, a rule that `[rules]` doesn't name is off. Such a repository can stay as it is for good, or swap its lines for one `core` line when it likes. If it keeps both, its `[rules]` lines win.

## `proctor packs`

Before a repository switches a pack on, someone has to see what there is. `proctor packs` lists every pack, in the order the packs were added to proctor, with what each needs, whether it's on here, and what proctor can see in this repository that bears on it:

```
core (edition 1): any code in a supported language
  needs: nothing
  here: on, level required, reviewed 1
  found: nothing to set up

A maintainer switches a pack on in .proctor/config.toml. proctor never does. An agent shows this list to the maintainer.
```

It prints to stdout and exits 0. It reads, and never writes a file. It works before a repository has a `.proctor/` folder, and it gives the same output, byte for byte, for the same repository. It has one wording, for a person and for an agent: its last line says who switches a pack on.

- **When it stops.** Outside a git repository, it exits 2. With a `.proctor/config.toml` that `proctor check` would refuse over its `[packs]` or `[rules]` table, or that isn't valid TOML, it exits 2 with the error `proctor check` gives: a `here` line read from a broken table would be a guess. Nothing else in the file stops it: not an unknown top-level key. A later pack's design can add a stop, where its `found` line needs more of the file: the `layers` pack's `found` line counts checked files, so a bad `[check]` table stops the command too, and so does a source file that can't be read (layers.md, "The `layers` pack"). (`proctor check` refuses those before it reads `[packs]`, so this command reads the file its own way.)
- **`here`** is `off`, or the level and `reviewed` from `[packs]`, then `; on trial:` and the slugs of its rules on trial, when there are any. When `[rules]` names rules of a pack, they follow as `; named in [rules]: no-swallowed-error (required)`, so a pack that's `off` with one of its rules running doesn't read as nothing. Several slugs are in the registry's order, with `, ` between them. `reviewed` is printed as the file has it, also when it's ahead of this proctor's edition.
- **`found`** is a fixed line for each pack. A pack that needs nothing says `nothing to set up`. A pack that needs something, where proctor sees nothing that bears on it, says `nothing found`. `core` needs nothing. A pack that needs a table has its own `found` line, written in the design that adds the pack.

## How we'll know it works

Through the built binary, as the check engine is tested (test 7 is the one unit test: the check takes the registry as an argument):

1. Each row of the table in "The level of one rule" gives the level it says.
2. A `[rules]` line beats the pack for that rule, also with `off`.
3. An unknown pack, an unknown level, `level = "off"`, a missing `reviewed` and a `reviewed` that isn't a whole number of 1 or more each exit 2 and name the key.
4. A `reviewed` later than the pack's edition is accepted, with its note. The note isn't printed with `--format agent`.
5. A configuration with `[rules]` and no `[packs]` gives the same output, byte for byte, as before this design, in every format. Two exceptions. The rule help inside `sarif` gains the pack line. And the error for an unknown top-level key, which lists the tables the file may hold, now lists three: "the `[rules]`, `[check]` and `[packs]` tables". (Each later design that adds a table adds it to that list; layers.md gives the four-table words.) A hook's refusal over a broken file carries the same words.
6. `proctor explain core` lists the pack's rules with their recommended levels and editions, `proctor explain allow-needs-reason` says "always on, in no pack", and an unknown name lists the rules and the packs.
7. Each pack's editions run from 1 with no gap, and each edition after the first holds one rule.
8. With `[packs]` in the file, a hook call still reads its gates.
9. `proctor packs`, run twice on one repository, prints the same bytes, and creates or changes no file. A repository with no `.proctor/` folder still has none. It prints the same with and without a `.proctor/` folder, apart from `here`. `here` is right for a pack that's off, on, and off with a rule named in `[rules]`. Outside a git repository, and with a bad `[packs]` table, it exits 2. With an unknown top-level key, it doesn't. With a bad `[check]` table, it exits 2, since the `layers` block counts checked files.
10. With `core` at `report-only`, an `allow` comment with no reason is still a `required` finding, and the exit code is 1.

**The trial needs a rule to try.** Every rule in `core` is edition 1, and `reviewed` can't be less than 1, so until a pack reaches edition 2 no real rule can be on trial. Ticket 1 proves the trial one level down. Which level a rule gets, and the words of the two notes, are plain functions that take the configuration and the registry as arguments, and a unit test hands them a registry with a second edition.

That isn't proof through the binary, so this design makes a rule of it: **the ticket that first gives any pack an edition 2 proves these through `proctor check`.** Whichever design that ticket belongs to, it can't land without them:

- a rule on trial isn't printed, is in the log, and leaves the exit code at 0; the note names the rule, both editions and `--include-report-only`; moving `reviewed` on makes the rule run at its level;
- a `[rules]` line beats the pack for a rule on trial, and the note stops listing it.

Today that ticket is C1 `no-catch-all`, `core` edition 2 ([a catch of every error](catch-all.md)). C1 is `report-only`, so moving `reviewed` on doesn't change its level: L2's ticket in [layers](layers.md) proves that a rule rises to its level, whichever of the two lands first. Two more hand-overs work the same way:

- **The first ticket in which `proctor packs` can show a real rule on trial proves `; on trial:`** and the rule's slug in the `here` line. That's C1's ticket, in the `core` block.
- **The first ticket that adds a rule whose design gives it a "waiting" line builds the line and proves it through `proctor check`**: the rule doesn't run, the run isn't an error, and the line says what it needs. A design may also say that a rule on trial with an unmet need simply doesn't run, and prints nothing.

## Turning it on

- **In other repositories.** Upgrade proctor on every machine and in CI first: an older proctor stops on a `[packs]` table, with "unknown top-level key", which is the existing rule doing its job. That goes for the hooks too. An agent whose installed proctor is older is refused its searches and edits in a repository that adds `[packs]`, because the hook reads the same file and calls it broken. `[packs]` belongs in a repository's file only: a person's own user configuration holds gates and nothing else. Run `proctor packs` to see what applies. Start a pack at `level = "report-only"`, read the findings for about a week, and raise the level if fewer than one finding in ten is a false alarm. That's the bar the limits design set, applied to a pack.
- **In proctor's own repository.** Later than usual, and that's deliberate. The accepted designs say proctor turns each rule on in its own repository in the ticket that adds it. But agents working on proctor are gated by the *released* proctor, and a released proctor that doesn't know `[packs]` would call the whole file broken and refuse their tool calls. So proctor's own `.proctor/config.toml` gets a `[packs]` table only after a release that understands it is the one installed. Until then it keeps its `[rules]` lines, which work exactly as before.

## The work

Each ticket lists the behaviours above that it must prove.

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Packs.** Each rule gets its pack, its recommended level and its edition. The `[packs]` table, added to the one list of permitted top-level keys so the hooks accept it. The level of one rule, the two notes, `proctor explain <pack>`. The unknown-key error joins its list for three tables, and the two existing tests that assert its words change with it. Not the "waiting" line: no rule here can use it | The four rules of the limits design (#28 to #31), so each rule is touched once |
| 2 | **`proctor packs`.** The list, `here`, and the `found` line of `core` | 1 |
| 3 | **proctor's own repository** swaps its `[rules]` lines for `[packs] core` | a release that holds 1 and 2, installed |

No ticket needs a new dependency, and none touches the release flow. A ticket that finds it wants a crate stops and reports.

The coordinator (the maintainer's lead agent, which alone may change these files) makes these edits when the design is accepted:

- **`docs/foundations.md`, the entry-point table.** `explain <rule>` becomes `explain <rule or pack>`, and the same row gains `packs`: human text, read-only, for the maintainers of the repository that uses proctor.
- **`docs/foundations.md`, Scope rule 3.** After `proctor init`: "`proctor packs` shows what a repository could switch on. It never writes."
- **`docs/foundations.md`, Scope rule 4.** The list of what a repository configures gains "which packs are on, at which ceiling, and reviewed at which edition".
- **`docs/foundations.md`, Rule and language decisions.** Two lines. "A rule is in one pack, and never changes pack, edition, name or recommended level. A rule that joins a pack after the edition a repository reviewed runs `report-only` there until the repository moves `reviewed` on." And: "proctor's own configuration can use a new configuration table only after a release that knows the table is installed."
- **`docs/foundations.md`, Docs site: no edit.** "Each rule carries a `since` field" stays as it is. `since` is the release a rule first shipped in, for the documentation. An edition is a different fact, and the two don't replace each other.
- **[The check engine](check-engine.md).**
  - "Every rule is `off` until a repository names it" becomes "until a repository names it or switches on its pack; a rule that joins a pack later runs `report-only` until the repository has reviewed it".
  - The list of permitted top-level keys gains `[packs]`.
  - § Explaining a rule gains the pack form, and the facts printed above a rule's explanation.
  - § Proctor checks proctor gains the exception from "Turning it on" above.
  - "For the implementer" gains the three new facts of a rule.
- **[Limits, flags and sleeps](limits-flags-and-sleeps.md).**
  - "The recommended level is advice, written in each rule's explanation" becomes "a fact that proctor holds for each rule; a pack uses it as that rule's level".
  - In "Turning the rules on", "proctor never turns a rule on by itself" becomes "proctor never runs a rule above `report-only` by itself; in a pack that's switched on, a rule that joins later runs `report-only` until the repository has reviewed it (packs)".
  - The line about proctor's own repository gains the same exception as the check engine's.
- **[Pattern rules](pattern-rules.md).** In "A rule that does not run", "a rule that is `off`, or that the repository does not name" becomes "a rule that doesn't run: off by `[rules]`, or in no pack that is on". In the same paragraph, "when no rule is on, no comment is read at all" becomes "when no rule runs", and "While any rule is on" becomes "While any rule runs", with this design's meaning of "runs".

## Not in this design

- **The `layers` pack.** It's in [layers](layers.md), which builds on this design.
- **The `database` pack.** It's in [data access](data-access.md).
- **The `http` pack.** It's in [a stack trace in a response](stack-trace-in-response.md).
- **The `domain-model` pack.** It's in [a layer's role, and M1](layer-keyed-rules.md).
- **The `complexity` pack.** It's in [size limits](size-limits.md).
- **An `event-sourcing` pack.** Deferred by the maintainer's decision. It needs a design of its own.
- The other packs the research names, and `no-config-secret-in-code`. (That candidate is now S1 `no-hardcoded-secret`: [values and secrets](values-and-secrets.md).)
- A trial for a rule's new language or new form. (Java in the `layers` pack has one: [Java imports](java-imports.md).)
- Packs that a repository defines itself.

## Questions for the maintainer

**Ruled, 2026-12-12.** The maintainer took the recommended answer to all three. They stay here as the record of what was asked. Nothing in this design is open.

1. **Does a rule that joins a switched-on pack run `report-only` by itself, or stay off until someone moves `reviewed`?** It's the one place where proctor starts running something nobody named, and it rewrites a sentence in the limits design and one in the check engine design. Recommended: `report-only`. It can't fail a build or reach an agent, and it's the only way the trial happens without each repository remembering to start it.
2. **Is `reviewed`, as an edition number, worth a second key on every pack line?** Without it, either an upgrade can fail a build, or a pack is frozen at the day it was switched on. An edition is a plain count that a ticket can write down, so it needs nothing from the release flow. Recommended: keep it.
3. **One wording for people and agents, in `proctor packs`?** The command has one output. Its last line says that a maintainer switches a pack on and that an agent shows the list. The cost: that line names `.proctor/config.toml` to an agent, which the `agent` format of a finding never does. Here the agent is told what not to do with a list it can already read, and a finding's rule is about not offering a way out of a finding. Recommended: one wording. A second one is a second text to keep true. ([Layers](layers.md) asks the same of `proctor layers draft`.)
