# #102: Languages 3: J2 no-unsafe-double-checked-locking

Issue: https://github.com/AlexanderNZ/proctor/issues/102

## Parent

`docs/design/language-rules.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 3 of `docs/design/language-rules.md` § The work:

> **J2** `no-unsafe-double-checked-locking`, with the binding order of § How a pattern ties two names

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- language-rules ticket 1 (#100)
