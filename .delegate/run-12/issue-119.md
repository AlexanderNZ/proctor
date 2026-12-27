# #119: Values 5: V3 no-assertion-side-effects

Issue: https://github.com/AlexanderNZ/proctor/issues/119

## Parent

`docs/design/values-and-secrets.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 5 of `docs/design/values-and-secrets.md` § The work:

> **V3 `no-assertion-side-effects`**, in Java and C#, one rule in `core`, likewise; its explanation gives the reason for TypeScript and for Rust

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
