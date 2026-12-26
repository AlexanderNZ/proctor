# Changelog

This file lists the changes of each release of `proctor`. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). The version follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

An entry starts with the subsection `### Consumer impact` when the release needs an action of a consumer: for example, a change of the format of a finding, a rule that is now on by default, or a change in the `.proctor/` configuration. The subsection names each action. `scripts/release.py` keeps the subsection in the entry of the release, and puts it first in the notes of the GitHub release.

## [Unreleased]

### Consumer impact

- **`proctor explain` names the languages of a pattern rule.** The facts line above a rule's explanation now ends with its languages, the languages of its patterns: `pack: core (edition 2); recommended level: report-only; languages: Java, TypeScript, TSX, C#`. Each pattern rule's line in `proctor explain <pack>` ends the same way. The help of each rule in `--format sarif` is that text, so it changes too. A boundary rule's lines don't change: its explanation names its languages (`docs/design/language-rules.md`).

## [0.5.0] - 2026-12-22

### Consumer impact

- **`proctor layers draft` drafts Java.** For each Java project (the folder that holds a source root's `src`), each package directly under its base package (the longest package that all files of its main roots share) is a layer, the files directly in the base package are the layer `root`, and each `src/test/java/` root is one layer, `test` (`docs/design/java-draft.md`). The `may-import` lists hold the Java imports that L1 follows. The lines at the top change: a new line names each project's base package, a new line counts the Java files that give no source root, the line `N Java and C# files aren't in this draft` now counts C# files only, and `no Rust or TypeScript files` is now `no Rust, TypeScript or Java files`. A Java file that is not UTF-8 now stops the draft with exit code 2 and names the file, as it stops `proctor check`. A draft of a repository with Java holds more layers than before: read it again before you save it.
- **`proctor packs` counts Java files.** The `found` line of `layers` is now `found: N Rust, TypeScript and Java files; a draft has N layers; …`, and its count of layers holds the Java layers. A script that reads the output of `proctor packs` sees the new words.
- **One import of split layers, one count, and one fingerprint for each finding.** A Java wildcard of a package whose files are in several layers gives one L1 finding for each layer, and the layer is now part of the fingerprint of each, so SARIF code scanning keeps them apart. Every other finding keeps its fingerprint. The count line on stderr counts such an import once (`docs/design/java-imports.md`).
- **L1 `no-undeclared-layer-import` follows Java imports, on trial.** A Java `import` that names a committed `.java` file under a source folder now has a target, and L1 judges it as it judges a Rust or TypeScript import (`docs/design/java-imports.md`). The `layers` pack is now at **edition 4**: Java joins L1 at that edition, and no rule is new. In a repository whose `layers` pack has `reviewed` below 4, the Java findings are `report-only`, and the Rust and TypeScript findings keep their level. Each `proctor check` there prints a changed note on stderr that names `no-undeclared-layer-import for Java`. See the findings with `proctor check --include-report-only`, then set `packs.layers.reviewed = 4`. `proctor packs` shows `on trial: no-undeclared-layer-import (Java)`.
- **L2 `no-layer-cycle` follows Java imports, on trial.** A cycle closed through a Java import is now a finding (`docs/design/java-imports.md`). Java joins L2 at edition 4 of the `layers` pack, as it joined L1. In a repository whose `layers` pack has `reviewed` below 4, L2 judges twice: the arrows of Rust and TypeScript at the level of the rule, then all the arrows, and the findings that only the second pass finds are `report-only`. So a Java import never makes a Rust or TypeScript finding fail a build. The note on stderr now names `no-layer-cycle for Java`, and `proctor packs` shows `no-layer-cycle (Java)` among the rules on trial. See the findings with `proctor check --include-report-only`, then set `packs.layers.reviewed = 4`. A `[rules]` line that names `no-layer-cycle` gives every finding its own level, with no trial.
- **A `[rules]` line gives the Java findings of L1 its level.** A repository that names `no-undeclared-layer-import` in `[rules]` gets its Java findings at the named level, with no trial. Read the first run of `proctor check` in such a repository before you merge it.
- **L1 and L2 follow a Java type written in full in the code.** A dotted name such as `com.acme.web.Session s;`, `new com.acme.web.Session()` or `com.acme.web.Session.MAX`, with no import, is followed as an import is, when its first part is the first part of a package that a checked Java file declares and it names a committed file under a source folder (`docs/design/java-imports.md`). It is on trial with the Java imports: `report-only` until `packs.layers.reviewed = 4`, unless a `[rules]` line names the rule. A name in a comment or a string is not read. The count line on stderr counts a full name that leads to a file as an import.
- **A Java-only repository can run L1.** The error that stopped L1 and L2 where only Java files were in layers now stops the run only when no import of a Rust, TypeScript or Java file leads to a file. Its text names Java.
- **The notes on stderr change.** The count line counts Java imports. The line `N Java and C# files are in layers; L1 and L2 don't follow their imports yet` is now `N C# files are in layers; L1 and L2 don't follow their usings yet`, and it counts no Java file. A script that reads stderr of `proctor check` sees the new lines.
- **New L1 and L2 findings for a repository whose `tsconfig.json` sets only `baseUrl`** (no `paths`). A bare import that names a committed file under `baseUrl` (`import { Order } from "domain/order"` with `"baseUrl": "src"`) now has a target, so L1 and L2 judge it as they judge a relative import. The findings arrive at the rule's level, with no trial, as `docs/design/packs.md` allows for a rule that learns a new form. Read the first run of `proctor check` in such a repository before you merge it.
- **New L1 and L2 findings for a repository whose layers hold aliased TypeScript.** A file that a `tsconfig.json` with `paths` governs used to stop the run, so no such repository had its aliased files in layers. Now an import through an alias (`@/lib/money`) is followed to the file it names, and judged like a relative one.
- **A `tsconfig.json` over a TypeScript file in a layer must be strict JSON now.** proctor reads the nearest `tsconfig.json` of each such file and the files it `extends`, and it stops with exit code 2 on a file with a comment or a trailing comma, naming the file. Before, only the key `"paths"` was looked for in the text. A relative `extends` must name a committed file, and the chain must not go round in a circle: each is an exit code 2 that names the file. A `tsconfig*.json` with a `"paths"` key that the nearest `tsconfig.json` does not extend (for example `tsconfig.app.json` beside a `tsconfig.json` that only holds `references`) still stops the run, and the message now names both files. A rule on trial never stops the run: L2 on trial does not run, and says nothing.
- **`proctor layers draft` drafts aliased TypeScript files.** It used to leave out each TypeScript file under a `tsconfig` with `"paths"`, with the review line `# review: <path> sets "paths", so …`. Now it reads the `tsconfig` files as `proctor check` does, and an aliased import is an arrow like any other. A file under a `tsconfig` that `proctor check` can't read (not valid JSON, an `extends` that names no committed file, a circle, or a `"paths"` key that no chain reads) is still left out, with a review line that names the file and the reason. A draft of such a repository now holds more layers and arrows than before: read it again before you save it.
- **The count line on stderr changes** for a repository with aliases: the imports that proctor now follows move from `not followed` to the other counts.

### Notes

- L1 follows Java imports (`docs/design/java-imports.md`). proctor takes the source roots from the `package` lines of the checked Java files, and follows an import to the longest leading part of its name that is a committed `.java` file under a root, the root of the importing file first. A nested type, an `import static` and a wildcard of a type lead to the file of the type. A wildcard of a package leads to each layer that holds a file of its folder. L3 reads the name as written and is unchanged. A type written out in full in the code is followed too. The Java example repository of L1 holds the marked lines and the near misses.
- L1 `no-undeclared-layer-import` and L2 `no-layer-cycle` follow TypeScript path aliases (`docs/design/ts-aliases.md`). proctor reads `compilerOptions.paths` and `compilerOptions.baseUrl` of the nearest `tsconfig.json` and of the files it `extends` (a string or a list, relative paths from the file that wrote them, `${configDir}`), and resolves an import that is not relative in the order of TypeScript: `paths` (the longest prefix wins, targets in order), then `baseUrl`. A target in `node_modules` or one that names no committed file is a library. The rule L3 reads the string as written and is unchanged. It does not read an alias that only a bundler sets, the `"imports"` map of a `package.json`, `paths` in a base inside a package, or a workspace package name.
- The TypeScript example repository of L1 has an aliased tree, and the benchmark repository has a `ts/tsconfig.json` with `"@/*"`.

## [0.4.0] - 2026-12-16

### Consumer impact

- **Install this release everywhere first** (every machine, CI, and where your harness hooks run) before a repository adds a `[layers]` table. On a `[layers]` table, an older `proctor check` stops with exit code 2, and its hooks call the file broken and refuse agents' searches and edits in that repository.
- **A new note on stderr, for each repository that uses `core`.** `core` is now at edition 2, and its new rule C1 `no-catch-all` runs on trial in a repository that reviewed `core` at edition 1. Each `proctor check` there prints: `proctor: core is at edition 2 and you reviewed edition 1. On trial, running report-only: no-catch-all. See its findings with ...`. C1 is `report-only`, so it prints no finding, reaches no agent and fails no build. Read its findings with `proctor check --include-report-only`, then set `packs.core.reviewed = 2` to end the note. A `[rules]` line for `no-catch-all` (`"off"` too) also ends it. A script that reads stderr of `proctor check` sees the new line.
- **`proctor packs` prints a second block, `layers`, after `core`.** Its `found` line counts what `proctor layers draft` finds: ``found: 143 Rust and TypeScript files; a draft has 5 layers; 2 arrows on a cycle today. See `proctor layers draft` ``, or `found: nothing found` when there is nothing to draft. A script that reads the output of `proctor packs` sees the new block.
- **`proctor packs` now exits 2 on a `[check]` table that `proctor check` refuses, and on a source file that cannot be read.** The `found` line of `layers` counts the checked files, so a bad `check.exclude` stops the command, as it stops `proctor layers draft`.

### Notes

- C1 `no-catch-all`, the first rule to join `core` after it was made: a `catch` that takes every error and rethrows none. It is in Java (`Exception` or `Throwable`, alone, in a multi-catch or with the package), TypeScript and TSX (a bare `catch { … }`) and C# (`Exception`, also `System.Exception` and `global::System.Exception`, and a bare `catch`; never one with a `when` filter). A `catch` with a `throw` anywhere in its body is not flagged. Rust has no pattern, and `proctor explain no-catch-all` says why. Its recommended level is `report-only`. `proctor packs` shows `; on trial: no-catch-all` for `core`, and `proctor explain core` lists C1 at edition 2.
- A repository's `.proctor/config.toml` can hold a `[layers]` table: one `[layers.<name>]` table for each layer, with `paths`, an optional `except`, and `may-import`. `proctor check` reads the table whenever it exists and stops with exit code 2 on a glob that is not valid, is absolute, holds `..` or is empty, on a layer with no `paths`, with no `may-import`, named `any` or with a name that holds a character besides ASCII letters, digits, `-` and `_`, on a `may-import` entry that names no layer, and on an unknown key in a layer. `proctor check` also compares the map with the files that git would commit, and stops with exit code 2 on a `paths` glob that matches no source file (a file in a language proctor supports, or in JavaScript, also when `check.exclude` skips it), on an `except` glob that takes no file out of its layer, on a file in two layers (any file git would commit, checked or not), and on a Rust file `x.rs` in no layer that sits beside a folder `x/` that holds a file in a layer. The hooks accept the table and never read it.
- The `layers` pack, at edition 1, with its first rule, L1 `no-undeclared-layer-import` (recommended level `required`): an import in a file of a layer whose target is in a layer that the `may-import` list does not name, or in no layer, whatever the list says. It reads Rust (`crate::`, `super::`, `self::` and modules the file declares, in a `use` line or in the code) and TypeScript and TSX (relative imports in every form, `import type` too), and finds the target file from the paths of the files that git would commit. A file that `check.exclude` skips is never the source of a finding, and it, or a JavaScript file, can still be a target. Java and C# imports are not followed. Each finding names the layers, or the file in no layer. Switch it on with `layers = { level = "required", reviewed = 1 }` in `[packs]`, or with a `[rules]` line. `proctor explain layers` prints the pack.
- L1 stops with exit code 2, naming the file and the key, when it would see nothing: `[layers]` is missing or holds fewer than two layers; across all the layers, no import of a Rust or TypeScript file leads to a file; or a `tsconfig*.json` with a `"paths"` key sits in the folder of a TypeScript file that is in a layer, or in a folder above it (proctor looks for the text `"paths"` in the file, and `check.exclude` does not apply to it). None of these is checked when `[rules]` sets L1 to `off`. `proctor check` also prints, on stderr and not with `--format agent`, the count of the imports (`proctor: N imports: N to another layer, N inside one layer, N to no layer, N not followed`), a line when a Java or C# file is in a layer, and a line when the Rust files in layers sit under more than one `src/` folder. A script that reads stderr of `proctor check` sees these lines.
- L2 `no-layer-cycle`, the second rule of the `layers` pack, which is now at edition 2 (recommended level `required`): an arrow runs from layer A to layer B when an import in a checked file of A has its target in B, and each arrow on a cycle is flagged once, at its first import (by file path, then line), with the shortest way back. A cycle of two layers gives two findings. L2 does not read the `may-import` lists, so an import that is not on a list and closes a cycle has an L1 finding and an L2 finding, and each needs its own `allow`. In TypeScript, `import type` and `export type … from` make no arrow, and a line that mixes types and values does. The fingerprint of an L2 finding is made from the rule and the two layer names, so it does not change when the import moves. It reads Rust and TypeScript, and stops on the same rows as L1.
- **A repository that reviewed `layers` at edition 1 gets L2 on trial.** It runs `report-only`, prints no finding and cannot fail a build, and each `proctor check` there prints the note of a rule on trial, which names L2 and `--include-report-only`. A rule on trial never stops the run: where L1 is off and a row of "A rule that would see nothing" would stop L2, L2 does not run and the run goes on, and a `tsconfig` that cannot be read counts as one with `"paths"`. Set `packs.layers.reviewed = 2` to run L2 at its level, or name it in `[rules]`. `proctor packs` and `proctor explain layers` list L2.
- L3 `no-banned-package-import`, the third rule of the `layers` pack, which is now at edition 3 (recommended level `required`), and the optional `banned-packages` key of a layer: a list of package names, each written as its language writes it. An entry bans its own name and everything under it (`x.` in Java and C#, `x/` in TypeScript, `x::` in Rust), with no wildcard. L3 flags an import in a checked file of a layer whose name an entry of that layer bans, and names the longer entry when two ban one import. It reads Java (`import`, `import static`, `.*`), C# (`using`, `using static`, an alias, `global`), TypeScript and TSX (every import form that is not relative, `import type` too) and Rust (every path of a `use` line, a path of two or more parts in the code, an attribute path, a macro path, and `extern crate`). It never follows a name to a file, so it works in all four languages. It stops with exit code 2, naming the file and the key, when no layer has a `banned-packages` list, or when an entry matches no import in any checked file of the repository (in a layer or not). `[rules]` can set it to `off`. The hooks accept the new key and never read it, and an older proctor stops on it as it does on `[layers]`.
- **A repository that reviewed `layers` at edition 2 or less gets L3 on trial.** It runs `report-only` when a layer has a `banned-packages` list, and the note of a rule on trial names it (the note now says `edition 3`). With no list in any layer, L3 does not run, the run is not an error, and one more line on stderr says so: `proctor: layers: no-banned-package-import is on trial and isn't running yet; it needs banned-packages in at least one layer`. The note and this line are not printed with `--format agent`. Set `packs.layers.reviewed = 3` to run L3 at its level, or name it in `[rules]`. A script that reads stderr of `proctor check` sees the new line. `proctor packs` and `proctor explain layers` list L3.
- `proctor layers draft`, a new command that prints a first `[layers]` table from the code as it is: one layer for each folder of Rust and TypeScript source, and in each layer a `may-import` list of exactly the imports that exist today (from the imports that L1 reads). A folder is a layer inside its source root: the nearest folder named `src` above a file, or the top of the repository. The files directly in a root are one layer, `root`. In Rust, the first file of a module (`src/web.rs`) is in the `paths` of the layer of its folder, and under the `except` of `root`. A name that two layers share takes the label of its root, or a number. The first three lines of the output are fixed, and `# review:` lines follow them for the files directly in a root, for a repository with nothing to draft and for a draft with one layer. The command reads and never writes a file, works with no `.proctor/` folder, prints the same bytes for the same repository, and takes only `check.exclude` from the configuration: a wrong `[layers]` table does not stop it. It exits 2 outside a git repository and with a configuration file that `proctor check` refuses for its TOML or its `[check]` table. The marks on an entry, Java and C# files, `tsconfig` files with `"paths"` and a source root inside a layer's folder are not in the draft yet.
- `proctor layers draft` leaves out hidden folders: a file whose path holds a folder whose name starts with `.` (`.claude/`, `.github/`, `app/.cache/`) is in no layer and no root, and the `found` line of `proctor packs` does not count it. A drafted folder that holds a hidden folder with a committed file gets an `except` glob for it (`except = ["app/.cache/**"]`), so the saved map keeps the files out of the layer too. A person who wants one in the map writes it by hand.
- The error for an unknown top-level key now names four tables (`[rules]`, `[check]`, `[packs]` and `[layers]`).

## [0.3.0] - 2026-12-14

### Consumer impact

- **Install this release everywhere first** (every machine, CI, and where your harness hooks run) before a repository adds a `[packs]` table, or names one of the new rules in `[rules]` or in an `allow` comment. On a `[packs]` table, an older `proctor check` stops with exit code 2, and its hooks call the file broken and refuse agents' searches and edits in that repository. On a new rule in `[rules]`, an older `proctor check` stops with exit code 2 (the hooks are not affected). An `allow` comment that names a rule an older proctor doesn't know is a `required` finding there.
- **R1 `no-swallowed-error` is narrower in Java, TypeScript and C#.** A `catch` is a finding only when its body is empty, holds only comments, or holds only logging. A catch of every error (`Exception`, `Throwable`, or a bare `catch`) that does real work, such as setting an error state or returning a fallback, is no longer a finding. If you wrote an `allow` comment for such a handler, that comment now suppresses nothing, which is an `allow-suppresses-nothing` finding and always `required`: remove the comment when you upgrade. Rust's R1 is unchanged.
- **A glob that starts with `./` now matches as the same glob without it.** In 0.2.0 such a glob matched nothing. Check each one: a gate's `paths = ["./src/**"]` now refuses those edits until the files are read; a gate's `except = ["./gen/**"]` now lets those edits through; and `[check] exclude = ["./gen/**"]` now leaves those files out of `proctor check`.

### Notes

- Four new rules, each off until a repository names it or switches on the `core` pack: R7a `no-endless-loop`, R7b `no-call-without-timeout`, F2 `no-flag-argument` and F7 `no-sleep-to-wait`, in Rust, Java, TypeScript and C# (R7b has no C# pattern: `HttpClient` has a default timeout). `proctor explain <rule>` gives each one's recommended level.
- Packs: `[packs] core = { level = "…", reviewed = 1 }` switches on every rule of `core`; `proctor packs` shows what a repository could switch on, and `proctor explain core` explains the pack.
- R1's words changed in every format: its message is now "the error is dropped, not handled", and its fix no longer names Rust's `?`.
- `proctor explain <rule>` and the SARIF rule help now start with one line that gives the rule's pack, edition and recommended level (`always on, in no pack` for the three `allow` rules).
- A gate glob with `:` as its second character, refused as before, now says that it looks like a Windows drive prefix.
- The error for an unknown top-level key now names three tables (`[rules]`, `[check]` and `[packs]`), so the text of a hook's refusal for such a file changes.
- F7 checks large TypeScript files in linear time. On a 2,000-file Java and TypeScript repository, `proctor check` with the five rules went from 69 seconds to 9 seconds (measured for pull request #43).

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
