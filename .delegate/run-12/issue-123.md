# #123: Database 4: D2 no-sql-string-concatenation

Issue: https://github.com/AlexanderNZ/proctor/issues/123

## Parent

`docs/design/data-access.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 4 of `docs/design/data-access.md` § The work:

> **D2 `no-sql-string-concatenation`,** edition 2, in all five, with the text calls of mark 1. Proof 8: the shared file's second user is here

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- data-access ticket 1 (#120)
- data-access ticket 2 (#121)
- data-access ticket 3 (#122)
