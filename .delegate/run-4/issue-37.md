# #37: A speed guard for every pattern rule

Issue: https://github.com/AlexanderNZ/proctor/issues/37

## What to build

A speed guard for every pattern rule, so a rule whose cost grows faster than the size of a file is caught in proctor's own tests, not in a user's repository. #34 found F7 taking 66 of 69 seconds on a large monorepo; no test noticed.

For each rule and each language it has patterns for, run it on a large generated file in that language (with the shapes the rule reads: calls, catches, loops, imports), and compare its time with the other rules on the same file.

## Acceptance criteria

- [ ] The guard covers every rule in the registry and every language each rule supports; a rule added later is covered with no edit to the guard.
- [ ] It fails when one rule on a file takes more than a stated multiple of the median rule on that file; the multiple and the file sizes are written in the test, with the reason.
- [ ] Shown red: with the F7 pattern from before #34, the guard fails (on a copy; show the run).
- [ ] It is stable: it passes ten runs in a row in CI conditions (state how this was checked), and it runs in the normal test suite in under a stated time.

## Blocked by

- #34


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
