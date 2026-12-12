# #38: Packs 2: a repository switches a pack on

Issue: https://github.com/AlexanderNZ/proctor/issues/38

## What to build

The second slice of `docs/design/packs.md`: a repository switches a pack on. `[packs] core = { level = "<level>", reviewed = 1 }` runs each rule of the pack at the lower of the pack's level and the rule's recommended level, and a `[rules]` line for a rule always wins (up, down or `off`). The precedence, the meaning of "runs", and the error cases are in packs.md § Packs.

## Acceptance criteria

- [ ] With `core` on at `required`, `flagged` or `report-only`, each rule runs at the level packs.md's precedence gives; a `[rules]` line wins in each direction, including `off`.
- [ ] `[packs]` is added to the one list of permitted top-level keys, so the hooks accept a repository file that holds it; the unknown-key error names three tables in the wording packs.md gives, and the two existing tests that assert that message change with it.
- [ ] A broken `allow` comment is still a `required` finding when the pack's level is lower (packs.md's test 10), and `allow` comments are read whenever any rule runs, in packs.md's meaning of "runs".
- [ ] An unknown pack, a missing key, or a level that isn't one of the level words stops `proctor check` with exit code 2 and says why.
- [ ] `proctor explain core` prints the pack's text as packs.md gives it.
- [ ] A repository with `[rules]` only and no `[packs]` gets byte-identical output from `proctor check` in every format (packs.md's test 5, with the unknown-key wording as its stated exception).

## Blocked by

- #36


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
