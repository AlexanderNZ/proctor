# Codex: say plainly what a Codex shell result can and can't tell proctor

Added by the coordinator on 2026-12-11, after the review of #8 (GitHub issue #8). This ticket comes after #11 (Codex inputs for the read-first gate) and builds on it.

#11 read the Codex source (openai/codex commit 3192d64f37e6c82192a26289a971af934ac2e0e7): a Codex shell `PostToolUse` result is the output text only, with no exit status. So in Codex proctor can't tell a failed shell command from one that succeeded.

- For a `cat` read that is fine: proctor compares the output with the file on disk, and a failed `cat` can't match it.
- For `codegraph explore` it isn't: a failed explore still opens the code-index gate in Codex.

**Maintainer's ruling (2026-12-11):** in Codex, any finished `codegraph explore` opens the code-index gate. Don't guess success from the output text. Make the code, the docs and the CHANGELOG say plainly that only a harness that reports an exit status (Claude Code) keeps a failed explore from opening the gate. The designs are `docs/design/read-first-gate.md` ("Two hooks: one decides, one records") and `docs/design/precondition-gate.md`.

## Acceptance criteria

- [ ] The after-hook's reading of a Codex shell result matches the shape #11 recorded from the Codex source: plain output text, no exit status. Any code path that reads an exit status from a Codex result either goes, or is documented as serving another shape that a test pins.
- [ ] A test: a Codex `codegraph explore` result opens the code-index gate (the ruling), and a Claude Code explore with a non-zero exit doesn't
- [ ] The CHANGELOG's Unreleased line about failed explores says it holds for Claude Code, and that Codex reports no exit status
- [ ] `docs/design/read-first-gate.md` (the table of harnesses) and `docs/design/precondition-gate.md` (rule 3) record the Codex limit
- [ ] On a harness with no Read tool, the read-first refusal also says that a plain `cat <file>` of the whole file counts

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
