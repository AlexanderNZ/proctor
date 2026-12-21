# #88: Java 4: L2 follows Java imports

Issue: https://github.com/AlexanderNZ/proctor/issues/88

## Parent

#75

## What to build

Ticket 4 of `docs/design/java-imports.md` § The work. L2 `no-layer-cycle` follows Java imports, with the two passes of § The trial: while Java is on trial, L2 judges the arrows of the languages that aren't on trial at the rule's level, then all the arrows, and gives the findings that only the second pass finds at `report-only`. A Java import can never make a Rust or TypeScript finding fail a build.

Adds the row to `docs/design/layers.md` § Speed, measured on the benchmark repository, whose Java half already imports by package.

## Acceptance criteria

- [ ] Test 4: L2 finds a cycle closed only through a Java import, and a cycle that needs both a Java and a TypeScript arrow.
- [ ] Test 5 for L2: at `reviewed = 3` a cycle closed only by a Java arrow fails no build, and the note names `no-layer-cycle for Java`; at `reviewed = 4` it's `required`.
- [ ] Test 7: a row in the § Speed table. A hook call is within 50 ms, and `check` is within 2.0 times `core` only.
- [ ] The three gates pass.

## Blocked by

- #87

