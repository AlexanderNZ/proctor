# #8: The after-hook: proctor hook post-tool records, the before-hook only decides

Issue: https://github.com/AlexanderNZ/proctor/issues/8

## What to build

`proctor hook post-tool`: a second hook command that the harness runs after a tool call finishes. From now on the before-hook only decides and the after-hook only records (`docs/design/read-first-gate.md`, "Two hooks: one decides, one records").

The existing code-index gate moves to this rule. `codegraph explore` opens the gate only when the after-hook sees it finished: a Claude Code `PostToolUse` (which fires on success only), or a Codex `PostToolUse` for a shell command that exited 0. A failed explore no longer opens the gate.

## Acceptance criteria

- [ ] `proctor hook post-tool` reads the Claude Code and Codex `PostToolUse` input, prints nothing, and exits 0 on every input, including input it can't parse
- [ ] `proctor hook pre-tool` writes no file, ever (a test proves it on every path that used to write)
- [ ] `codegraph explore` opens the code-index gate only in the after-hook, and only on success; a Codex shell command with a non-zero exit doesn't open it
- [ ] The after-hook leaves a per-session note that it has run. When the before-hook refuses a call in a session where the after-hook has never run, the refusal says proctor's post-tool hook isn't installed and points at the setup docs
- [ ] Every refusal tells the agent to retry after doing what it asks, which covers a read and an edit sent in one batch
- [ ] The README's harness setup shows both entries (pre-tool and post-tool, no matcher)
- [ ] The CHANGELOG's Unreleased "Consumer impact" section says that upgrading needs the post-tool hook added in the same change, or every code search stays refused
- [ ] The existing tests that expected the gate to open in the before-hook now drive the after-hook; every other existing test stays green


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
