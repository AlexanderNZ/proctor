# #11: Codex inputs for the read-first gate

Issue: https://github.com/AlexanderNZ/proctor/issues/11

## What to build

The read-first gate works in Codex (`docs/design/read-first-gate.md`, test 15). Codex edits files through `apply_patch`, whose file paths sit inside the patch text, and it reads files through shell commands. Confirm both input shapes from the Codex source or a captured event, not from memory, and record where they came from in the tests.

OpenCode is out of scope: it needs proctor's OpenCode plugin, which has no design yet.

## Acceptance criteria

- [ ] A Codex `apply_patch` that adds, updates or deletes a guarded file is refused while the gate is closed; a patch touching only unguarded files goes through
- [ ] A patch whose file paths can't be read is treated as a guarded edit (refused, with a reason that says why)
- [ ] A Codex shell `cat <file>` that exits 0 with the whole file counts as a read in the after-hook
- [ ] The captured Codex shapes and their source are recorded beside the tests
- [ ] All existing tests stay green


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
