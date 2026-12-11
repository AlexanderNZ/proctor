# Design: the release flow

Status: **accepted** 2026-12-10, revised the same day after the first blind review: the release job installs nothing from a package registry, every archive's checksum is checked, and the record lists only Nix systems the flake supports. Revised again the same day: each release also publishes the crate to crates.io (§ Publishing to crates.io).

## Goals

1. **The same flow as delegate.** A maintainer starts a release by hand on `main` and picks the part of the version to raise. A script picks the version, writes the notes and the changelog entry. The Rust test suite and the release-record check run on the release tree. Then come one `release: vX.Y.Z` commit, an annotated tag, and a GitHub release. A red step stops the release before any commit or tag.
2. **Prebuilt binaries on every release**, for macOS (arm64, x86_64), Linux (x86_64, arm64, statically linked) and Windows (x86_64), with SHA-256 checksums.
3. **A Nix consumer downloads a binary and builds nothing.** A consumer such as a nix-darwin or home-manager configuration pins a release tag. It gets the release binary for its system, with a hash that Nix checks. It compiles nothing and runs no test suite.
4. **`cargo install proctor-cli` works** for anyone with a Rust toolchain, from the same release.

Out of scope: installer scripts, Homebrew, macOS notarisation, and the docs site.

## The workflow (`.github/workflows/release.yml`)

Run by hand (`workflow_dispatch`) on `main`. Inputs:
- `bump`: `patch`, `minor` or `major`. The first release takes the version in `Cargo.toml`, `0.1.0`.
- `dry-run`: a boolean, default `false`. A dry run does every step up to the commit, then stops. It uploads the archives and the notes as workflow artifacts, so the whole flow can be tested on GitHub with no release.

One concurrency group, `release`, with `cancel-in-progress: false`, so two releases never race for a tag.

| Job | Runs on | What it does |
|---|---|---|
| `plan` | ubuntu | Checks out the full history. Runs `scripts/release.py next-version --bump <bump>`. Fails if the tag `v<version>` exists. Outputs the version. |
| `build` (matrix, needs `plan`) | one runner per target | Checks out the same commit. On a Linux musl target, installs `musl-tools` and builds C code with `musl-gcc`, because the tree-sitter grammars are C (a build job holds no write token, so it may install). Runs `scripts/release.py set-version` (in the job's copy only), which sets the version in `Cargo.toml` and `Cargo.lock`. Runs `cargo build --release --locked --target <target>`. Runs the built binary with `--version` where the runner can run it, and checks the output names the version. Packs `proctor-v<version>-<target>.tar.gz` (`.zip` on Windows), holding the binary, `LICENSE` and `README.md`. Writes its SHA-256. Uploads both as an artifact. |
| `release` (needs `build`) | ubuntu | Checks out the same commit and downloads every archive. Writes the neutrality denylist from the secret, as `ci.yml` does. Runs `scripts/release.py notes`, then `scripts/release.py apply` (see below), which checks every archive against its checksum file, Windows included. Runs `cargo test --locked` and `scripts/release.py check-record` on that tree. It installs nothing from a package registry: this job holds a write token and the attestation identity, so it runs only the standard library, the Rust toolchain and pinned GitHub actions. The script's own pytest suite runs in CI (`nix flake check`), where a broken script blocks the merge long before a release. If `dry-run` is set, it uploads the notes and the applied diff and stops. Otherwise it commits `release: v<version>`, pushes `main`, creates the annotated tag `v<version>`, and runs `gh release create` with the notes, every archive and a `SHA256SUMS` file. |

Build targets:

| Target | Runner | Nix system |
|---|---|---|
| `aarch64-apple-darwin` | `macos-latest` | `aarch64-darwin` |
| `x86_64-apple-darwin` | `macos-latest`, cross-compiled | none (nixpkgs 26.11 dropped `x86_64-darwin`; Intel Macs use the archive directly) |
| `x86_64-unknown-linux-musl` | `ubuntu-latest` | `x86_64-linux` |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` | `aarch64-linux` |
| `x86_64-pc-windows-msvc` | `windows-latest` | none |

The Linux binaries are static (musl), so they run on any Linux distribution, NixOS included, with no patching of the dynamic loader.

If `main` moves while the workflow runs, the push of the release commit fails. That is a non-fast-forward error, and no tag and no release exist. Run the release again.

## The release record (`nix/release.json`)

`scripts/release.py apply` writes this file in the release commit, from the downloaded archives:

```json
{
  "version": "0.1.0",
  "assets": {
    "aarch64-darwin": { "url": "https://github.com/AlexanderNZ/proctor/releases/download/v0.1.0/proctor-v0.1.0-aarch64-apple-darwin.tar.gz", "sha256": "<hex>" },
    "x86_64-linux":   { "url": "…", "sha256": "<hex>" },
    "aarch64-linux":  { "url": "…", "sha256": "<hex>" }
  }
}
```

The file in the commit that a tag names describes the binaries of that same tag. On `main` between releases, it describes the latest release. The archives are built from the release commit's parent with only the version changed, so the binary's `--version` output matches the tag.

## The flake package (`packages.<system>.proctor-bin`)

The flake reads `nix/release.json`. For the current system, it defines `proctor-bin`:
- a `fetchurl` of the asset, with the recorded hash;
- an unpack that installs `bin/proctor`;
- no compiler, no Cargo, no test.

A system with no asset has no `proctor-bin`. `packages.default` stays the source build, for development and for `nix flake check`.

A consumer pins a tag and uses the binary package:

```nix
inputs.proctor.url = "github:AlexanderNZ/proctor/v0.1.0";
inputs.proctor.inputs.nixpkgs.follows = "nixpkgs";
# …
home.packages = [ inputs.proctor.packages.${pkgs.stdenv.hostPlatform.system}.proctor-bin ];
```

A flake check, `release-record`, checks the file: it parses, each listed system has an `https://github.com/AlexanderNZ/proctor/releases/download/v<version>/` URL and a 64-hex-digit hash, and `version` agrees with the tags in the URLs. It does not download anything.

## The release script (`scripts/release.py`)

The script is adapted from delegate's `scripts/release.py`. It uses the Python standard library only, and it keeps delegate's subcommands and rules:
- tags are `vX.Y.Z`;
- notes are grouped by conventional-commit prefix;
- a `### Consumer impact` subsection of the changelog goes first in the notes;
- `CHANGELOG.md` follows Keep a Changelog.

It changes in three ways:
- The version source is `[package].version` in `Cargo.toml`. `set-version` and `apply` also update the `proctor-cli` entry in `Cargo.lock`, so `cargo build --locked` passes.
- `apply --assets <directory>` writes `nix/release.json` from the archives and their checksums in that directory.
- A new subcommand, `set-version --version X.Y.Z`, changes only `Cargo.toml` and `Cargo.lock`. The build jobs use it.

Its tests are pytest tests in `scripts/tests/`, adapted from delegate's `tests/test_release.py`, plus tests for the Cargo and Nix changes. A flake check, `release-script`, runs them, with `git` and `pytest` from nixpkgs.

A copy of delegate's script is a second copy of one rule. If the two drift, extract a shared release tool; until then, each repository's tests hold its own copy to the same behaviour.

## Publishing to crates.io

Each release also publishes the crate `proctor-cli`, so `cargo install proctor-cli` installs the binary `proctor`.

- **`Cargo.toml`** drops `publish = false` and gains an `include` list, so the published crate holds only what a build needs: `src/`, `Cargo.toml`, `Cargo.lock`, `LICENSE` and `README.md`. No docs, scripts, tests or agent files go to crates.io.
- **Before the commit**, in the same step as the test suite, the `release` job runs `cargo publish --dry-run --locked --allow-dirty`. It packages the crate and builds it from the package, with no token. `--allow-dirty` is needed because the release edits (version, changelog, record) are on disk and not committed yet; cargo refuses a dirty tree without it. The real publish below runs on the committed, clean tree and takes no such flag. A crate that will not package stops the release before any commit, tag or upload.
- **Last of all**, after the GitHub release exists, the job runs `cargo publish --locked` with the repository secret `CARGO_REGISTRY_TOKEN`. A dry run skips it, like every other step that publishes.
- **Why last:** a crates.io version can be yanked but never deleted or replaced, so it is the least reversible step. Everything that can fail cheaply fails first.
- **If it fails** (an expired token, a network error), the tag and the GitHub release already exist and are correct. A maintainer reruns only the publish, from the tag: `git checkout v<version> && cargo publish --locked`. The docs say so.

## Supply chain

The `release` job attests the build provenance of each archive with `actions/attest-build-provenance`. Anyone can check where a binary came from with `gh attestation verify`. The Nix consumer relies on the hash in `nix/release.json`, which sits in a commit of the repository that the consumer pins.

## Acceptance

1. A dry run on GitHub (`dry-run: true`) builds all five archives, shows the notes and the applied diff, and makes no commit, tag or release.
2. The test suite of the script passes in `nix flake check`. It covers the rules of delegate's script, `set-version` on `Cargo.toml` and `Cargo.lock`, and `nix/release.json` written from a directory of fake archives.
3. The `release-record` flake check passes on the committed `nix/release.json`, and fails on a bad URL, a bad hash or a version mismatch.
4. After the first real release, `nix build github:AlexanderNZ/proctor/v0.1.0#proctor-bin` on aarch64-darwin downloads the archive, builds nothing from source, and `result/bin/proctor --version` prints `proctor 0.1.0`.

## Files

`.github/workflows/release.yml` (new), `scripts/release.py` and `scripts/tests/` (new), `CHANGELOG.md` (new), `nix/release.json` (new, with no assets until the first release), and changes to `flake.nix`. Most of these are hotspots, so the brief of this ticket names them as authorised for the specialist.
