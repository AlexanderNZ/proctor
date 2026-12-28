# #100: Languages 1: A rule's languages

Issue: https://github.com/AlexanderNZ/proctor/issues/100

## Parent

`docs/design/language-rules.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/language-rules.md` § The work:

> **A rule's languages.** The `languages:` part of `proctor explain <rule>` and `proctor explain <pack>` for pattern rules, from their patterns; the explanation test (test 5); test 6; the trial filter by language in the note and in `proctor packs`, proved one level down with a unit-test registry, as packs.md ticket 1 proved the trial; the snapshots that change with them

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
