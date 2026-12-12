# #34: F7: the TypeScript forms that depend on an import check a large file in linear time

Issue: https://github.com/AlexanderNZ/proctor/issues/34

## What to build

F7 `no-sleep-to-wait` takes far too long on large TypeScript files. On a 2,000-file Java and TypeScript monorepo, `proctor check` took 69 seconds, and F7 alone took 66 of them (R1 took 1.7 seconds on the same files). The cause is the forms that depend on an import: `setTimeout(ms)` from `node:timers/promises`, also under another name. For each call in a file, the pattern searches the whole file for that import, so the cost grows with calls times file size. The repository's largest test files are 100 to 270 KB.

Make those forms read the file's imports once per file, not once per call, so F7's cost grows with the size of the file. What F7 flags must not change: the design is `docs/design/limits-flags-and-sleeps.md`, section F7.

## Acceptance criteria

- [ ] A test generates a large TSX file (at least 250 KB, with many calls and the `node:timers/promises` import) and shows that F7 on it takes no more than a small, stated multiple of R1's time on the same file. The test fails on the current pattern (show the red run).
- [ ] Every F7 example in every language still passes the example test, and each form the design lists still fails the example test when it is removed from the pattern.
- [ ] `proctor check` on a repository with a renamed import (`import { setTimeout as sleep } from "node:timers/promises"`, then `sleep(10)`) still reports it.

## Blocked by

None (can start immediately).


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
