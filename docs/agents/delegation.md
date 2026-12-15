# Working in this repository as an agent

This document holds the repository-specific values that the `agent-delegation` skill needs before any work is delegated: the gates, the test bar, the hotspots, the read-first documents and the tracker. The role split (coordinator, specialist, verifier), the brief template and the merge protocol live in that skill and are not repeated here. A change that alters behaviour described here updates this document in the same change.

## Project

proctor is a public Rust command-line tool: programming rules as deterministic checks for code that coding agents and people write. One crate, `proctor-cli`, with the binary `proctor`, a library in `src/lib.rs` that holds all behaviour, and a thin `src/main.rs`. Black-box tests are in `tests/`. The design decisions are in `docs/foundations.md`.

## Verification gates

A change is proven by these commands, run from the repository root:

```
nix develop -c cargo fmt --check
nix develop -c cargo clippy --all-targets -- -D warnings
nix develop -c cargo nextest run
```

All three must pass. The specialist runs them before it reports. The coordinator runs them again after a rebase. CI runs them again, and the two gates below, on each pull request, and a pull request merges only when CI is green.

- `nix flake check` is a gate of each pull request, run by the `nix` job of CI, not by an agent (maintainer, 2026-12-16). It builds the package from scratch in the Nix sandbox and runs the clippy, fmt, nextest, doc, cargo-deny and cargo-audit checks: in delegate run 6 it took 45 of the 75 minutes of gates, and it repeats what CI checks. A coordinator who changes `flake.nix` runs it before the pull request. It only sees files that git tracks: `git add` each new file before it runs, or the build misses the file and still passes.
- Mutation testing is a gate for a change to `src/`, run once per pull request, not per ticket: the `mutants` job of CI runs `cargo mutants --in-diff` on the pull request's diff, split across four runners (`--shard`), three mutants at a time on each. A delegate run sends its run branch to a pull request and waits for that job before the merge. No agent runs it: each mutant is a build and a test run, and agents ran it 39 times in delegate run 6. A maintainer can run it locally with `nix develop -c scripts/mutants-in-diff <base-ref> [extra cargo-mutants flags]`, with the branch the change starts from as `<base-ref>`; it passes when nothing under `src/` changed. Keep `--jobs` at 1 or 2 on a laptop. A mutant that survives in the changed code fails the change. Kill it with a test, or list it in the report with a reason; a maintainer decides.
- The neutrality test scans for personal terms only when `PROCTOR_NEUTRALITY_DENYLIST` names a denylist file. Without it the test passes and prints that it skipped.

## Delegate runs: keep the CPU low

A delegate run on the maintainer's Mac shares its CPU with the maintainer. In run 6 the agents ran `cargo nextest` about 190 times and `cargo mutants` 39 times, and each fresh verifier copy builds every dependency from the start. So:

- **Economy mode.** A run's workflow sets `mode = "economy"`: the gates run once on the tip of each chain, and one verifier checks the whole chain, not one for each ticket. A ticket that the others build on, or that holds a measurement, gets `tier = "strong"`. The mode is fixed when a run starts: a resume cannot change it, and economy mode needs no `ticket-start` line.
- **Background priority.** Start a run with `taskpolicy -b delegate run --detach <workflow>`, and resume it the same way. The run and each agent and gate under it then run in the background band of macOS (priority 4, not 31), so they give way to the maintainer's work. Builds of the Nix daemon, which is not a child of the run, keep their own priority.
- **The verifier guard permits only the three gates above.** `cargo mutants`, `scripts/mutants-in-diff` and `nix flake check` are not in the declaration of the agent pair, so a verifier cannot run them.

## Test quality bar

- **Tests drive the public interface.** A test runs the built `proctor` binary (with `assert_cmd`) and checks stdout, stderr, the exit code and the files the command writes. A hook test feeds harness JSON on stdin and parses the JSON on stdout. Unit tests are for pure functions only.
- **No implementation mirroring.** A test asserts behaviour a user or a harness can see. It does not assert private structure, call order or log text that no reader depends on.
- **A fix starts with a failing test.** Write the test, run it, see it fail for the reason the bug gives, then fix. The report shows the failing run.
- **Mutation testing proves the tests can fail** (the gate above). No coverage percentage is used.
- **Each output format has a snapshot test**, so a change to what a reader sees is a visible diff.

## Review: design truth, not only behaviour

A verifier checks the acceptance criteria and the gates, and also answers these questions for every diff. A finding against one of them is as valid as a failing test. The first review of the precondition gate found three such defects that every gate passed.

1. **Names tell the truth.** Does each name, doc comment and help text promise only what the code enforces? A method named like a query must not write. A doc comment that states a guarantee must point to the type, check or test that enforces it.
2. **One rule, one place.** Is each business rule or limit in exactly one place? A second copy of a rule (a hand-written list beside an enum, a check repeated in two layers) is a finding.
3. **The design document and the code agree.** Where the diff departs from `docs/foundations.md` or a document in `docs/design/`, is the code or the document right? A departure that the document does not record is a finding, even when the code's choice is better.
4. **Flows are modelled, not patched.** Is a state or a flow an explicit type, or a set of flags and special cases?
5. **Errors are handled, never hidden.** No error is swallowed, and a fallback that hides a broken input is a finding.
6. **Tests can fail.** For each behaviour the change claims, a test fails when the behaviour is removed. A red proof (break a copy, see the test fail) is the evidence.

## Output language

All agent output follows ASD-STE100 Simplified Technical English, as the `agent-delegation` skill § Output language describes: reports, commit messages, code comments and doc updates. Text that people read in the product (help text, finding messages, docs pages) is written in plain English for its reader. `docs/foundations.md` § Interaction sets the rules for agent-facing finding messages.

## Breakage: when delegation halts

Any one of these states halts all delegation (no new specialists, no merges) until `main` is green again:

1. A gate above fails on `main`.
2. A CI run fails on `main` (`.github/workflows/ci.yml`), when the repository is on GitHub.

Fixing a red `main` is coordinator work.

## Hotspots: single-writer, coordinator only

No specialist changes these files. A task that needs one is a stop-and-report: name the file, the change and the reason.

- `Cargo.toml` and `Cargo.lock`: a new dependency is permanent and needs a maintainer's approval with a written reason.
  One exception: a ticket may add or remove a dependency that an accepted design in `docs/design/` names, pinned as the design says, with a one-line reason comment above it. Any other change to these two files is still a stop-and-report.
- `flake.nix`, `flake.lock`, `deny.toml`, `clippy.toml`, `.envrc`.
- `.github/workflows/`.
- `docs/agents/delegation.md`, `docs/foundations.md`, `AGENTS.md`, `CLAUDE.md`, `LICENSE`.
- `.claude/`, `.opencode/` and `docs/agents/agent-prompt.md` (the agent pair, its context skill and its prompt). Re-render them with the command in the header comment of `.claude/skills/proctor-context/agents.toml`.

## Read first

1. `AGENTS.md`.
2. This document.
3. `docs/foundations.md`: the scope rules, the chosen crates and the interaction contract.
4. The ticket and its comments.

## Public-tool rules

proctor is used by anyone. No file holds a personal path, a person's name, a machine name or a private project name, including in tests, fixtures and examples. Use neutral names (`example-repo`, `/tmp/...` from `tempfile`). State, configuration and output paths follow `docs/foundations.md` § Scope.

## Tracker

GitHub issues on `AlexanderNZ/proctor`, read with `gh issue view <n> --repo AlexanderNZ/proctor --comments`. Until the repository exists on GitHub, the coordinator puts the full ticket text in the brief.

## Model routing

The agent files omit the model. The coordinator names it on every spawn: a specialist on Sonnet, its verifier one tier up on Opus.
