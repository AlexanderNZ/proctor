# proctor

`proctor` turns programming rules into deterministic checks for code that coding agents and people write. It runs as a hook inside coding harnesses (Claude Code, Codex, OpenCode), as a git pre-commit check, and in CI. A rule that a tool can check stops being advice that an agent may ignore.

It is unrelated to other projects called Proctor (for example the Java A/B testing framework).

**Status: pre-release.** Nothing is published yet. The design is in [`docs/foundations.md`](docs/foundations.md).

## Install

With Cargo (Rust 1.88 or later), once a release exists on crates.io:

```sh
cargo install proctor-cli
```

The crate is `proctor-cli`. It installs the command `proctor`.

## Build from source

With Nix:

```sh
nix build
nix flake check
```

With Cargo (Rust 1.88 or later):

```sh
cargo build --release
cargo test
```

## Licence

MIT. See [LICENSE](LICENSE).
