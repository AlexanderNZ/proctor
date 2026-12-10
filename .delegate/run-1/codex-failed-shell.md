# Codex: a failed shell command must not open a gate or count as a read

Added by the coordinator on 2026-12-11, after the review of #8 (GitHub issue #8) and the retry of #10. This ticket comes after #11 (Codex inputs for the read-first gate) and builds on it.

The after-hook reads a Codex shell exit status from `exit_code`, `metadata.exit_code`, or a JSON text that holds them, but nobody has captured what Codex really sends for a shell command that fails. If Codex sends plain text (for example `Exit code: 1` followed by the output), a failed `codegraph explore` still opens the code-index gate in Codex, and a failed `cat` counts as a read. The designs are `docs/design/read-first-gate.md` ("Two hooks: one decides, one records") and `docs/design/precondition-gate.md`.

## Acceptance criteria

- [ ] Capture a real Codex `PostToolUse` event for a shell command that exits 0 and for one that exits non-zero (or read the shape from the Codex source), and record the shapes and their source beside the tests
- [ ] A failed Codex `codegraph explore` doesn't open the code-index gate, and a failed Codex `cat` doesn't count as a read; the tests use the captured shapes
- [ ] The CHANGELOG line about failed explores is true for Codex as well as Claude Code
- [ ] On a harness with no Read tool, the read-first refusal also says that a plain `cat <file>` of the whole file counts

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
