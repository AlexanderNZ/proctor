# #121: Database 2: The shared import gates

Issue: https://github.com/AlexanderNZ/proctor/issues/121

## Parent

`docs/design/data-access.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 2 of `docs/design/data-access.md` § The work:

> **The shared import gates.** The engine part that question 6 picks, with a unit test of the merge (a shared entry used by a rule, a clash, a shared file that doesn't parse and the error that names it); the files `src/rules/no_query_in_loop/imports/<language>.yml` with one `utils` entry for each library; the shared explanation section `imports.md`

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- data-access ticket 1 (#120)
