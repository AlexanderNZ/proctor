# #54: Layers 7: L1 no-undeclared-layer-import, in Rust and TypeScript

Issue: https://github.com/AlexanderNZ/proctor/issues/54

## What to build

Ticket 2 in `docs/design/layers.md` § The work, without the guards and notes (Layers 8) and the benchmark script (Layers 3). The `layers` pack at edition 1, the boundary rule kind, and L1 `no-undeclared-layer-import` in Rust and TypeScript, at recommended level `required` (§ L1).

The boundary kind works as § Speed says: one pass collects the imports of each checked file (the readers of Layers 5 and 6), and one pass judges them against the map. L1 flags an import in a checked file of layer A whose target is in layer B, where B isn't A and isn't in A's `may-import` (never, when the list is `"any"`), and an import whose target is in no layer, whatever the list says. Its findings name their layers or file through the gaps of Layers 4, with the words and agent words of § L1. The fingerprint is the check engine's: the rule, the file, the enclosing function and the import's path or string.

## Acceptance criteria

- [ ] The example test of § How boundary rules are tested runs an example repository for Rust and for TypeScript with its `config.toml`. The flagged lines are exactly the lines marked `// proctor: expect`. The repositories hold each marked line and each near miss that § How boundary rules are tested lists for L1, L1 in Rust and L1 in TypeScript, and each form of "What proctor reads".
- [ ] Test 2 of that section: `proctor check` on a copy reports every marked line with its layers named, and exits 1. With each marked statement deleted whole, it reports nothing and exits 0.
- [ ] Test 4: each output format has a snapshot of one L1 finding, and the `agent` snapshot holds no `allow` and no `.proctor`.
- [ ] Test 5: an `allow` with a reason on a marked line suppresses that finding, and the summary counts it.
- [ ] Test 6: a file under `check.exclude` is never the source of a finding, and an import of it, or of a `.js` file, is still judged by its path.
- [ ] `proctor explain no-undeclared-layer-import` prints `pack: layers (edition 1); recommended level: required`, and `proctor explain layers` prints the pack.
- [ ] `proctor packs` prints the `layers` block after `core`, with the fixed `found` line `not counted yet`, and its snapshot changes with it.
- [ ] The first row of the § Speed table, measured on the benchmark repository of Layers 3: a hook call inside 50 ms, and `check` with `core` and `layers` at most 2.0 times `core` only. The row names the machine. A failed budget is a stop-and-report.
- [ ] No new dependency.

## Blocked by

- #51
- #52
- #47
- #48
- #49

