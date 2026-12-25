# proctor: foundations

Status: **accepted** 2026-12-10. proctor is a public tool for anyone, in the same family as [delegate](https://github.com/AlexanderNZ/delegate). The decisions below come from research into Rust CLI crates, Rust with Nix and direnv, in-repository docs sites, and command-line interaction design for agents and people. The working name was "qualifier" (§ The name).

## What proctor is

A public, MIT-licensed Rust command that turns programming rules, each in the languages where it holds, into deterministic checks for code written by coding agents and by people. Anyone can install it and run it on their own repositories, with or without Nix, with any of the supported harnesses, in any CI.

The same binary runs in every place code gets written:

| Entry point | Who reads the output | Contract |
|---|---|---|
| `proctor hook pre-tool \| post-edit \| stop` | a coding agent, through Claude Code, Codex or OpenCode | harness JSON on stdin, at most one JSON object on stdout, exit 0 |
| `proctor check` | a person, git pre-commit, CI, an orchestrator gate such as `delegate` | findings on stdout, everything else on stderr; exit 0 clean, 1 blocking findings, 2 usage or internal error |
| `proctor init`, `explain <rule or pack>`, `packs`, `layers draft`, `review`, `waive` | the maintainers of the repository that uses proctor | human text; `review` and `waive` also work without a terminal; `packs` and `layers draft` are read-only |
| `proctor docs [--check]` | proctor's own docs site and its drift test | generated Markdown |

The harness hooks are fast feedback. The authority is pre-commit and CI, which do not care which harness or which person wrote the code.

## Scope: a public tool

These rules hold for every part of proctor:

1. **Nothing in proctor knows about one person's setup.** No personal paths, keys, machine names or project names in the code, the defaults or the docs. proctor copies delegate's neutrality check: a test scans the sources and docs against a denylist that each maintainer keeps privately. A consumer's own configuration (for example a dotfiles or Nix configuration repository) wires proctor into its harnesses in that consumer's repository.
2. **Install without Nix.** Supported paths:
   - prebuilt binaries on GitHub Releases for macOS (arm64, x86_64), Linux (x86_64, arm64, static musl) and Windows (x86_64);
   - `cargo install`;
   - `nix run github:AlexanderNZ/proctor`, plus a flake for Nix users.

   This reverses the research's "no prebuilt binaries": non-Nix users need release binaries. They are built natively on GitHub's runners, with no cross-compiling from a Mac (`docs/design/release.md`). Homebrew can come later.
3. **Easy harness setup.**
   - Claude Code: a plugin with its hooks, installed from a marketplace, as delegate ships its plugin.
   - OpenCode: a plugin file.
   - Codex: a documented `hooks.json` entry.
   - git: a `.pre-commit-hooks.yaml` for the pre-commit framework, and a documented lefthook entry.
   - `proctor init` writes a repository's `.proctor/` configuration; it is a dry run unless given `--write`.
   - `proctor packs` shows what a repository could switch on. It never writes.
   - `proctor layers draft` prints a first layer map from the code as it is. It never writes.
4. **Configuration lives in the consuming repository**, in `.proctor/`:
   - which rules are on, and at which level (off, report-only, flagged, required);
   - which packs are on, at which ceiling, and reviewed at which edition (`docs/design/packs.md`);
   - thresholds: the number of each rule that counts, in `[thresholds]` (`docs/design/size-limits.md`);
   - the layer map: each layer's files, what it may import, which packages it bans and its role (`docs/design/layers.md`, `docs/design/layer-keyed-rules.md`);
   - where its test code is (`docs/design/values-and-secrets.md`);
   - the files a gate requires;
   - allowed signers for waivers;
   - baselines;
   - the maintainers' review verdicts.

   A repository without `.proctor/` is unaffected, unless a person's own user configuration (`~/.config/proctor/config.toml`) holds gates that apply to it: that file is that person's choice to apply gates in every repository (`docs/design/precondition-gate.md` § Configuration).
5. **The two session gates are one generic feature.** A precondition gate refuses a class of tool calls until the session and agent did something first. "Run `codegraph explore` before code search" and "read `CONTEXT.md` before editing source" are two configurations of it, not two special cases. CodeGraph is one supported index tool, not a built-in assumption.
6. **State lives under `$XDG_STATE_HOME/proctor/`** (or the platform equivalent on Windows), not under any consumer's path. Markers are keyed by the SHA-256 of `session_id` and `agent_id`: a fixed-length name, safe for any file system.
7. **Waivers are signed by the repository's own maintainers.** A waiver counts only when the commit that adds it verifies against the allowed-signers file in that repository's `.proctor/`. The docs warn that this only holds when signing needs a human action, such as a hardware key or a password-manager prompt.
8. **CI is documented for GitHub Actions (with SARIF upload to code scanning), Gitea and Forgejo Actions, and GitLab.** A plain failing job works everywhere. The output formats cover all three.
9. **An explicit MSRV**, tested in CI, so `cargo install` works for people who don't use Nix. The Nix toolchain is a development convenience, not the support policy.
10. **Messages address maintainers and agents.**
11. **The rule set and its rationale are public documentation:** explanation pages that cite each rule's sources, with neutral examples.

## Decided by default

These follow the research recommendations and need no new ruling. Any line can be overruled.

**Rust and its crates** 
- One package, `lib.rs` plus a thin `main.rs`, edition 2024. Split into crates only when a split earns it. No published library API in v1, so no `thiserror` until one exists.
- clap with derive, default features off (ruff's setup). Start-up cost is in the noise (1–2 ms for every parser measured); binary cost about 574 KiB.
- `clap_complete`, `clap_mangen`, `clap-markdown` for completions, man page and the Markdown CLI reference. The reference is committed and snapshot-tested, as jj does.
- `annotate-snippets` 0.12 for rustc-style findings, pinned to the minor version and snapshot-tested (ruff forked it after an upstream format change).
- `anstream` / `anstyle` for colour, `NO_COLOR`, `CLICOLOR` and pipes, on every platform including Windows consoles.
- Tests: `trycmd` (the console examples in the docs run as tests), `assert_cmd` and `assert_fs` for the hook JSON path, snapshot tests for every output format.
- ast-grep crates pinned to one exact version (0.51.3 today). The C# grammar stays at 0.23 until ast-grep publishes its bump.
- `serde`, `serde_json`, `sha2`.

**Nix, direnv and CI** 
- Development toolchain from nixpkgs (rustc 1.99.1); no rust-overlay and no `rust-toolchain.toml` until an exact pin is needed. The supported MSRV is separate and tested (Scope rule 9).
- crane for the flake package and checks: the package builds with `doCheck = false`, the source is crane's Cargo source filter (Rust files, Cargo files and `*.toml` configuration) plus every file under `src/rules/`, and the tree-sitter C builds sit in a cached dependency derivation.
- Flake checks: package, clippy (`-D warnings`), fmt, nextest, doc, cargo-deny (licences, bans, sources: "dependencies are permanent" as a check), cargo-audit.
- `clippy.toml` with `allow-unwrap-in-tests` and `allow-expect-in-tests`.
- `.envrc` as delegate: `use flake` plus `source_env_if_exists .envrc.local`. `.direnv/` in `.gitignore`.
- CI on GitHub Actions: `cachix/install-nix-action` and `nix flake check -L`, plus a cargo job on Linux, macOS and Windows at the MSRV and at stable (for non-Nix users). Releases: delegate's release flow plus prebuilt binaries (`docs/design/release.md`). Flake systems: aarch64-darwin, x86_64-linux, aarch64-linux (Intel Macs use the release binary).
- No binary cache yet. Revisit after the first measurement.

**Docs site** 
- In this repository, as delegate: zensical, pinned through nixpkgs (0.1.6) so the build needs no network. A `docs` flake check builds it with `--strict`. Published to GitHub Pages from `main`.
- `proctor docs --check` regenerates the marked sections (CLI reference, rule catalogue, one page per rule from the rules registry) and fails on drift, as `delegate docs --check` does. Generated pages are committed.
- One site from `main`, no versioned docs; each rule carries a `since` field, and the changelog covers the rest.
- Diátaxis layout as delegate: a tutorial from install to the first blocked edit, how-to pages per harness and per CI system, reference, and explanation (the rule rationale).

**Interaction** 
- Formats: `full` (rustc-style snippet), `concise`, `agent`, `jsonl` (native, versioned `proctor.finding/1`, also the report-only log) and `sarif` (fingerprints, `baselineState` for the ratchet, `suppressions` for signed waivers). GitHub annotations and GitLab Code Quality JSON are candidates once a user needs them.
- Agent text: at most 4,000 characters per message and 700 per finding. Each finding gives the rule, `path:line`, the fact and one concrete fix, and quotes the signature inline instead of a snippet. It never offers a waiver or a suppression comment, and it describes the broken promise, not the trigger words, so renaming a word is not the easy way out. After the third return of the same finding the message tells the agent to stop and report.
- Report-only mode is silent to the agent and writes JSONL only.
- The stable rule id is a slug (`name-promises-more`); short codes are display aliases, so renumbering breaks no waiver or fingerprint.
- A file-read precondition counts only a full Read of each listed file; tests, docs, Markdown and generated code are exempt by default. Verifiers never edit, so they never meet it.
- PreToolUse gates in an opted-in repository fail closed: an internal error prints a deny that names the error, so a broken configuration is visible at once. The CodeGraph precondition's behaviour follows an existing reference hook written in Python, whose 39 test cases become the port's acceptance tests, except where Scope rules 5 and 6 change it.
- No visual design for v1. Snapshot tests specify the terminal output better than mockups. A review dashboard may go to Claude Design once report-only data exists.

## Rule and language decisions (2026-12-10)

- **A rule ticket covers every supported language where the rule holds.** The rule is the unit of work and a language is a translation of it, so one ticket holds one rule's whole context. A ticket that adds a language adds the patterns of every existing rule that holds there. A rule leaves a language out for one of four reasons, which its explanation gives: the problem doesn't exist there, as for R7b in C# and C1 in Rust; the language's compiler checks it by default; no source backs it there yet, and the language is then a candidate for a later language edition; or a pattern there needs types, as for V3 in Rust (2026-12-26, `docs/design/language-rules.md`). `core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack. A rule can learn a language later, at a later edition of its pack, on trial (`docs/design/java-imports.md`). The boundary rules L1 and L2 cover Rust, TypeScript and Java, where an import leads to a file; C# waits for a design of its own (`docs/design/layers.md`).
- **A rule that a repository can switch on is in one pack, and never changes pack, edition, name or recommended level** (2026-12-12). A rule that joins a pack after the edition a repository reviewed runs `report-only` there until the repository moves `reviewed` on (`docs/design/packs.md`). A rule's default threshold never changes, for the reason its recommended level never changes (2026-12-26, `docs/design/size-limits.md`).
- **proctor's own configuration can use a new configuration table only after a release that knows the table is installed** (2026-12-12), because the hooks that gate agents working on proctor are the released proctor.
- **Rust is the first language of the check engine,** so proctor checks its own code from the first rule. Java and TypeScript follow, then C#.
- **proctor builds proctor from its last release.** Agents working on proctor are gated by the released binary (installed by a consumer configuration), never by the binary they are changing. proctor's CI also runs the freshly built `proctor check` on proctor itself.
- **The plan is the accepted design document.** Work starts from a design in `docs/design/` that a maintainer accepted. Tickets are slices of an accepted design, and a delegate run implements a batch of them.

## Build order

1. **Foundation** (coordinator, hotspot files): the crane flake and checks, `.envrc`, `Cargo.toml` with lints and MSRV, `clippy.toml`, `deny.toml`, CI (Nix and the cargo matrix), the neutrality check, this repository's CLAUDE.md, README and `docs/agents/delegation.md`, and the agent pair from `agent-definitions bootstrap`.
2. **Precondition gate, CodeGraph configuration** (first specialist ticket): `proctor hook pre-tool` with the generic precondition gate, configured for CodeGraph. The 39 reference test cases become black-box tests. No parsing, no grammars.
3. **Precondition gate, file-read configuration**: required files per repository, the deny text, the Claude Code plugin and the OpenCode plugin file.
4. **Measure**: one build with the three grammars (size, start-up, hook round trip with `hyperfine -N`). This sets the start-up budget and decides between one binary and a separate hook path.
5. **Trial rules in report-only mode**: R1, R4 and R9 on real repositories, grouped for a ten-minute maintainer review.
6. **Release and docs site**: the release flow (`docs/design/release.md`), the tutorial and the per-harness how-to pages.

## Maintainer decisions (2026-12-10)

1. **Public on GitHub, MIT licence**, as delegate. Anyone can install and run it; the docs go to GitHub Pages from `main`.
2. **A waiver counts only when its commit is SSH-signed** by a key in the consuming repository's allowed-signers file.
3. **A plain failing CI job is the baseline integration** on every CI system. SARIF upload is the extra for GitHub code scanning (Scope rule 8).
4. **Surviving mutants in a pull request's changed code fail proctor's own build.** Each survivor is killed by a test or listed with a reason that a maintainer reviews.

## The name

**proctor** (2026-12-10). A proctor watches people work under rules and stops cheating, which is what the gates and checks do for coding agents. Like *delegate*, the word is a noun and a verb, and a role.

- The working name "qualifier" was dropped because the crates.io name belongs to an active project in the same space (`empathic/qualifier`, "Deterministic quality annotations for software artifacts").
- The command, the repository (`AlexanderNZ/proctor`), the configuration directory (`.proctor/`), the state directory (`$XDG_STATE_HOME/proctor/`) and the JSONL schema (`proctor.finding/1`) all use the name.
- **The crate name differs.** On crates.io, `proctor` is held by an abandoned 0.0.1 crate ("Monitor terminal commands", last updated 2024-01-07). The crate is published as `proctor-cli`, which installs the binary `proctor`. If the holder ever transfers the name, the crate moves.
- On GitHub, `indeedeng/proctor` (a Java A/B testing framework) shares the name. It is a different domain, so the README states what this proctor is in its first line.
