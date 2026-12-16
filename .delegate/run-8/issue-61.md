# #61: Layers 16: the layers block of proctor packs counts what it finds

Issue: https://github.com/AlexanderNZ/proctor/issues/61

## What to build

Ticket 6 in `docs/design/layers.md` § The work, and § The `layers` pack. The `layers` block of `proctor packs` gets its own `found` line: the number of checked Rust and TypeScript files a draft covers, the draft's number of layers, and its number of arrows on a cycle, from the code of Layers 13 to 15. With nothing to draft, it says `nothing found`. The `here` line shows `; on trial:` and the slug for a rule of `layers`.

## Acceptance criteria

- [ ] Test 7 of "The pack's own behaviour": `proctor packs` prints the `layers` block after `core`, with `; on trial:` and the slug for a rule on trial, and with its `found` line in the design's words. Its snapshot follows the registry.
- [ ] The line counts checked files, so a bad `check.exclude` now stops `proctor packs` with exit code 2. Test 9 of `docs/design/packs.md` changes with it.
- [ ] Two runs print the same bytes, and the command still writes no file.

## Blocked by

- #57
- #60

