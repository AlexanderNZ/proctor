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

A harness runs `PostToolUse` after a tool call that succeeded. For Claude Code that is every call that did not fail. For a Codex shell command, proctor opens a gate only when the command exited with status 0, if Codex reports the status.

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
