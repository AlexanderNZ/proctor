# Design: a catch of every error (C1)

Status: **accepted** 2026-12-15, for #41. The maintainer has ruled on every question in it (§ Questions for the maintainer). It adds no dependency. A change to the design is a change to this document first.

A `catch` that takes every error handles a bug the same way as the failure the code expected. This design adds one rule for it, C1 `no-catch-all`, to the `core` pack at `report-only`.

## The problem

Until 2026-12-12, R1 `no-swallowed-error` flagged two things in Java, TypeScript and C#: a handler that drops the error, and a `catch` of every error with no `throw`, whatever its body did. On a 2,000-file Java and TypeScript monorepo, most findings of the second kind did handle the error. They told the user, returned a fallback, or recorded the failure. R1 said "the error is dropped", which was false, so #35 took that case out of R1 ([pattern rules](pattern-rules.md)).

The smell didn't go away. A `catch (Exception e)` around a database call takes the `SQLException` it was written for, and also the `NullPointerException` from a bug on the line above. The user sees "That didn't go through", and nobody sees the bug. That's a real thing to know about, and it isn't "the error is dropped". It needs its own name and its own true words.

## Before and after

**Before.** A catch of every error that does something is a finding of no rule.

**After.** It's a finding of C1, at `report-only`: written to the log, shown to no agent, and printed with `--include-report-only`:

```
src/main/java/com/example/orders/OrderJob.java:41:11: report-only C1[no-catch-all] this catches every error, also the ones nobody expected; fix: catch the errors you expect, and rethrow the rest
```

## C1 `no-catch-all`

**The rule in one line:** a `catch` that takes every error and rethrows none. Recommended level: `report-only`. Pack: `core`, edition 2. Languages: Java, TypeScript and C#. Rust has no pattern (below).

| Language | Flagged | Not flagged |
|---|---|---|
| Java | a `catch` of `Exception` or `Throwable`, alone, in a multi-catch, or written as `java.lang.Exception` or `java.lang.Throwable` | a narrower type, also `RuntimeException` |
| C# | a `catch` of `Exception` (also `System.Exception` and `global::System.Exception`), with or without a name, and a bare `catch` | a narrower type; any `catch` with a `when` filter |
| TypeScript and TSX | a bare `catch { … }`, with no name for the error | `catch (e)`, whatever its body does; a promise `.catch(..)` |
| Rust | nothing | everything |

In every language, a `catch` with a `throw` anywhere in its body isn't flagged. That includes `throw;`, `throw e`, `throw new X(e)` and C#'s `x ?? throw …`. A finding starts at the `catch` keyword, and its fingerprint holds the matched `catch`, as R1's does.

**Why a bare `catch` in TypeScript, and not every `catch`.** In TypeScript every `catch` takes every error: the language has no typed `catch`. Flagging them all would flag every `try`. A bare `catch` is the one that can't even look at what it caught, so it can't tell the bug from the failure. A `catch (e)` can check `e instanceof …` and rethrow the rest. Whether it does is beyond a pattern.

**Why Rust has no pattern.** In Rust a bug is a panic, not an `Err`. The errors a function can return are in its signature, so a `match` with `Err(_) => fallback` handles errors of a type the code names. The one way to take every panic, `std::panic::catch_unwind`, is rare. It's used at exactly the places this rule's false alarms name: a thread pool, a test harness, a call across FFI. So the problem C1 checks for doesn't exist in Rust's error handling, and C1 has no Rust pattern, as R7b has none in C#. Its explanation says why. That's the existing exception in `docs/foundations.md`, so it needs no new ruling.

**R1 and C1 on one `catch`.** An empty `catch (Exception e) {}` is both: it drops the error, and it takes every error. It gets two findings, R1 and C1, and each says a true thing. The other choice, C1 skipping a body that R1 flags, would need a copy of R1's "empty, comments or logging only" shape in each of C1's three YAML files. That's a second copy of one rule. An `allow` for R1 doesn't cover C1, but C1 at `report-only` reaches no agent and fails no build, so that matters only to a repository that raises C1 by name.

**False alarms, named.** Each is a `catch` of every error that is the right code:

- **A top-level handler.** A scheduled job, a startup listener, an event listener, a `main`. An error that leaves it stops the application or loses the next run. The answer is an `allow` that says so.
- **A fallback around one call that throws for bad input.** `new URL(text)`, `JSON.parse(text)`, `Intl.NumberFormat`, `localStorage`. In TypeScript they throw errors that a `catch` can't pick out by type. The answer is an `allow`, or a narrower `try`.
- **Test code** that catches to assert on the error. The answer is the test framework's own assertion for a thrown error, or an `allow`.

**Missed, by design:**

- A type that is wide but isn't every error: Java's `RuntimeException`, a library's own base exception.
- TypeScript's `catch (e)` that never reads `e`, and a promise `.catch(() => …)` whose callback takes no error. Both are the bare `catch` in another form. Neither found anything on the monorepo below. Because C1 is `report-only`, adding them later reaches no build: a new form arrives at the rule's level, with no trial (packs.md, "The promise, exactly").
- A `throw` that is in the body but rarely runs, in one branch or in a nested function. Any `throw` counts as rethrowing.
- A C# `when` filter that is always true.
- In Rust, `catch_unwind`, and an `Err(_)` arm on a type that holds any error (`anyhow::Error`, `Box<dyn Error>`). A pattern can't see the type of an expression.

**Words.**

- Summary: "a `catch` takes every error, so a bug gets the same handling as the failure the code expected".
- Message: "this catches every error, also the ones nobody expected". Fix: "catch the errors you expect, and rethrow the rest".
- Agent message: "this `catch` takes every error, so a bug is handled like an expected failure". Agent fix: "catch only the errors you expect, and rethrow the others; if this place must catch every error, say so in your report".

## What it finds today

The forms above are the forms R1 had before #35. So proctor 0.2.0's R1, minus 0.3.0's, is C1's finding list. On the 2,000-file monorepo (2026-12-15), that's **41 findings**. One is in test code.

| Group | Java | TypeScript |
|---|---|---|
| Top-level handlers: startup and scheduled jobs, event listeners, a probe's `main` | 8 | 0 |
| A fallback value: a URL, a number format, stored settings | 0 | 16 |
| A UI action: any failure becomes an error state on screen, and nothing records it | 0 | 16 |
| A script that skips an entry already reported | 0 | 1 |

The Java eight are deliberate, and five say so in a comment. They're the first false alarm above. The sixteen UI actions are the smell in its real form. A bug in the `try` reaches the user as "That didn't go through", and reaches no log. Whether those should change is the repository's call. A rule that asks the question is the point.

That's far past the bar of one false alarm in ten that would move a rule up, and it's why C1 is `report-only`. **A recommended level never changes** (packs.md), so C1 stays there. A repository that wants it louder names it in `[rules]`.

## Its place in `core`

C1 is `core` edition 2, the first rule to join `core` after it was made. In a repository that reviewed `core` at edition 1, which is every repository that uses packs today, it runs on trial at `report-only`, and each `proctor check` prints the trial note on stderr until someone moves `reviewed` to 2. C1 needs no configuration, so it has no "waiting" line.

Because C1's level is `report-only`, the trial and its level look the same. Moving `reviewed` to 2 takes it off the note, and nothing else changes. That shapes the proofs packs.md hands over:

- **The trial, through `proctor check`.** packs.md gives these to "the ticket that first gives any pack an edition 2". C1's ticket proves every part a `report-only` rule can show: not printed, in the log, exit code 0; the note names the rule, both editions and `--include-report-only`; moving `reviewed` on takes it off the note; a `[rules]` line beats the trial, and the note stops listing it. One part it can't show: a rule that **rises** above `report-only` when `reviewed` moves on. L2's ticket in [layers](layers.md) keeps that proof, whichever lands first.
- **`; on trial:` in `proctor packs`.** packs.md gives it to "the first ticket in which `proctor packs` can show a real rule on trial". That's now C1's ticket, in the `core` block.

## How we'll know it works

Through the built binary, as the other rules are tested:

1. The example test passes in Java, TypeScript, TSX and C#. Each form in the table has a marked line: `Exception`, `Throwable`, a multi-catch and `java.lang.` in Java; a named, an unnamed, a `System.` and a `global::System.` `Exception`, and a bare `catch`, in C#; a bare `catch` in TypeScript and in TSX. Removing a form from a pattern fails the test, and the report shows one red run for each form.
2. Near misses in the good examples: a narrower type; `RuntimeException`; a catch-all with each kind of rethrow; a C# `when` filter; TypeScript's `catch (e)` and `.catch(() => null)`; the same words in a comment and in a string.
3. `proctor check` with `[rules] no-catch-all = "required"` on a copy of the bad examples reports every marked line with C1's words and exits 1.
4. The trial proofs of "Its place in `core`", each through `proctor check`, and `proctor packs` printing `; on trial: no-catch-all` in the `core` block.
5. An empty `catch (Exception e) {}` gives one R1 and one C1 finding. An `allow` that names R1 covers R1 only.
6. `proctor explain no-catch-all` prints `pack: core (edition 2); recommended level: report-only` and says why Rust has no pattern. `proctor explain core` lists C1 at edition 2.
7. proctor's own `.proctor/config.toml` moves to `reviewed = 2`, as packs.md says a ticket that adds a rule to `core` does. `proctor check --include-report-only` on proctor finds no C1 finding: proctor is Rust.

The speed guard (`tests/rule_speed.rs`) reads the registry, so it covers C1 with no edit.

## Turning it on

Nothing to do. A repository with `core` on gets C1 on trial with the release that holds it, and a note that says so. Read its findings with `proctor check --include-report-only`, then move `reviewed` to 2. The release's changelog names the new note as consumer impact.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **C1 `no-catch-all`**, in Java, TypeScript, TSX and C#: the rule, its examples, its explanation, `core` edition 2, the proofs above, and `reviewed = 2` in proctor's own configuration. #41, with its text matched to this design | #35, #39 (both done) |

The coordinator makes these edits when the design is accepted:

- **[Pattern rules](pattern-rules.md).** § Languages names C1 in Rust beside R7b in C#. The R1 note of 2026-12-12 ends with "A catch of every error is C1's question ([a catch of every error](catch-all.md))".
- **[Packs](packs.md).** The two hand-overs in "How we'll know it works" name C1's ticket, with the split above.
- **[Layers](layers.md).** Ticket 3 keeps the proof that a rule rises when `reviewed` moves on. Ticket 6 shows `; on trial:` for a rule of `layers`, and is no longer the first.

## Questions for the maintainer

**Ruled, 2026-12-15.** The maintainer took the recommended answer to each of the four. They stay below as the record of what was asked. Nothing in this design is open.

1. **The slug and code: `no-catch-all` and C1?** C takes the pack's letter, as layers.md's question 6 ruled for new rules. Recommended: yes.
2. **TypeScript: the bare `catch` only?** `catch (e)` that never reads `e`, and `.catch(() => …)`, are the same thing in other forms. They add no finding on the monorepo, and at `report-only` they can join later at no cost to anyone's build. Recommended: the bare `catch` only, as #41 says.
3. **Java: `Exception` and `Throwable` only, not `RuntimeException`?** `RuntimeException` is where most bugs live, and it's also the base of many libraries' own exceptions, which code catches on purpose. Recommended: the two only, for the same reason as question 2.
4. **Two findings on an empty catch-all, R1 and C1?** Recommended: yes. The alternative is a second copy of R1's body shape in C1.
