# #129: Complexity 1: The measure kind, the complexity pack, and X1 no-long-parameter-list

Issue: https://github.com/AlexanderNZ/proctor/issues/129

## Parent

`docs/design/size-limits.md`, accepted 2026-12-26 (#99). Overview: `docs/design/book-rules.md`.

## What to build

Ticket 1 of `docs/design/size-limits.md` § The work:

> **The measure kind, the `complexity` pack, and X1 `no-long-parameter-list`** in Rust, Java, TypeScript, TSX and C#, at its default of 7, edition 1. The walk, the words with gaps, the fingerprint of name and list, the rule's `explain.md`, the threshold line of `proctor explain` without its last part (`threshold: 7 by default`), the `complexity` block of `proctor packs`. The `complexity` line in `tests/explain.rs`, beside its `core_line` helper. The registry's facts test in `src/rules/mod.rs` (`the_registry_holds_the_rules_of_core_and_layers_at_the_editions_and_levels_of_their_designs`) gains `complexity` and X1. The speed guard's generated file gains a long parameter list. A CHANGELOG entry: the new pack. Tests 1 to 3 for X1, 7 for X1 without its threshold clause, 8 for X1, 9 to 11. `tier = "strong"`: the others build on it

Codes: the `core` rules keep their working names until this ticket lands; the ticket that lands a `core` rule gives it the next free C code (`docs/design/book-rules.md` § The codes).

## Acceptance criteria

- [ ] The behaviours this row names, proved as the design's § How we'll know it works says, through the built binary and the unit tests it names.
- [ ] For a new rule: `bad` and `good` examples, `explain.md`, the speed-guard shapes and the changelog entry, as the design's § The work lists them.
- [ ] The three gates pass.

## Blocked by

- #99 (the design on `main`)
