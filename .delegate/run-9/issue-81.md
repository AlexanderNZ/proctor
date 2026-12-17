# #81: Aliases 3: L1 and L2 follow TypeScript path aliases

Issue: https://github.com/AlexanderNZ/proctor/issues/81

## What to build

Ticket 3 of `docs/design/ts-aliases.md` § The work. Wire the reader and the resolver into the boundary pass, so L1 and L2 judge an aliased import as they judge a relative one. Replace the row "a `tsconfig*.json` with a `\"paths\"` key over a file in a layer" of `docs/design/layers.md` § A rule that would see nothing with the rows of `docs/design/ts-aliases.md` § When proctor can't read it. Add an aliased tree to the TypeScript example repository, a `tsconfig.json` with `\"@/*\"` to the benchmark repository's TypeScript half, a row to the § Speed table of `layers.md`, and the changelog entry with the consumer impact (§ Consumer impact).

## Acceptance criteria

- [ ] Tests 3, 4, 5 and 7 of § How we'll know it works.
- [ ] Each row of § When proctor can't read it exits 2, names the file and what's wrong, and no message says how to switch a rule off. A rule on trial never stops the run.
- [ ] `CHANGELOG.md` § Unreleased names the new findings for a repository whose `tsconfig` sets only `baseUrl`.
- [ ] The speed row is within the budgets (hook call 50 ms, `check` 2.0 times `core` only), and names the machine.
- [ ] The three gates pass.

## Blocked by

- #80
