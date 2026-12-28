# #131: Complexity 3: X2 no-deep-nesting

Issue: https://github.com/AlexanderNZ/proctor/issues/131

## Parent

`docs/design/size-limits.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 3 of `docs/design/size-limits.md` § The work:

> **X2 `no-deep-nesting`** in Rust, Java, TypeScript, TSX and C#, edition 2. Its `explain.md` and its line in `tests/explain.rs`; the registry's facts test gains X2; the speed guard's generated file gains a deeply nested function. A CHANGELOG entry. Tests 1 to 3 for X2, 7 and 8 for X2, 9 to 11, and test 4 and test 7's threshold clause for X2 if ticket 2 has landed

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- size-limits ticket 1 (#129)
