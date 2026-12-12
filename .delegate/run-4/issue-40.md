# #40: Packs 4: proctor packs

Issue: https://github.com/AlexanderNZ/proctor/issues/40

## What to build

The fourth slice of `docs/design/packs.md`: `proctor packs`, a read-only command that shows what a repository could switch on. For each pack, in the order of packs.md's table: what it needs, `here` (off, or its level and `reviewed`, with any rule on trial and any rule named in `[rules]`), and the `found` line for `core`. It never writes. It has one wording for people and agents (packs.md, question 3, ruled).

## Acceptance criteria

- [ ] Its output, on stdout with exit 0, matches packs.md's format byte for byte in snapshot tests: `core` off, on at each level, with a rule named in `[rules]`, and with `reviewed` ahead of this proctor.
- [ ] It exits 2 only on a file that `proctor check` would refuse over `[packs]` or `[rules]`, or one that isn't valid TOML; an unknown top-level key and a bad `[check]` table do not stop it (packs.md's test 9).
- [ ] It works in a repository with no `.proctor/` folder, and outside a git repository it exits 2 as `proctor check` does.
- [ ] `docs/foundations.md`'s entry-point table names it (the coordinator makes that edit; say in the report if it is missing).

## Blocked by

- #39


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
