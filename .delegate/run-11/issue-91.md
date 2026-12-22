# #91: Java follow-up: wildcard fingerprints, the count line, and the speed row after full names

Issue: https://github.com/AlexanderNZ/proctor/issues/91

## What to build

Three gaps that the chain verifier of run 10 (#90) noted, and that `docs/design/java-imports.md` doesn't decide:

1. **One fingerprint for several findings.** A package wildcard (`import com.acme.split.*;`) that leads to files of several layers gives one L1 finding for each layer, and they share one fingerprint (rule, path, function, the import's text). SARIF `partialFingerprints` then holds one value for different results, and code scanning can merge them. Decide whether the layer is part of the fingerprint, and record it in the design.
2. **The count line counts such an import once for each layer it leads to,** so one import line can add 2 or more to the total. Decide and record whether that's intended.
3. **The speed row of #88 was measured before #89,** which parses each Java file in a layer one more time for full names. Measure again with #89 in, and replace or add the row.

## Acceptance criteria

- [ ] The design records the answer to 1 and 2, and the code and a test follow it.
- [ ] A speed row that includes #89, within the budgets of `docs/design/layers.md` § Speed.
- [ ] The three gates pass.

## Blocked by

- #90 (run 10 on `main`)


## The answers (coordinator, 2026-12-23)

The maintainer can change these at the review of the pull request. Build to them:

1. **The layer is part of the fingerprint** of an L1 finding at a package wildcard that leads to several layers, so each finding has its own fingerprint. Two results that SARIF code scanning must keep apart must never share one. The other findings keep their fingerprint unchanged: add the layer only where one import gives more than one finding.
2. **The count line counts import lines,** so a package wildcard counts once: "to another layer" when one of its layers is another layer, else "to no layer" when one of its files is in no layer, else "inside one layer". Record both answers in `docs/design/java-imports.md`.
3. The speed row: measure as the #88 row says, with #89 in, and add a row for #91 to `docs/design/layers.md` § Speed. Run the measure under `taskpolicy -b` with `nice`, as the run does.
