# #41: C1 no-catch-all: a catch of every error, at report-only

Issue: https://github.com/AlexanderNZ/proctor/issues/41

## What to build

The one ticket of `docs/design/catch-all.md` (accepted 2026-12-15). C1 `no-catch-all` flags a `catch` that takes every error and rethrows none. It's in `core` at edition 2, with recommended level `report-only`, in Java, TypeScript, TSX and C#. Rust has no pattern, and the explanation says why (§ C1, "Why Rust has no pattern").

| Language | Flagged |
|---|---|
| Java | a `catch` of `Exception` or `Throwable`, alone, in a multi-catch, or as `java.lang.Exception` or `java.lang.Throwable` |
| C# | a `catch` of `Exception` (also `System.Exception` and `global::System.Exception`), with or without a name, and a bare `catch`; never one with a `when` filter |
| TypeScript and TSX | a bare `catch { … }` |

In every language, a `catch` with a `throw` anywhere in its body isn't flagged, including `throw;` and C#'s `x ?? throw …`. A finding starts at the `catch` keyword, and its fingerprint holds the matched `catch`, as R1's does. The words are in § C1, "Words".

R1's Java, TypeScript and C# patterns from before #35 held these forms (the parent of commit `aeae7fb`), so they're a starting point.

## Acceptance criteria

The tests of `catch-all.md` § How we'll know it works, through the built binary:

- [ ] 1. The example test passes in Java, TypeScript, TSX and C#, with a marked line for each form in the table. Removing a form from a pattern fails the test: the report shows one red run for each form.
- [ ] 2. The near misses of the design are in the good examples: a narrower type, `RuntimeException`, a catch-all with each kind of rethrow, a C# `when` filter, TypeScript's `catch (e)` and `.catch(() => null)`, and the same words in a comment and in a string.
- [ ] 3. `proctor check` with `[rules] no-catch-all = "required"` on a copy of the bad examples reports every marked line with C1's words, and exits 1.
- [ ] 4. The trial, through `proctor check`, with `core` reviewed at 1: C1's findings aren't printed, they're in the log, and the exit code is 0. The note names `no-catch-all`, both editions and `--include-report-only`. With `reviewed` at 2, the note no longer names it. A `[rules]` line beats the trial, and the note stops listing it. `proctor packs` prints `; on trial: no-catch-all` in the `core` block.
- [ ] 5. An empty `catch (Exception e) {}` gives one R1 and one C1 finding. An `allow` that names R1 covers R1 only.
- [ ] 6. `proctor explain no-catch-all` prints `pack: core (edition 2); recommended level: report-only` and says why Rust has no pattern. `proctor explain core` lists C1 at edition 2.
- [ ] 7. proctor's own `.proctor/config.toml` moves to `reviewed = 2`. `proctor check --include-report-only` on proctor finds no C1 finding.
- [ ] The snapshots that list the registry change with it, and `CHANGELOG.md` § Unreleased names the new trial note as consumer impact.

## Blocked by

None (can start immediately). #35 and #39 are done.

