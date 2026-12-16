# #59: Layers 14: the draft's nested roots, aliased TypeScript and Java and C#

Issue: https://github.com/AlexanderNZ/proctor/issues/59

## What to build

The second part of ticket 5 in `docs/design/layers.md` § The work (§ Bootstrapping a repository): what the draft does with a source root inside a layer's folder, with TypeScript under a `tsconfig*.json` that sets `"paths"`, and with Java and C# files.

## Acceptance criteria

- [ ] A source root inside a layer's folder (`src/web/src/`, or `packages/` over `packages/orders/src/`) goes under that layer's `except`, so no file is in two layers (the rest of test 7).
- [ ] A TypeScript file under a `tsconfig*.json` with `"paths"` makes no folder a layer. Where a drafted folder holds some of them beside files that count, the layer gets one `except` glob for each TypeScript ending present, in byte order, from the folder the design names. The `# review: <path> sets "paths", …` line appears once for each such file, in byte order.
- [ ] A TypeScript repository whose one `tsconfig.json` sets `"paths"` gets the three fixed lines, that review line, and no table.
- [ ] The `# review: N Java and C# files aren't in this draft. …` line, with its singular form.
- [ ] Test 9, without its L2 half: saved as the map, with `layers` on, the draft gives no configuration error and no L1 finding, except the one L1 finding for a relative import of a left-out TypeScript file.

## Blocked by

- #58

