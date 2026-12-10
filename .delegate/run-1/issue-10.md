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

## Retry after a failed first attempt (coordinator, 2026-12-11)

A first attempt built most of this ticket and is on the branch `delegate/run-1-issue-10-failed-1`. Start by cherry-picking its commits onto your branch, in order (`git log --reverse --format=%H <your base>..delegate/run-1-issue-10-failed-1`), then fix the two points below. Each fix is a new commit; don't rewrite the cherry-picked ones.

The final review of that attempt rejected it for two reasons. The maintainer's rulings:

1. **A read gate has one record of "open", not two.** A read gate is open when no listed file is unread, worked out from the read markers. Stop writing the gate's own marker for a read gate. The gate marker means "open" only for a gate that opens on a command. Update the module doc at the top of `src/marker.rs`, the test that pins the gate marker beside the read markers, and `docs/design/read-first-gate.md` (the program design table and the marker paragraph) to say so.
2. **The prune boundary test stays, as an allowed exception.** The test that a marker exactly as old as the limit is kept and an older one is removed is a unit test of a function that deletes files. The test bar keeps unit tests for pure functions, but this boundary can't be reached through the built binary, so the maintainer allows it. Make it clean up after itself in every case: use `assert_fs::TempDir` (already a dev-dependency) instead of a fixed folder name under the system temp folder. Put a one-line comment on the test that says why it's a unit test.

- [ ] The cherry-picked commits come first, unchanged
- [ ] No gate marker is written for a read gate; the module doc, the test and the design agree
- [ ] The prune boundary test uses a self-cleaning temp folder and says why it's a unit test
