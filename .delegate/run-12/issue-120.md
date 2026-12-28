# #120: Database 1: The database pack, and D1 no-query-in-loop with mark 3

Issue: https://github.com/AlexanderNZ/proctor/issues/120

## Parent

`docs/design/data-access.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/data-access.md` § The work:

> **The `database` pack, and D1 `no-query-in-loop` with mark 3,** in Java, TypeScript, TSX and C#. The pack's entry in `PACKS`, its block in `proctor packs` and its snapshot, `proctor explain database`. D1's loop and lambda shapes, the header rule, one finding per chain, the page forms that a repository read can carry (`PageRequest.of(..)`, an object with a `skip` or `offset` key), the Mockito exclusion, and mark 3 built with `imported`. The engine change of `call_of_method_word` for Java, C# and Rust, with its unit tests (§ D1, "One read, one finding"). D1 claims no Rust yet: Rust has no mark 3, so its Rust pattern arrives with mark 2 in ticket 3. The changelog entry, with a `### Consumer impact` line: nothing changes until a repository switches `database` on, and every proctor that reads the repository (hooks and CI) must be upgraded before the `[packs]` line names it

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
