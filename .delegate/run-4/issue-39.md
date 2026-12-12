# #39: Packs 3: editions and trial

Issue: https://github.com/AlexanderNZ/proctor/issues/39

## What to build

The third slice of `docs/design/packs.md`: editions and trial. A rule that joins a pack after the edition a repository has `reviewed` runs `report-only` there ("on trial") until the repository moves `reviewed` on, with the two stderr notes packs.md gives. Every `core` rule is edition 1 today, so nothing can be on trial yet through `proctor check`: this ticket proves the logic with unit tests of plain functions that take the configuration and the registry as arguments, as packs.md says. The "waiting" line is not built here (no rule can use it yet).

## Acceptance criteria

- [ ] A rule later than `reviewed` runs `report-only`; a `[rules]` line that names it wins and it is then not on trial (packs.md's definition).
- [ ] The trial note and the "`reviewed` is ahead of this proctor" note print on stderr with packs.md's exact words, one line per pack, and neither prints with `--format agent`.
- [ ] A check fails unless each pack's editions run 1, 2, 3 with no gap and one rule per edition after the first; shown red with a registry given a gap and a double edition.
- [ ] Each behaviour is a unit test of a function that takes the configuration and the registry as arguments, and the report names the functions.

## Blocked by

- #38


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
