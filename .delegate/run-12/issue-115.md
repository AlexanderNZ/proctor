# #115: Values 2a: S1, the named form

Issue: https://github.com/AlexanderNZ/proctor/issues/115

## Parent

`docs/design/values-and-secrets.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 2a of `docs/design/values-and-secrets.md` § The work:

> **S1, the named form**, in Rust, Java, TypeScript, TSX and C#: the places, the name test, the eight filters, the fallback form, `skips_test_code`, the Rust test attributes, examples, explanation, the next edition of `core`, the counts of § What S1 needs, tests 1 to 7

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- values-and-secrets ticket 1 (#114)
