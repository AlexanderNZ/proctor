# #117: Values 3: V1 no-return-null-collection

Issue: https://github.com/AlexanderNZ/proctor/issues/117

## Parent

`docs/design/values-and-secrets.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 3 of `docs/design/values-and-secrets.md` § The work:

> **V1 `no-return-null-collection`**, in Java, TypeScript, TSX and C#, with its examples, its explanation, the next edition of `core` and its speed-guard lines, tests 1, 2, 3, 5, 6, 7

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
