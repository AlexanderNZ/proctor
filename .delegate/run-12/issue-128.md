# #128: Domain model 2: M1 no-public-setter-on-value-equal-class

Issue: https://github.com/AlexanderNZ/proctor/issues/128

## Parent

`docs/design/layer-keyed-rules.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 2 of `docs/design/layer-keyed-rules.md` § The work:

> **M1 `no-public-setter-on-value-equal-class`,** in Java, TypeScript, TSX and C#: the rule, its examples, its explanation, the `domain-model` pack at edition 1 and its block in `proctor packs`. Tests 1 to 3 and 5 to 7, test 4 with M1 on, and the speed guard's change (test 10). A `### Consumer impact` entry: a new pack name, which an older proctor refuses, and a new block in `proctor packs` for scripts that read it

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- layer-keyed-rules ticket 1 (#127)
