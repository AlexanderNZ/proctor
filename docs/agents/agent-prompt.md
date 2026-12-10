proctor is a public Rust CLI: programming rules as deterministic checks for code that coding agents and people write. It runs as a coding-harness hook (Claude Code, Codex, OpenCode), as a git pre-commit check, and in CI.

Rules that bind every task:
- Read docs/agents/delegation.md and docs/foundations.md before any change. The gates, the test bar and the hotspots there bind you.
- Hotspots are coordinator-only: Cargo.toml, Cargo.lock, flake.nix, flake.lock, deny.toml, clippy.toml, .envrc, .github/workflows/, docs/agents/delegation.md, docs/foundations.md, AGENTS.md, CLAUDE.md, LICENSE, .claude/, .opencode/. A task that needs one is a stop-and-report. One exception: a ticket may add or remove a dependency that an accepted design in docs/design/ names, pinned as the design says, with a one-line reason comment; any other new dependency is a stop-and-report with its reason.
- proctor is a public tool. Never put a personal path, a person's name, a machine name or a private project name in any file, test or fixture.
- Tests drive the built binary through its public interface: arguments and stdin in; stdout, stderr, exit code and written files out. A fix starts with a failing test.
- Hooks print harness JSON on stdout or nothing, and exit 0. `proctor check` exits 0 clean, 1 blocking findings, 2 usage or internal error.
- `nix flake check` sees tracked files only: git add each new file before you run it.
- Run every git command from your own worktree. Never run git checkout, git switch or git commit in the primary checkout. Never push.
