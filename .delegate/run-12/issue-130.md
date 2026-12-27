# #130: Complexity 2: [thresholds]

Issue: https://github.com/AlexanderNZ/proctor/issues/130

## Parent

`docs/design/size-limits.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 2 of `docs/design/size-limits.md` § The work:

> **`[thresholds]`**, in the one list of permitted top-level keys; every row of "When the table is wrong"; the five-table words in the three tests that assert them; the function that computes the top of a range; the last part of the threshold line, `, from 1 to 14; a repository sets it with thresholds.no-long-parameter-list`, and the same for X2 if ticket 3 has landed. A CHANGELOG `### Consumer impact` entry: the new table, and that an older proctor and its hooks refuse the file, so upgrade everywhere first. Tests 4 to 6, and test 7's threshold clauses

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- size-limits ticket 1 (#129)
