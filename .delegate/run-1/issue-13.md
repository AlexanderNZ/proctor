# #13: proctor check reports R1

Issue: https://github.com/AlexanderNZ/proctor/issues/13

## What to build

`proctor check` reports R1 in a real repository (`docs/design/check-engine.md`, `docs/design/pattern-rules.md`). A repository turns rules on in the `[rules]` table of `.proctor/config.toml`, with the levels `required`, `flagged` and `off`. The command checks every file git would commit, prints findings in the `concise` format, and exits 0 (no required finding), 1 (at least one) or 2 (proctor couldn't do its job).

proctor checks itself from here on: proctor's own repository turns R1 on as `required`, and CI runs the freshly built `proctor check` on proctor.

## Acceptance criteria

- [ ] With no `.proctor/`, `check` prints one line on stderr saying the repository hasn't opted in, and exits 0
- [ ] An unknown rule name or level exits 2, naming the file and the key
- [ ] A required finding exits 1; a flagged one exits 0, or 1 with `--strict`; an `off` rule doesn't run
- [ ] `check` on a repository with R1 required and a copy of R1's `bad.rs` reports every marked case with the rule's message and fix, and exits 1
- [ ] Findings go to stdout only; everything else goes to stderr. Output is sorted by file, line and rule, and is identical across runs apart from the timing
- [ ] The `concise` output matches a saved example
- [ ] `check` leaves every tracked file untouched
- [ ] proctor's repository has R1 required in its `.proctor/config.toml`, and proctor's own code passes it
- [ ] The report gives the exact CI step that runs the freshly built `proctor check` on proctor. CI files are coordinator-only: don't edit `.github/workflows/`; the coordinator adds the step after the merge
- [ ] The first row of measurements (release binary size, `proctor --version` time, one hook call time, Rust only) is recorded in `docs/design/pattern-rules.md`
- [ ] The unused `anyhow` dependency is removed (#7)



The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
