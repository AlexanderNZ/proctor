# #36: Packs 1: each rule knows its pack, recommended level and edition

Issue: https://github.com/AlexanderNZ/proctor/issues/36

## What to build

The first slice of `docs/design/packs.md` (accepted 2026-12-12): each rule knows its pack, its recommended level and its edition, and `proctor explain <rule>` says so. Every rule built so far is in the pack `core`, edition 1. Recommended levels: R1 `no-swallowed-error` `required` (packs.md sets it), and the four limits rules the levels their design gives (R7a `flagged`, R7b `required`, F2 `flagged`, F7 `flagged`). The three `allow` rules are in no pack.

## Acceptance criteria

- [ ] `proctor explain <rule>` prints the line packs.md gives (`pack: core (edition 1); recommended level: …`) above the explanation, for each of the five rules; the `allow` rules print the line packs.md gives for them.
- [ ] An explanation that states a recommended level in prose stops doing so; the registry is the one place for the fact (snapshot tests change with it).
- [ ] The facts are checked once: a test fails when a rule has no pack, no recommended level or no edition.
- [ ] No behaviour of `proctor check` changes: a repository with `[rules]` only gets byte-identical output.

## Blocked by

None (can start immediately).


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
