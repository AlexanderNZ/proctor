# #118: Values 4: V2 no-float-literal-equality

Issue: https://github.com/AlexanderNZ/proctor/issues/118

## Parent

`docs/design/values-and-secrets.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 4 of `docs/design/values-and-secrets.md` § The work:

> **V2 `no-float-literal-equality`**, in Rust, Java, TypeScript, TSX and C#, likewise

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
