# #22: source-edit paths: a ./ glob guards nothing, and matching is lexical only

Issue: https://github.com/AlexanderNZ/proctor/issues/22

Gaps that the blind review of #9 found in the `source-edit` guard's path matching. None blocks #9, but the first breaks a promise of the design.

## 1. A glob that starts with `./` silently guards nothing (medium)

`paths = ["./src/**"]` loads with no error and never matches. The path being compared has no `./` component once the repository root is stripped from it. The gate then guards nothing and says nothing. `docs/design/read-first-gate.md` says a typo must never quietly switch a gate off.

## 2. Path matching is lexical only (low)

An edit is checked on the path as the harness gives it, so it isn't covered when the path:
- goes through a symlink to the repository (for example `/var` and `/private/var` on macOS), or
- uses a different letter case on a case-insensitive file system (`SRC/lib.rs`).

The design doesn't record this limit.

## 3. A glob with `:` as its second character is refused as a drive prefix (low)

On Unix, `a:b/**` is a valid relative name, but it's refused, and the message ("no leading / and no ..") doesn't name the real cause.

## Acceptance criteria

- [ ] A `paths` or `except` glob with a leading `./` either matches as if the `./` weren't there, or is a configuration error that makes the gate visibly broken; a test covers it. (The coordinator picks one before this starts.)
- [ ] An edit through a symlinked spelling of the repository is matched the same as the real path, or `docs/design/read-first-gate.md` records the limit
- [ ] Case-insensitive file systems: the design records whether matching follows the file system's case rule, and a test pins the chosen behaviour
- [ ] The drive-prefix check only applies on Windows, or its message names the drive-prefix reason; a test covers `a:b/**`


## Coordinator rulings (maintainer and coordinator, 2026-12-12)

1. **A leading `./` is ignored** (maintainer ruling). `./src/**` in `paths` or `except` matches as `src/**`. Strip the `./` once, where a glob is read, so every later step sees the plain glob. A test shows that `./src/**` guards an edit to `src/lib.rs`, and the test fails when the strip is removed. Record the rule in `docs/design/read-first-gate.md`.
2. **Matching stays lexical.** Do not canonicalise the edited path. Record in `docs/design/read-first-gate.md` that an edit through a symlinked spelling of the repository (for example `/var` and `/private/var` on macOS) is not matched, and why: the file of an edit can be new, so it has no canonical path yet.
3. **Matching is case-sensitive on every file system.** Record this in the design. A test pins it: with `paths = ["src/**"]`, an edit to `SRC/lib.rs` is not guarded.
4. **A glob with `:` as its second character is refused on every OS**, so one configuration means the same on every OS. The message names the real reason: the glob looks like a Windows drive prefix. A test covers `a:b/**` and checks the message.

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
