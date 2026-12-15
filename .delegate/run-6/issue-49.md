# #49: Layers 6: the TypeScript import reader

Issue: https://github.com/AlexanderNZ/proctor/issues/49

## What to build

The TypeScript and TSX reader that L1, L2 and L3 use (`docs/design/layers.md` § What "depends on" means, the TypeScript row, and § L3's TypeScript row). A pure function: given a `.ts`, `.mts`, `.cts` or `.tsx` file's path, its text and the list of files git would commit, it returns each import with the position and text of its string, whether it is type-only, and its target file or none. No rule uses it yet. It's proven by unit tests of the function.

## Acceptance criteria

- [ ] It reads `import … from "x"`, `import "x"`, `export … from "x"`, `import x = require("x")`, and `import("x")` and `require("x")` when `x` is written out as a string. A computed `import(x)` and the same words in a comment or a string aren't read.
- [ ] Only a relative `x` (`./`, `../`) has a target, resolved against the importing file's folder, as the first of these that exists: `x` as written, when it ends as a TypeScript or JavaScript file does (`./order.js` is `order.js` when that file exists, even beside an `order.ts`); then `x.ts`, `x.tsx`, `x.mts`, `x.cts`, `x.d.ts`, and `x/index` with one of those endings (an ending of `.js`, `.jsx`, `.mjs` or `.cjs` on `x` is read as its TypeScript twin); then `x` with `.js`, `.jsx`, `.mjs` or `.cjs` added. A file of any other kind (a stylesheet, a JSON file) is never a target.
- [ ] `import type …` and `export type … from` are type-only. A line that mixes the two (`import { type A, b }`) isn't.
- [ ] A unit test covers each form, each step of the resolution, `./order.js` naming `order.ts`, a target that is `x/index.mts`, a non-relative import, and a stylesheet import, in TypeScript and in TSX.

## Blocked by

None (can start immediately).

