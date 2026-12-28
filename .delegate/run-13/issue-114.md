# #114: Values 1: Test paths

Issue: https://github.com/AlexanderNZ/proctor/issues/114

## Parent

`docs/design/values-and-secrets.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/values-and-secrets.md` § The work:

> **Test paths.** The default list, `check.test-paths` (added to it) and `check.drop-test-paths` (taken from it, each entry a glob of the default list), and `skips_test_code` in `RuleSpec`, false for every existing rule. The globs compile through `paths::compile_globs`, so they mean exactly what `check.exclude` means (a leading `./`, `/` between folders, letter case as written). A test over `REGISTRY` compiles the default list, so a bad default is a defect in proctor, and fails if a boundary rule sets `skips_test_code`: a boundary rule reads imports across files and doesn't use it. `proctor explain` and the SARIF help print the line. The unknown-key error of `[check]` lists the new keys. Proved with a unit-test registry; S1 is the first real user

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
