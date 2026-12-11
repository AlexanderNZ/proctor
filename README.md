# proctor

`proctor` turns programming rules into deterministic checks for code that coding agents and people write. It runs as a hook inside coding harnesses (Claude Code, Codex, OpenCode), as a git pre-commit check, and in CI. A rule that a tool can check stops being advice that an agent may ignore.

It is unrelated to other projects called Proctor (for example the Java A/B testing framework).

**Status: pre-release.** Nothing is published yet. The design is in [`docs/foundations.md`](docs/foundations.md).

## Install

With Cargo (Rust 1.90 or later):

```sh
cargo install proctor-cli
```

The crate is `proctor-cli`. It installs the command `proctor`.

## Harness setup

A proctor gate needs two hook entries in the harness: one that runs before a tool call, and one that runs after it. `proctor hook pre-tool` decides: it refuses a tool call while a gate is closed. `proctor hook post-tool` records: it sees that a tool call finished, and opens the gate. Install both. With only `pre-tool`, nothing is recorded, and a closed gate stays closed for the whole session. The refusal then says that the post-tool hook is not installed.

Claude Code, in `.claude/settings.json` or in your user settings:

```json
{
  "hooks": {
    "PreToolUse": [
      { "hooks": [ { "type": "command", "command": "proctor hook pre-tool", "timeout": 5 } ] }
    ],
    "PostToolUse": [
      { "hooks": [ { "type": "command", "command": "proctor hook post-tool", "timeout": 5 } ] }
    ]
  }
}
```

Codex takes the same two entries in its `hooks.json`. Write no `matcher` on either entry: proctor's own configuration decides which tools matter. `proctor hook post-tool` prints nothing, so it never changes what the agent sees of a tool result.

No supported harness reports an exit status to proctor. Claude Code runs `PostToolUse` for a tool call that succeeded only: it sends a failed call to a separate event, `PostToolUseFailure`, so a failed `codegraph explore` does not open the code-index gate. Codex runs `PostToolUse` also for a shell command that failed, and its result is the output text only, with no exit status. So in Codex, any finished `codegraph explore` opens the code-index gate, also one that failed. A failed `cat` does not count as a read, because proctor compares its output with the file on disk.

## Build from source

With Nix:

```sh
nix build
nix flake check
```

With Cargo (Rust 1.90 or later):

```sh
cargo build --release
cargo test
```

## Licence

MIT. See [LICENSE](LICENSE).
