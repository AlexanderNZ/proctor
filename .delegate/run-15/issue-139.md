# #139: perf(X2): put back a cheap check before the parent lookup in no-deep-nesting, so it passes the speed guard

Issue: https://github.com/AlexanderNZ/proctor/issues/139

## What to build

X2 `no-deep-nesting` passes the rule speed guard in every language again, without bringing back the mutant that #136 killed.

#136 treated the early return at the top of `let_else_declaration` as redundant and removed it (the `language != Rust || kind != "block"` check). The results don't change, but the check was a cheap filter. Without it, the rule looks up the parent of every node it sees, and #137 found that the parent lookup is the expensive step. CI run 52202728307:

> no-deep-nesting took 176.744543ms on a large rust file, more than 4 times the median of 38.850648ms
> no-deep-nesting took 287.902792ms on a large java file, more than 4 times the median of 48.595203ms
> no-deep-nesting took 375.854185ms on a large typescript file, more than 4 times the median of 83.000751ms
> no-deep-nesting took 375.96423ms on a large tsx file, more than 4 times the median of 78.947287ms

Before #136, CI (run 52139126385) showed no X2 failure in the speed guard.

Put back a cheap check before the parent lookup, with a comment saying it is there for speed. One way: return early when `node.kind() != "block"`. Unlike the old `||`, its mutants change the findings (with `==`, no `let … else` is ever found), so the existing `let … else` tests kill them. Make sure no new code has a mutant that no test kills.

## Acceptance criteria

- [ ] The speed guard passes in CI on every OS, with `LIMIT_IN_MEDIANS`, `RUN_LIMIT` and `READ_SHAPE_REPEATS` unchanged.
- [ ] X2 findings are unchanged: every existing X2 test and example passes without edits.
- [ ] Each mutant of the new check fails a test. Prove it by applying the mutant by hand, and put the red output in the report.
- [ ] The report gives X2's ratio to the median rule from the speed guard, before and after, in one session, for each language.


## Run notes

- The run notes forbid `cargo mutants` and `scripts/mutants-in-diff` in this run. CI runs them on the pull request. Prove each test by hand: apply the mutant, run the test, see it fail, put the red output in your report, then put the code back.
- The run's processes run at background priority (`taskpolicy -b`), so absolute times are slow and noisy. Give X2's time and the median rule's time from the same session, and their ratio: the ratio is what the speed guard checks. Take the median of 5 runs of the speed guard.
