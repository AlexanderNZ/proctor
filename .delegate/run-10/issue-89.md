# #89: Java 5: full names in Java code

Issue: https://github.com/AlexanderNZ/proctor/issues/89

## Parent

#75

## What to build

Ticket 5 of `docs/design/java-imports.md` § The work (§ Full names in the code). L1 and L2 follow a dotted name in a Java file's code, as an import is followed, when its first part is the first part of a package that a checked Java file declares, and it resolves to a committed file.

## Acceptance criteria

- [ ] A marked line in the Java example repository: a full name of a type in a forbidden layer, written in the code with no import.
- [ ] A near miss: a variable whose name is the first part of a package, where no file matches.
- [ ] A full name in a comment or a string isn't followed.
- [ ] The three gates pass.

## Blocked by

- #87

