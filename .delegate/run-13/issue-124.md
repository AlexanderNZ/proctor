# #124: Database 5: D3 no-unbounded-variable-length-path

Issue: https://github.com/AlexanderNZ/proctor/issues/124

## Parent

`docs/design/data-access.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 5 of `docs/design/data-access.md` § The work:

> **D3 `no-unbounded-variable-length-path`,** edition 3, in all five. It needs no list

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- data-access ticket 4 (#123)
