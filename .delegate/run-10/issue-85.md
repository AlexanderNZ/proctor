# #85: Java 1: the source roots and the import resolver

Issue: https://github.com/AlexanderNZ/proctor/issues/85

## Parent

#75

## What to build

Ticket 1 of `docs/design/java-imports.md` § The work. Two pure functions, with unit tests, and no rule uses them yet:

- **The source roots**: from each checked Java file's path and its `package` line, the folder less the package's path (§ Where a package's folders start). No root from a file whose folder doesn't end in its package's path, or from a file with no package.
- **The import resolver**: for an import name (plain, `static`, wildcard), the roots and the committed files, the target (§ Resolving an import): the longest leading part of the name that is a committed `.java` file under a root; the importing file's root first, then byte order; a wildcard of a type; a wildcard of a package gives the Java files directly in its folder; otherwise no target.

No new dependency.

## Acceptance criteria

- [ ] Test 1 of § How we'll know it works: the roots, including the two cases that give none, once each, in byte order.
- [ ] Test 2: a top-level type; a nested type; `import static` of a member and of `*`; a wildcard of a type; a wildcard of a package; the importing file's root first, then byte order; a library name that ends like a committed file under no root isn't followed; no committed file is a library.
- [ ] Unit tests of the pure functions; the three gates pass.

## Blocked by

- #84 (the design text on `main`)

