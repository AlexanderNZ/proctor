# #122: Database 3: D1's mark 2, the libraries' read calls

Issue: https://github.com/AlexanderNZ/proctor/issues/122

## Parent

`docs/design/data-access.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 3 of `docs/design/data-access.md` § The work:

> **D1's mark 2, the libraries' read calls,** in all five languages, Rust included, the read text with its write words, and the page forms that ride on a library read: text with `OFFSET`, `FETCH NEXT` or `LIMIT` and a parameter, `setFirstResult(..)`, `Skip(..)`, TypeORM's `.skip(..)` and Diesel's `.offset(..)`

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- data-access ticket 1 (#120)
- data-access ticket 2 (#121)
