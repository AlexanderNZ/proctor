# #79: Aliases 1: the tsconfig reader

Issue: https://github.com/AlexanderNZ/proctor/issues/79

## What to build

Ticket 1 of `docs/design/ts-aliases.md` § The work. A pure function, with unit tests, that reads the governing `tsconfig.json` of a folder (the nearest one in the folder or above, among the files git would commit) and its `extends` chain, and returns `compilerOptions.paths` and `compilerOptions.baseUrl`, each with the folder it resolves against. No rule uses it yet.

Strict JSON only, with `serde_json` (maintainer, 2026-12-17): no new dependency.

## Acceptance criteria

- [ ] Test 1 of § How we'll know it works: `paths`, `baseUrl`, `${configDir}`; `extends` as a string and as a list, relative and into a package (a package base adds nothing); an inherited `paths` replaced whole; relative paths against the file that wrote them; a circular chain and a missing relative base are errors the caller can name.
- [ ] A file that isn't valid JSON (comments, trailing commas) is an error that names the file and says what's wrong.
- [ ] Unit tests of the pure function; the three gates pass.

## Blocked by

- #78 (the design text on `main`)
