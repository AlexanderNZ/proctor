# #93: Java draft 1: projects and base packages

Issue: https://github.com/AlexanderNZ/proctor/issues/93

## Parent

#77

## What to build

Ticket 1 of `docs/design/java-draft.md` § The work. A pure function, with unit tests, that takes the Java source roots ([Java imports](docs/design/java-imports.md) § Where a package's folders start) and the package of each checked Java file, and gives each **Java project** (the folder that holds a root's `src` folder, or the root itself), its main roots and test roots (a root whose path ends in `src/test/java/`), and its **base package**: the longest common run of leading parts of the packages of the files of its main roots. No command uses it yet.

## Acceptance criteria

- [ ] Test 1 of § How we'll know it works: one root; a main and a test root of one project, where the base comes from the main root only (a test-only package doesn't move it); two projects with different bases; files that share no first part (the unnamed package); files directly in the base; a file in a hidden folder is left out.
- [ ] Unit tests of the pure function; the three gates pass.

## Blocked by

- #92 (the design text on `main`)

