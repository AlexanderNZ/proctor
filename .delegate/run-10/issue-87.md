# #87: Java 3: L1 follows Java imports

Issue: https://github.com/AlexanderNZ/proctor/issues/87

## Parent

#75

## What to build

Ticket 3 of `docs/design/java-imports.md` § The work. L1 `no-undeclared-layer-import` follows Java imports:

- the roots and the resolver wired into the boundary pass;
- edition 4 of the `layers` pack, at which Java joins L1 and L2, with no new rule;
- a Java example repository for L1;
- the trial through the built binary;
- Java imports in the count line, and the stderr note naming only C# (`N C# files are in layers; L1 and L2 don't follow their usings yet`);
- the row of "A rule that would see nothing" counts Java imports;
- the changelog, including that a `[rules]` line gives Java findings at its level.

Full names in the code are ticket 5, not this one.

## Acceptance criteria

- [ ] Test 3 of § How we'll know it works for imports: marked lines (an import of a layer not on the list; a nested type; a static import; a wildcard of a package in a forbidden layer; an import of a file in no layer) and near misses (a library; the name in a comment, in a string and in Javadoc text; a type of the file's own package with no import).
- [ ] Test 5 for L1: at `reviewed = 3` the Java findings are `report-only` and the Rust and TypeScript ones keep their level; the note names `no-undeclared-layer-import for Java`; at `reviewed = 4` they're `required`; a `[rules]` line gives its level. `proctor packs` shows the language on trial.
- [ ] Test 6: the count line counts Java imports, and the note names only C#.
- [ ] A Java-only repository with L1 on runs, and doesn't stop, when an import leads to a file.
- [ ] The three gates pass.

## Blocked by

- #85
- #86

