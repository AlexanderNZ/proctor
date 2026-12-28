# #137: perf(D1): measure where no-query-in-loop spends its time on a large Java file

Issue: https://github.com/AlexanderNZ/proctor/issues/137

## What to build

A measured answer to "where does D1 `no-query-in-loop` spend its time on a large Java file?", recorded in the repository so that the remediation ticket can act on it. This ticket changes no rule and no test.

Background: on PR #134 the rule speed guard failed on Linux:

> no-query-in-loop took 180.35335ms on a large java file, more than 4 times the median of 43.517047ms

The limit there is about 174 ms. The guard writes each read shape 5 times (`READ_SHAPE_REPEATS`). #131 cut that from 10 to keep D1 inside the limit. To go back to 10, D1 needs to take about half the time it does now.

Two suspects, from reading the rule. Neither is confirmed:

- Each import gate (`gate-jdbc`, `gate-jpa` and the others) climbs to `program` and looks at every top-level child, once for each candidate call. That cost grows with the size of the file times the number of candidates.
- In `imported.uses`, the check that the receiver is a repository field (`imported.names`) is made after the match. So a read on a name that is not a field, such as `other.findById(id)` inside 12 nested loops, does the whole `in-a-loop` climb before it is thrown out.

## Method

1. Get the large Java file that the speed guard generates, at `READ_SHAPE_REPEATS` 5, 10 and 20, for example from a local test that writes it out. Do not commit that test.
2. Time `proctor check` with only D1 on, against each file. Take the median of 5 runs, on one machine.
3. **Scaling.** Find out whether the time grows linearly or faster: with the repeats (5, 10, 20), and with the rest of the file (the other rules' units, doubled).
4. **Ablation.** At 10 repeats, time D1 with one part of its Java rule changed at a time, in a local copy that you do not commit:
   - each import gate replaced by a rule that always matches;
   - the `in-a-loop` climb;
   - `in-a-library-read-chain`;
   - each of `rule` and `imported.uses` taken out;
   - the receiver-name check moved before `in-a-loop`, if the engine allows it.
5. Name the part, or the pair of parts, that holds most of the time. Propose the change that removes it without changing any D1 finding.

## Acceptance criteria

- [ ] A short note under the D1 heading of the data-access design, "Cost on a large Java file", holds:
  - the scaling table and the ablation table, with times and the machine they were measured on;
  - the cause, named;
  - the proposed change.
- [ ] The note states whether the cause is in D1's own rule files or in the shared engine. If it is in the engine, it says which other rules share the cost.
- [ ] No change to `src/` or `tests/` is committed.


## Run notes

- The run's processes run at background priority (`taskpolicy -b`), so absolute times are slow and noisy. In each timing table, give D1's time and the median rule's time from the same session, and their ratio. The ratio is what the speed guard checks. Take the median of 5 runs.
- Build in release mode for the timings (`nix develop -c cargo build --release`) and time that binary, unless the speed guard itself is what you run.
