# #10: Opening by reading: the read opener for Claude Code

Issue: https://github.com/AlexanderNZ/proctor/issues/10

## What to build

The read-first gate, end to end in Claude Code: the `read` opener (`docs/design/read-first-gate.md`). A gate opens once the agent has read each listed file in full, and each read is recorded in the after-hook from the result, never from the request.

Start by capturing a real Claude Code `PostToolUse` event for a Read, to settle what the result holds. If it reports the file's total line count, compare that with the lines returned. If not, count the line-numbered lines in the result and compare them with the file on disk. Record the captured shape and its source in the tests.

## Acceptance criteria

- [ ] Reading every listed file opens the gate; reading only some keeps it closed, and the refusal lists exactly the files still unread
- [ ] A read counts only in the after-hook: the before-hook sees a Read and records nothing
- [ ] A Read result that holds fewer lines than the file doesn't count, whatever its `offset` and `limit` were; a complete result does
- [ ] A lone `cat <file>` that exits 0 with output matching the file counts; a non-zero exit, shortened output, `cat <file> | head` and `head <file>` don't
- [ ] Reads count per session, per agent and per gate; a subagent reads the files itself
- [ ] A Read and a `cat` are never refused
- [ ] Each full read leaves a small marker beside the gate's own, pruned after 7 days like the rest
- [ ] All existing tests stay green


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
