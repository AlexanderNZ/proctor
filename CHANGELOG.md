# Changelog

This file lists the changes of each release of `proctor`. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The version follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

An entry starts with the subsection `### Consumer impact` when the release needs an action of a consumer: for example, a change of the format of a finding, a rule that is now on by default, or a change in the `.proctor/` configuration. The subsection names each action. `scripts/release.py` keeps the subsection in the entry of the release, and puts it first in the notes of the GitHub release.

## [Unreleased]

### Consumer impact

- **R1 `no-swallowed-error` is narrower in Java, TypeScript and C#.** A `catch` is a finding only when its body is empty, holds only comments, or holds only logging. A catch of every error (`Exception`, `Throwable`, or a bare `catch`) that does real work, such as setting an error state or returning a fallback, is no longer a finding. If you wrote an `allow` comment for such a handler, that comment now suppresses nothing, which is an `allow-suppresses-nothing` finding and always `required`: remove the comment when you upgrade. Rust's R1 is unchanged.
- **`[packs]` is a new, optional top-level table** (`docs/design/packs.md`). Before a repository adds it, install this release on every machine and in CI, and where your harness hooks run: an older proctor treats the table as an unknown key, calls the file broken, and its hooks refuse agents' searches and edits in that repository. A repository that doesn't add `[packs]` needs no action.
- The error for an unknown top-level key in `.proctor/config.toml` now names three tables (`[rules]`, `[check]` and `[packs]`), so the text of a hook's refusal for such a file changes.

### Notes

- Four new rules, each off until a repository names it or switches on the `core` pack: R7a `no-endless-loop`, R7b `no-call-without-timeout`, F2 `no-flag-argument` and F7 `no-sleep-to-wait`, in Rust, Java, TypeScript and C# (R7b has no C# pattern: `HttpClient` has a default timeout). `proctor explain <rule>` gives each one's recommended level.
- `proctor packs` shows what a repository could switch on, and `proctor explain core` explains the pack.
- F7 checks large TypeScript files in linear time: on a 2,000-file repository, `proctor check` with all five rules went from 69 seconds to 9 seconds.

## [0.2.0] - 2026-12-11

### Consumer impact

- Add the `proctor hook post-tool` entry to your harness hooks in the same change that upgrades proctor. The after-hook, on `PostToolUse` with no matcher, now opens a gate: `codegraph explore` no longer opens the code-index gate in `proctor hook pre-tool`. With only the `pre-tool` entry, no gate ever opens, and every code search stays refused. See "Harness setup" in the README.
- A failed `codegraph explore` no longer opens the code-index gate in Claude Code, which runs the after-hook for a call that succeeded only (it sends a failed call to `PostToolUseFailure`). Codex runs the after-hook also for a failed command, and reports no exit status: its shell result is the output text only. So in Codex, any finished `codegraph explore` opens the code-index gate, also a failed one.
- On a harness with no Read tool (Codex), the refusal of an edit by the read-first gate also says that a plain `cat <file>` of the whole file counts.
- Every refusal now ends with a note to send the same call again after you did what it asks. A refusal in a session where the post-tool hook has not run also says that the hook may not be installed.
- Building from source (`cargo install proctor-cli`) needs Rust 1.90 or later; it was 1.88. The release binaries and the Nix package are unaffected.

## [0.1.0] - 2026-12-10

### Features

- feat(hook): add proctor hook pre-tool, the precondition gate (381c8b4)
- feat(release): the release script and its tests (60a0635)
- feat(release): the changelog and the empty release record (6df0909)
- feat(nix): the proctor-bin package and the release-record and release-script checks (2a928b2)

### Fixes

- fix(ci): the MSRV is 1.88 (5d0b09f)
- fix(hook): a broken gate stays inside where it could apply, and review findings F2-F6 (1377654)
- fix(release): the record lists three Nix systems, every archive is checked, and the tests read the real targets (603e232)

### Documentation

- docs(design): propose the precondition gate (1b470f0)
- docs(design): rule how a broken gate configuration behaves (62e9646)
- docs(agents): every review answers the design-truth questions (a75801d)
- docs(design): propose the release flow (bf1e30b)
- docs(design): accept the release flow (8acf9e8)
- docs(design): propose the read-first gate, the check engine and pattern rules (381e682)
- docs(design): the check engine names the dependencies of the full format (72e98ab)
- docs(design): the release job installs nothing from a registry and records only flake systems (6468346)
- docs(design): rewrite the read-first gate design so it reads clearly (4cd7b8a)
- docs(design): rewrite the check engine and pattern rule designs so they read clearly (9402aa4)
- docs(design): each release publishes the crate to crates.io (84da13e)
- docs(design): keep the release goals in one list (474d9eb)
- docs(design): the publish dry run runs on the uncommitted release tree (0a91be0)

### Tests

- test(hook): kill the surviving mutants of the first mutation run (ac35919)

### CI

- ci(release): the release workflow builds five targets and releases from main (5643e7c)
- ci(release): the release job installs nothing and a dry-run flag is not repeated (8a0c6e7)
- ci(release): drop a comment that the fix-up made untrue (efba379)
- ci(release): publish the crate to crates.io after the GitHub release (70a25a1)

### Other changes

- chore: proctor foundation: crate, flake checks, CI, agent pair and design decisions (f31071b)
- build: accept the precondition gate design and add the toml dependency (99cee6b)
- style(nix): format flake.nix with nixfmt (bb9ef0d)
