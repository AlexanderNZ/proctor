#!/usr/bin/env python3
"""Cut a release: pick the next version, write the release notes, edit the version, the CHANGELOG and the release record.

Five subcommands:

    release.py next-version --bump {patch,minor,major}
    release.py notes --version X.Y.Z
    release.py set-version --version X.Y.Z
    release.py apply --version X.Y.Z --date YYYY-MM-DD [--assets DIRECTORY]
    release.py check-record

Every subcommand reads the repository that `--repo` names (the current
directory by default). A failure writes one message to stderr and exits 1.
The script uses the standard library only.

The version lives in `[package].version` of `Cargo.toml`. `set-version` and
`apply` also set it in the entry of the package in `Cargo.lock`, so that
`cargo build --locked` passes. The release record, `nix/release.json`, names
the archives of one release for the Nix package `proctor-bin`.
"""

from __future__ import annotations

import argparse
import datetime
import hashlib
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import NamedTuple

DEFAULT_MANIFEST: str = "Cargo.toml"
DEFAULT_RECORD: str = "nix/release.json"

# The public repository that holds the releases. Each URL of the record starts with it.
REPOSITORY: str = "AlexanderNZ/proctor"
BINARY: str = "proctor"


class Target(NamedTuple):
    """A build target of a release: its Rust name, its archive type and the Nix system that uses it, if any."""

    triple: str
    extension: str
    nix_system: str | None


# The one list of targets. `.github/workflows/release.yml` builds the same triples and archive types (a test compares them).
# The Intel Mac archive has no Nix system: nixpkgs 26.11 dropped `x86_64-darwin`, so Intel Macs use the archive directly.
TARGETS: tuple[Target, ...] = (
    Target("aarch64-apple-darwin", "tar.gz", "aarch64-darwin"),
    Target("x86_64-apple-darwin", "tar.gz", None),
    Target("x86_64-unknown-linux-musl", "tar.gz", "x86_64-linux"),
    Target("aarch64-unknown-linux-musl", "tar.gz", "aarch64-linux"),
    Target("x86_64-pc-windows-msvc", "zip", None),
)

# A release tag is `v<major>.<minor>.<patch>` and nothing else.
TAG: re.Pattern[str] = re.compile(r"v(\d+)\.(\d+)\.(\d+)")

SHA256: re.Pattern[str] = re.compile(r"[0-9a-f]{64}")

# The conventional prefixes that get their own group in the notes, in the order of the groups.
GROUPS: list[tuple[str, str]] = [
    ("feat", "Features"),
    ("fix", "Fixes"),
    ("docs", "Documentation"),
    ("test", "Tests"),
    ("ci", "CI"),
]
OTHER: str = "Other changes"

# The start of a conventional subject: `feat:`, `fix(scope):` or `feat!:`.
PREFIX: re.Pattern[str] = re.compile(r"(" + "|".join(prefix for prefix, _title in GROUPS) + r")(?:\([^)]*\))?!?:")

Version = tuple[int, int, int]


class ReleaseError(Exception):
    """A condition that stops the release. The message names the input at fault."""


def git(repo: Path, *args: str) -> str:
    """Run git in the repository and return its standard output."""
    try:
        done = subprocess.run(["git", "-C", str(repo), *args], capture_output=True, text=True)
    except FileNotFoundError as error:
        raise ReleaseError("git is not installed or not on PATH") from error
    if done.returncode != 0:
        raise ReleaseError(f"git {' '.join(args)} failed in {repo}: {done.stderr.strip()}")
    return done.stdout


def release_tags(repo: Path) -> list[Version]:
    """The versions of the release tags of the repository, oldest first. A tag that is not `vX.Y.Z` is ignored."""
    found: list[Version] = []
    for name in git(repo, "tag", "--list").splitlines():
        match = TAG.fullmatch(name)
        if match:
            found.append((int(match[1]), int(match[2]), int(match[3])))
    return sorted(found)


def read_text(path: Path) -> str:
    if not path.is_file():
        raise ReleaseError(f"{path} does not exist")
    return path.read_text()


def parse_toml(path: Path) -> dict:
    try:
        return tomllib.loads(read_text(path))
    except tomllib.TOMLDecodeError as error:
        raise ReleaseError(f"{path} is not valid TOML: {error}") from error


def package_name(manifest: Path) -> str:
    """The name in the `[package]` table of `Cargo.toml`."""
    try:
        return parse_toml(manifest)["package"]["name"]
    except KeyError as error:
        raise ReleaseError(f"{manifest} has no package.name") from error


def package_version(manifest: Path) -> Version:
    """The version in the `[package]` table of `Cargo.toml`."""
    try:
        version = parse_toml(manifest)["package"]["version"]
    except KeyError as error:
        raise ReleaseError(f"{manifest} has no package.version") from error
    if not isinstance(version, str):
        raise ReleaseError(f"package.version in {manifest} must be a string X.Y.Z, not {version!r}")
    return parse_version(version, f"package.version in {manifest}")


def parse_version(text: str, source: str) -> Version:
    match = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", text)
    if not match:
        raise ReleaseError(f"{source} is {text!r}, but a version must be X.Y.Z with digits only")
    return int(match[1]), int(match[2]), int(match[3])


def show(version: Version) -> str:
    return ".".join(str(part) for part in version)


def next_version(repo: Path, manifest: Path, bump: str) -> Version:
    tags = release_tags(repo)
    if not tags:
        return package_version(manifest)
    major, minor, patch = tags[-1]
    if bump == "major":
        return major + 1, 0, 0
    if bump == "minor":
        return major, minor + 1, 0
    return major, minor, patch + 1


def consumer_impact(repo: Path) -> str:
    """The `### Consumer impact` subsection of the Unreleased section of the CHANGELOG, or "" when it has none.

    The subsection tells a consumer what it must do for the release, so the
    notes of the release carry it too. A repository with no CHANGELOG, or with
    no Unreleased heading, has no subsection.
    """
    changelog = repo / "CHANGELOG.md"
    if not changelog.is_file():
        return ""
    unreleased = re.search(r"^## \[Unreleased\][ \t]*(?:\n|\Z)(.*?)(?=^## |\Z)", changelog.read_text(), flags=re.MULTILINE | re.DOTALL)
    impact = unreleased and re.search(r"^### Consumer impact[ \t]*\n.*?(?=^### |\Z)", unreleased[1], flags=re.MULTILINE | re.DOTALL)
    return impact[0].strip() + "\n\n" if impact else ""


def release_notes(repo: Path, version: Version) -> str:
    """The Markdown notes of the commits since the newest release tag below `version`, merges left out.

    Without such a tag, the notes cover every commit. A group appears only when
    it holds a commit. Each group lists its commits oldest first. The
    `### Consumer impact` subsection of the Unreleased section of the
    CHANGELOG, when there is one, comes before the groups.
    """
    below = [tag for tag in release_tags(repo) if tag < version]
    since = f"v{show(below[-1])}" if below else None
    log = git(repo, "log", "--no-merges", "--topo-order", "--reverse", "--format=%h%x09%s", f"{since}..HEAD" if since else "HEAD")
    groups: dict[str, list[str]] = {title: [] for _prefix, title in GROUPS} | {OTHER: []}
    for line in log.splitlines():
        sha, _tab, subject = line.partition("\t")
        match = PREFIX.match(subject)
        title = next((title for prefix, title in GROUPS if match and match[1] == prefix), OTHER)
        groups[title].append(f"- {subject} ({sha})")
    if not any(groups.values()):
        raise ReleaseError(f"no commits since {since}, so there is nothing to release" if since else "the repository has no commits")
    return consumer_impact(repo) + "\n\n".join(f"### {title}\n\n" + "\n".join(lines) for title, lines in groups.items() if lines) + "\n"


def manifest_with_version(manifest_text: str, version: Version, manifest: Path) -> str:
    """The text of `Cargo.toml` with the version of the `[package]` table replaced."""
    table = re.search(r"^\[package\][ \t]*\n(.*?)(?=^\[|\Z)", manifest_text, flags=re.MULTILINE | re.DOTALL)
    if not table:
        raise ReleaseError(f"{manifest} has no [package] table")
    body, count = re.subn(r'^(version\s*=\s*)"[^"]*"', rf'\g<1>"{show(version)}"', table[1], count=1, flags=re.MULTILINE)
    if count == 0:
        raise ReleaseError(f'{manifest} has no line `version = "..."` in its [package] table')
    return manifest_text[: table.start(1)] + body + manifest_text[table.end(1) :]


def lock_with_version(lock_text: str, name: str, version: Version, lock: Path) -> str:
    """The text of `Cargo.lock` with the version of the entry of the package `name` replaced."""
    entry = re.compile(rf'^(name = "{re.escape(name)}"\nversion = )"[^"]*"', flags=re.MULTILINE)
    text, count = entry.subn(rf'\g<1>"{show(version)}"', lock_text)
    if count != 1:
        raise ReleaseError(f'{lock} has {count} entries for the package "{name}", but it must have exactly one')
    return text


def version_changes(manifest: Path, version: Version) -> dict[Path, str]:
    """The new text of `Cargo.toml` and `Cargo.lock` for `version`, for each file that does not hold it already.

    Both files are read and checked before the caller writes either.
    """
    lock = manifest.parent / "Cargo.lock"
    manifest_text, lock_text = read_text(manifest), read_text(lock)
    name = package_name(manifest)
    changes: dict[Path, str] = {}
    if package_version(manifest) != version:
        changes[manifest] = manifest_with_version(manifest_text, version, manifest)
    new_lock = lock_with_version(lock_text, name, version, lock)
    if new_lock != lock_text:
        changes[lock] = new_lock
    return changes


def with_entry(changelog_text: str, repo: Path, version: Version, date: str, changelog: Path) -> str:
    """The text of the CHANGELOG with a dated entry directly under `## [Unreleased]`.

    The entry takes the body of the Unreleased section, and the section is left
    empty. When the body is empty, the entry takes the release notes instead.
    """
    unreleased = re.search(r"^## \[Unreleased\][ \t]*(?:\n|\Z)(.*?)(?=^## |\Z)", changelog_text, flags=re.MULTILINE | re.DOTALL)
    if not unreleased:
        raise ReleaseError(f"{changelog} has no `## [Unreleased]` heading")
    body = unreleased[1].strip() or release_notes(repo, version).strip()
    entry = f"## [Unreleased]\n\n## [{show(version)}] - {date}\n\n{body}\n"
    rest = changelog_text[unreleased.end() :]
    return changelog_text[: unreleased.start()] + entry + ("\n" + rest if rest else "")


def asset_name(version: Version, target: Target) -> str:
    return f"{BINARY}-v{show(version)}-{target.triple}.{target.extension}"


def asset_url(version: Version, target: Target) -> str:
    """The one URL rule of the release record: where the archive of the target sits in the release of the version."""
    return f"https://github.com/{REPOSITORY}/releases/download/v{show(version)}/{asset_name(version, target)}"


def archive_checksum(assets: Path, version: Version, target: Target) -> str:
    """The SHA-256 of the archive of the target in the directory `assets`, checked against its `.sha256` file.

    The `.sha256` file is the one that `sha256sum` writes: the hash, then the
    file name. A hash that the archive does not have stops the release.
    """
    archive = assets / asset_name(version, target)
    recorded_file = assets / f"{archive.name}.sha256"
    if not archive.is_file():
        raise ReleaseError(f"{archive} does not exist")
    fields = read_text(recorded_file).split()
    recorded = fields[0] if fields else ""
    if not SHA256.fullmatch(recorded):
        raise ReleaseError(f"{recorded_file} does not start with a SHA-256 hash in lower-case hexadecimal")
    actual = hashlib.sha256(archive.read_bytes()).hexdigest()
    if actual != recorded:
        raise ReleaseError(f"{archive} has the SHA-256 {actual}, but {recorded_file} says {recorded}")
    return actual


def record_text(version: Version, assets: Path) -> str:
    """The text of `nix/release.json` for the archives in the directory `assets`: one asset for each Nix system.

    Each archive of each target must be in the directory with a matching `.sha256` file.
    """
    # Every archive is checked, also the ones that the record does not list.
    checksums = {target: archive_checksum(assets, version, target) for target in TARGETS}
    record = {
        "version": show(version),
        "assets": {
            target.nix_system: {"url": asset_url(version, target), "sha256": checksums[target]}
            for target in TARGETS
            if target.nix_system
        },
    }
    return json.dumps(record, indent=2) + "\n"


def check_record(record: Path) -> None:
    """Fail unless the release record is well formed and each asset belongs to the release that the record names.

    The check reads the record only and downloads nothing.
    """
    try:
        data = json.loads(read_text(record))
    except json.JSONDecodeError as error:
        raise ReleaseError(f"{record} is not valid JSON: {error}") from error
    if not isinstance(data, dict) or not isinstance(data.get("version"), str) or not isinstance(data.get("assets"), dict):
        raise ReleaseError(f'{record} must be an object with a string "version" and an object "assets"')
    version = parse_version(data["version"], f"version in {record}")
    by_system = {target.nix_system: target for target in TARGETS if target.nix_system}
    for system, asset in data["assets"].items():
        if system not in by_system:
            raise ReleaseError(f"{record} lists the system {system!r}, but the systems are {', '.join(sorted(by_system))}")
        if not isinstance(asset, dict) or set(asset) != {"url", "sha256"}:
            raise ReleaseError(f'{record}: the asset of {system} must be an object with "url" and "sha256" only')
        expected = asset_url(version, by_system[system])
        if asset["url"] != expected:
            raise ReleaseError(f"{record}: the url of {system} is {asset['url']!r}, but the release v{show(version)} has {expected!r}")
        if not isinstance(asset["sha256"], str) or not SHA256.fullmatch(asset["sha256"]):
            raise ReleaseError(f"{record}: the sha256 of {system} must be 64 lower-case hexadecimal digits")


def apply(repo: Path, manifest: Path, record: Path, version: Version, date: str, assets: Path | None) -> list[Path]:
    """Set the version in `Cargo.toml` and `Cargo.lock`, add the CHANGELOG entry, and write the release record.

    The record is written only when `assets` names a directory. Each part is
    skipped when it is already done, so a second call changes nothing. Every
    file is read and checked before any is written.
    """
    changelog = repo / "CHANGELOG.md"
    changes = version_changes(manifest, version)
    changelog_text = read_text(changelog)
    if not re.search(rf"^## \[{re.escape(show(version))}\] - ", changelog_text, flags=re.MULTILINE):
        changes[changelog] = with_entry(changelog_text, repo, version, date, changelog)
    if assets is not None:
        text = record_text(version, assets)
        if not record.is_file() or record.read_text() != text:
            changes[record] = text
    for path, text in changes.items():
        path.write_text(text)
    return list(changes)


def version_argument(text: str) -> Version:
    """The `type` of a `--version` argument: a bad value is a usage error that names it."""
    try:
        return parse_version(text, "--version")
    except ReleaseError as error:
        raise argparse.ArgumentTypeError(str(error)) from error


def date_argument(text: str) -> str:
    """The `type` of a `--date` argument: a real calendar date written `YYYY-MM-DD`."""
    try:
        if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", text):
            raise ValueError
        datetime.date.fromisoformat(text)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"--date is {text!r}, but a date must be a real date written YYYY-MM-DD") from error
    return text


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="release.py", description=__doc__.split("\n\n")[0])
    parser.add_argument("--repo", type=Path, default=Path("."), help="the repository to read (default: the current directory)")
    parser.add_argument(
        "--manifest", type=Path, default=Path(DEFAULT_MANIFEST),
        help=f"the Cargo.toml that holds the version, relative to --repo; Cargo.lock sits beside it (default: {DEFAULT_MANIFEST})",
    )
    parser.add_argument(
        "--record", type=Path, default=Path(DEFAULT_RECORD),
        help=f"the release record, relative to --repo (default: {DEFAULT_RECORD})",
    )
    commands = parser.add_subparsers(dest="command", required=True)
    bump = commands.add_parser("next-version", help="print the next version")
    bump.add_argument("--bump", required=True, choices=["patch", "minor", "major"])
    notes = commands.add_parser("notes", help="print the release notes from the commits")
    notes.add_argument("--version", required=True, type=version_argument)
    setter = commands.add_parser("set-version", help="set the version in Cargo.toml and Cargo.lock only")
    setter.add_argument("--version", required=True, type=version_argument)
    edit = commands.add_parser("apply", help="set the version, add the CHANGELOG entry and, with --assets, write the release record")
    edit.add_argument("--version", required=True, type=version_argument)
    edit.add_argument("--date", required=True, type=date_argument)
    edit.add_argument("--assets", type=Path, help="the directory of the archives and their .sha256 files; with it, the release record is written")
    commands.add_parser("check-record", help="check the release record")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    repo: Path = args.repo
    manifest = repo / args.manifest
    try:
        if args.command == "next-version":
            print(show(next_version(repo, manifest, args.bump)))
        elif args.command == "notes":
            print(release_notes(repo, args.version), end="")
        elif args.command == "set-version":
            changes = version_changes(manifest, args.version)
            for path, text in changes.items():
                path.write_text(text)
            if changes:
                print(f"set {show(args.version)} in " + " and ".join(path.name for path in changes))
            else:
                print(f"nothing to change: {show(args.version)} is already set")
        elif args.command == "apply":
            changed = apply(repo, manifest, repo / args.record, args.version, args.date, args.assets)
            if changed:
                print(f"applied {show(args.version)} to " + " and ".join(path.name for path in changed))
            else:
                print(f"nothing to change: {show(args.version)} is already applied")
        elif args.command == "check-record":
            check_record(repo / args.record)
            print(f"{args.record} is well formed")
        return 0
    except ReleaseError as error:
        print(f"release.py: error: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
