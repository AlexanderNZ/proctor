# #55: Layers 8: L1 says what it can't see

Issue: https://github.com/AlexanderNZ/proctor/issues/55

## What to build

The rest of ticket 2 in `docs/design/layers.md` § The work: the rows of "A rule that would see nothing" that L1 meets, and the lines on stderr from § What proctor can't see. Each row is checked for a rule that runs because the repository asked for it, and not for a rule that `[rules]` turns `off`.

## Acceptance criteria

- [ ] Each of these exits 2 when L1 runs, and the message names the file and the key: `[layers]` is missing or has fewer than two layers; across all the layers together, not one import in a Rust or TypeScript file leads to a file; a `tsconfig*.json` with a `"paths"` key sits in the folder of a TypeScript file that's in a layer, or in a folder above it. proctor looks for the key's name in the file's text and reads nothing else from it, and `check.exclude` doesn't apply to it.
- [ ] With L1 `off` in `[rules]`, none of these rows is checked. Test 4 of "The pack's own behaviour": a pack that's on with every one of its rules `off` needs no `[layers]` table.
- [ ] The import count line, on stderr, in the words of § What proctor can't see: `proctor: N imports: N to another layer, N inside one layer, N to no layer, N not followed`.
- [ ] The Java and C# line, when a Java or C# file is in a layer, and the Rust crates line, when the Rust files in layers sit under more than one `src/` folder (a file in `src/bin/` isn't counted), each in the design's words.
- [ ] Test 5 for these three lines: none is printed with `--format agent`.
- [ ] No message tells the reader to switch a rule off.

## Blocked by

- #54

