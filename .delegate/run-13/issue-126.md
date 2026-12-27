# #126: HTTP 1: H1 no-stack-trace-in-response

Issue: https://github.com/AlexanderNZ/proctor/issues/126

## Parent

`docs/design/stack-trace-in-response.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/stack-trace-in-response.md` § The work:

> **H1 `no-stack-trace-in-response`,** in Java, TypeScript, TSX, C# and Rust: the rule, its examples, its explanation, the `http` pack at edition 1 and its block in `proctor packs`, the speed guard's new shapes, tests 1 to 7, and a `### Consumer impact` entry in `CHANGELOG.md`: a new pack name, which an older proctor refuses, and a new block in `proctor packs` for scripts that read it

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
