# #60: Layers 15: the draft's marks, and the names in proctor explain layers

Issue: https://github.com/AlexanderNZ/proctor/issues/60

## What to build

The last part of ticket 5 in `docs/design/layers.md` § The work: the two `# review:` marks on a `may-import` entry (§ Bootstrapping a repository, "Two marks on an entry, and only two"). The cycle mark uses L2's definition of an arrow on a cycle and its way of spelling the way back. The naming mark uses the fixed list of folder names, matched as whole folder names in any letter case, with the final layer names printed. An entry with both gets both, in that order, joined by `; `. A marked arrow stays in its list. `proctor explain layers` prints the fixed list.

## Acceptance criteria

- [ ] Test 10: the naming mark appears for each pair on the fixed list, in any letter case, and for no other pair. An arrow with both marks has both, joined by `; `.
- [ ] Test 2: saved as a repository's `[layers]`, with the `layers` pack on, a draft of two or more layers gives no configuration error and no L1 finding, and its L2 findings are exactly the arrows it marked as on a cycle.
- [ ] The L2 halves of tests 6 and 9 pass.
- [ ] The test 4 snapshot holds the marks. `proctor explain layers` prints the fixed list of names, and its output test changes with it.

## Blocked by

- #56
- #59

