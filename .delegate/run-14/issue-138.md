# #138: perf(D1): make no-query-in-loop fast enough on a large Java file to pass the speed guard at full strength

Issue: https://github.com/AlexanderNZ/proctor/issues/138

## What to build

D1 `no-query-in-loop` is fast enough on a large Java file to pass the rule speed guard at full strength. Make the change that the diagnosis in #137 names. The note that #137 adds to the data-access design, "Cost on a large Java file", holds:

- the measured cause;
- the proposed change.

Do not loosen the guard, and do not change what D1 finds.

If the note puts the cause in the shared engine and not in D1's rule files, the change is in scope only if no other rule's findings change. If that can't be done, stop and report.

## Acceptance criteria

- [ ] `READ_SHAPE_REPEATS` is back at 10, and its doc comment no longer says D1 needs a smaller count.
- [ ] The speed guard passes in CI on every OS, with `LIMIT_IN_MEDIANS` and `RUN_LIMIT` unchanged.
- [ ] D1 findings are unchanged: every existing D1 test and example passes without edits. Any new test only adds a case.
- [ ] The note from #137 gets D1's time after the change on the large Java file, at 10 repeats, measured on the same machine as #137's numbers.

## Blocked by

- #137


## Run notes

- The run's processes run at background priority (`taskpolicy -b`), so absolute times are slow and noisy. In each timing table, give D1's time and the median rule's time from the same session, and their ratio. The ratio is what the speed guard checks. Take the median of 5 runs.
- Build in release mode for the timings (`nix develop -c cargo build --release`) and time that binary, unless the speed guard itself is what you run.
