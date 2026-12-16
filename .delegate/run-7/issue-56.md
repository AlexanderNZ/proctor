# #56: Layers 9: L2 no-layer-cycle, in Rust and TypeScript

Issue: https://github.com/AlexanderNZ/proctor/issues/56

## What to build

Ticket 3 in `docs/design/layers.md` § The work. L2 `no-layer-cycle`, `layers` edition 2, recommended level `required` (§ L2). An arrow runs from layer A to layer B when an import in a checked file of A has its target in B. An arrow on a cycle is flagged once, at its first import (by file path, then line), with the shortest way back (the first by layer name when two are equally short). A two-layer cycle gives two findings. L2 doesn't read `may-import`. `import type` and `export type … from` make no arrow, and a mixed line does. The fingerprint is the rule and the two layer names only.

This ticket proves the trial through `proctor check`. C1 (#41) may give `core` its edition 2 first, but C1 is `report-only`, so only L2 can show a rule that rises to its level when `reviewed` moves on.

## Acceptance criteria

- [ ] The example repositories for Rust and TypeScript hold the marked lines of § How boundary rules are tested (a cycle through three layers, a cycle whose every arrow is on a `may-import` list, a cycle with L1 off) and its near misses (a one-way arrow, a TypeScript circle closed only by `import type`). The example test passes.
- [ ] An import that isn't on a list and closes a cycle carries an L1 and an L2 finding, and each needs its own `allow`.
- [ ] Test 1 of "The pack's own behaviour": with `layers` reviewed at 1, L2 is on trial. Its findings aren't printed, they're in the log, and the exit code is 0. The stderr note names the rule, both editions and `--include-report-only`. With `reviewed` at 2, L2 runs at `required` and the exit code is 1.
- [ ] Test 2: a `[rules]` line beats the pack for L2 on trial, also with `off`, and the note stops listing it.
- [ ] Test 8: with `layers` reviewed at 1, L1 `off` in `[rules]` and no `[layers]` table, L2 doesn't run. The run isn't an error, the trial note names L2, and no other line names it.
- [ ] Test 5 for the trial note: it isn't printed with `--format agent`.
- [ ] Each format's snapshot of one L2 finding, and a row in the § Speed table.

## Blocked by

- #55

