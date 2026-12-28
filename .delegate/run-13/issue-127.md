# #127: Domain model 1: role, and rules that key on it

Issue: https://github.com/AlexanderNZ/proctor/issues/127

## Parent

`docs/design/layer-keyed-rules.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/layer-keyed-rules.md` § The work:

> **`role`, and rules that key on it.** The key, its word list with `domain`, the default by name, the two rows of "The map itself", and the key in the list of a layer's permitted keys. The role filter in `check::find`: a rule whose registry entry names a role runs only on the files of the layers that have it. The two rows of "A rule that would see nothing" for such a rule. Tests 4, 8 and 9. A `### Consumer impact` entry in `CHANGELOG.md`: a new key of a layer, which an older proctor refuses

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
