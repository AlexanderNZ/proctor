# #94: Java draft 2: the draft drafts Java

Issue: https://github.com/AlexanderNZ/proctor/issues/94

## Parent

#77

## What to build

Ticket 2 of `docs/design/java-draft.md` § The work. `proctor layers draft` drafts Java (§ Where the draft cuts):

- a layer for each package directly under a project's base, with one glob for each main root that holds it;
- the `root` layer for files directly in the base;
- one `test` layer for each test root;
- the arrows from the Java imports that L1 follows;
- the lines at the top (§ The lines at the top): the base package line, the line for Java files that give no root, the C# line, and the "nothing to draft" line;
- the existing rules for names, hidden folders, one root inside another, and the two marks, applied to Java layers too.

## Acceptance criteria

- [ ] Test 2: an example tree with the monorepo's shape (one project with a main and a test root, `domain`, `infrastructure`, two features, files directly in the base). The draft matches its snapshot, with the base line and the `root` line naming the base folder.
- [ ] Test 3: saved as the map with the `layers` pack on, the draft gives no configuration error and no L1 finding, and its L2 findings are its marked arrows, at `reviewed = 3` and at `reviewed = 4`.
- [ ] Test 4: the naming mark on `domain` → `infrastructure`, and a cycle between two features is marked.
- [ ] Test 5: a Java project beside a TypeScript layer of the same name gets labelled names, and a Java root under a drafted TypeScript folder is under that layer's `except`.
- [ ] Test 6: each new line appears when its condition holds, with its exact words, and not otherwise. A Java file whose folder disagrees with its package is in no layer and is counted.
- [ ] The three gates pass.

## Blocked by

- #93

