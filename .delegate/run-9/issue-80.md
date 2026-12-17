# #80: Aliases 2: the alias resolver

Issue: https://github.com/AlexanderNZ/proctor/issues/80

## What to build

Ticket 2 of `docs/design/ts-aliases.md` § The work, § Resolving an alias. A pure function, with unit tests: given an import string that isn't relative, the reader's output of Aliases 1, and the files git would commit, it returns the target file or none, by TypeScript's order: `paths` (longest prefix before `*` wins; a pattern with no `*` matches only itself; targets in order, each resolving as a relative import does today), then `baseUrl`, else no target. A target in `node_modules` or one that names no committed file is a library: no target. No rule uses it yet.

## Acceptance criteria

- [ ] Test 2 of § How we'll know it works: longest prefix wins; a pattern with no `*`; targets in order, the first committed one wins; a target in `node_modules` is a library; `baseUrl` after `paths`; a relative import is never touched.
- [ ] The relative-import resolution is the existing one, not a copy (one rule, one place).
- [ ] The three gates pass.

## Blocked by

- #79
