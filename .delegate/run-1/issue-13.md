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

## Retry after a failed first attempt (coordinator, 2026-12-11)

A first attempt is on the branch `delegate/run-1-issue-13-failed-1`. Start by cherry-picking exactly these three commits onto your branch, in this order, unchanged: `2dcbd50`, `9218cee`, `8316408`. Don't cherry-pick `be478c3` (a `flake.nix` change: the coordinator owns that file and adds it again if the flake gate needs it) or `1e85686` (it removed the setting below).

**Maintainer's ruling (2026-12-11): the `[check] exclude` setting is accepted.** proctor can't pass its own R1 while R1's deliberately bad examples sit in `src/rules/*/examples/`, and the accepted design had no way to skip files. So `.proctor/config.toml` may hold a `[check]` table with `exclude = [globs]` (repository-relative globs, `*` within one folder, `**` across folders; an invalid glob or an unknown key exits 2), and `docs/design/check-engine.md` records it. The text that `9218cee` wrote into the design is the accepted text; keep it.

Then fix the first review's remaining points, each as a new commit:

1. **The sort must be provable.** A test must fail when the sort of findings is removed. Build an input where the unsorted order differs from the sorted one (for example two rules, or files whose order of discovery differs from path order).
2. **One rule, one place.** The level words (`required`, `flagged`) live in one place; config parsing, `Level` and the error text all use it.
3. **The configuration error message** that lists the permitted top-level tables comes from the one list of keys, not a second copy.
4. **The design's implementer section** (`docs/design/check-engine.md`, "For the implementer") matches the code of this slice, or records each departure: `check::sources`, a `Finding` that borrows the `RuleSpec`, no fingerprint yet (that's #14), and `src/output.rs`.

Known and handled by the coordinator, not this ticket: proctor 0.1.0 in the agents' hooks treats `[rules]` and `[check]` as a broken gate and refuses code search in this repository until a release with this change is installed. Search with scripts if you need to, as the first attempt did. `docs/foundations.md` still mentions `anyhow`; the coordinator updates it.

- [ ] The three cherry-picked commits come first, unchanged
- [ ] `[check] exclude` is present, documented in the design, and proctor's own `proctor check` passes with R1 required
- [ ] Points 1-4 above are fixed, each in its own commit
