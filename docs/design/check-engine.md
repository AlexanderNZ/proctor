# Design: the check engine

Status: **proposed**, waiting for maintainer approval.

## The problem

proctor's rules (the rule set in the research behind `docs/foundations.md`) need one engine that finds violations in a repository's files and reports them to four readers: a person at a terminal, CI, a coding agent and a maintainer who reviews findings later. This design is that engine: the command, the configuration of rules, the finding model, the registry of rules, the output formats and the exit codes. The pattern rules themselves are `docs/design/pattern-rules.md`. The comparison with the merge-base (the ratchet) and the edit-time hooks are later designs.

## The command

```
proctor check [PATH ...] [--format concise|full|jsonl|agent|sarif] [--strict] [--include-report-only] [--no-color]
```

- **Files.** With no `PATH`, every file git would commit under the git top level of the current directory: tracked files and untracked files that `.gitignore` does not exclude. A `PATH` is a file or a directory under the top level. A file's language comes from its extension. A file in no supported language is skipped.
- **Opt-in.** In a repository without `.proctor/config.toml`, `check` prints one line to stderr, `proctor: this repository has not opted in (no .proctor/config.toml)`, and exits 0.
- **Exit codes.** 0: no finding of a `required` rule. 1: at least one. 2: a usage error, a configuration error or an internal error, with the message on stderr. `--strict` makes `flagged` findings count as `required` for the exit code.
- **Streams.** Findings go to stdout only, in the chosen format. Everything else goes to stderr. With stdout redirected, stdout holds only the format.
- **Read-only.** `check` never changes a tracked file.
- **Format default.** `full` when stdout is a terminal, `concise` otherwise.

## Configuration

Rules are a repository's policy, so they are configured only in the repository file, `.proctor/config.toml`, in a `[rules]` table:

```toml
[rules]
no-swallowed-error = "required"
name-promises-more = "flagged"
complexity-ratchet = "report-only"
```

- A level is `required`, `flagged`, `report-only` or `off`. A rule that the table does not name is `off`: a repository opts in rule by rule.
- An unknown rule id or an unknown level is a configuration error: exit 2, naming the file, the key and the known values. A typo must never switch a rule off silently.
- Gates (`[[gate]]`) and rules live in the same file. Neither part changes the meaning of the other.

## The finding

```rust
pub struct Finding {
    pub rule: RuleId,          // the stable slug, for example `no-swallowed-error`
    pub level: Level,          // from the configuration
    pub location: Location,    // repository-relative path, start and end line and column (1-based)
    pub message: String,       // the fact, one sentence, specific to this place
    pub fix: String,           // one concrete next step
    pub fingerprint: Fingerprint,
}
pub enum Level { Required, Flagged, ReportOnly }   // `off` rules never run
```

- **Rule ids.** The id is a slug and never changes. A short code (`R1`) is a display alias kept in the registry. Waivers, baselines and logs use the slug.
- **Fingerprint.** The SHA-256 of the rule id, the repository-relative path, the name of the enclosing function or type when the rule knows it, and the matched text with its whitespace collapsed. It stays the same when lines are inserted above the finding, and changes when the matched code changes.
- **Order.** Findings are sorted by path, line, column and rule id. Two runs on the same tree give byte-identical output, apart from the time in a summary line.

## The registry

Every rule has one entry in one table in the source, `rules::REGISTRY`. An entry holds:

```rust
pub struct RuleSpec {
    pub id: &'static str,            // slug
    pub code: &'static str,          // display alias, for example "R1"
    pub summary: &'static str,       // one line
    pub explain: &'static str,       // Markdown: why, the bad and good example, the sources
    pub kind: RuleKind,
}
pub enum RuleKind { Pattern(&'static [LanguagePattern]) /* docs/design/pattern-rules.md */ }
```

`RuleKind` grows a variant for each later kind of rule, for example metrics. Each variant is matched exhaustively, so a new kind is a compile error everywhere it must be handled. A test checks that every rule directory in the source tree has a registry entry, and every entry has its directory, so the table and the files cannot drift.

## Output formats

Each format has snapshot tests. A ticket that adds a format also adds its snapshots.

- **`concise`**: one line per finding, `path:line:column: level code[slug] message`, then one summary line on stdout: the counts by level, the files checked, and the time.
- **`full`**: a rustc-style block per finding: the header line, the source lines with markers under the matched span, the message, `help:` with the fix, and `see: proctor explain <slug>`. The same summary line at the end. Colour only when the stream is a terminal, `NO_COLOR` is unset or empty, `TERM` is not `dumb`, and `--no-color` is absent.
- **`jsonl`**: one JSON object per line. Each object has `"schema": "proctor.finding/1"` and the fields of `Finding`. A field may be added within schema version 1, never removed or changed.
- **`agent`**: written for a coding agent in a hook. A finding gives the rule id, `path:line`, the fact and the fix, and quotes the matched line inline instead of a snippet. At most 700 characters per finding and 4,000 per message. Past the cap, one line tells how many findings are left and the command that lists them. It never offers a waiver or a suppression comment.
- **`sarif`**: SARIF 2.1.0 with the properties GitHub code scanning requires. Each result has `partialFingerprints` from the fingerprint, and each rule's help text from `explain`.

## Report-only

A `report-only` finding never changes the exit code, and `check` does not print it unless given `--include-report-only`. Each one is appended to a log as one `jsonl` line: `<state>/proctor/findings/<sha256 of the top-level path, first 16 hex digits>/<UTC date>.jsonl`, with the state directory found as for the gates. A maintainer reviews the log later (the `review` command is a later design).

## `proctor explain <rule>`

This prints the rule's `explain` text, with its id, code and summary, to stdout. An unknown id exits 2 and lists the known ids. The `sarif` help text of the rule is the same text.

## Program design

```diff
 src
 ├── cli.rs           # ~ `check` and `explain`
+├── check.rs         # run(paths, configuration) -> Report: file discovery, language, rules, sort
+├── finding.rs       # Finding, Location, Level, Fingerprint, RuleId
+├── rules/mod.rs     # REGISTRY, RuleSpec, RuleKind
+├── output/          # one module per format: concise, full, jsonl, agent, sarif
 └── config.rs        # ~ the [rules] table
```

Call tree of one `check`:

```
cli::run → check::run(paths, &Configuration)
  check::files(top_level, paths)          -> Vec<SourceFile>     // git ls-files, then the PATH filter
  for each enabled rule, for each file in one of its languages:
      rules::find(&spec, &file)           -> Vec<Finding>
  report.sort(); report.log_report_only(); output::<format>::write(&report, stdout)
  exit code from the levels of the findings
```

- `check::files` is the only function that runs a process (`git ls-files`) or walks the file system. Every function below it takes values.
- No trait for output formats: `Format` is a closed enum, and `output::write` matches it exhaustively.

## Dogfooding

proctor's own repository opts in with `.proctor/config.toml`, enabling each rule that supports Rust as soon as the rule exists. CI runs the freshly built binary as `proctor check --format concise` on the repository, so every change to proctor passes proctor's own rules.

## Acceptance (for the first slice; each later format and rule brings its own)

1. `proctor check` with no `.proctor/` prints the opt-in line and exits 0.
2. An unknown rule id or level exits 2 with a message that names the file and the key.
3. A `required` finding exits 1; a `flagged` one exits 0, or 1 with `--strict`; a `report-only` one exits 0, is not printed, and is appended to the log.
4. Output order is stable, and the fingerprint survives a line inserted above the finding.
5. `concise` output and the summary line match their snapshots.
6. `check` changes no tracked file (a test compares the tree before and after).

## Dependencies

- **`annotate-snippets`** (pinned to its minor version, 0.12), for the rustc-style blocks of the `full` format. rustc and cargo use it; ruff vendors a fork because an upstream release changed its output, so the pin and the snapshot tests guard against that.
- **`anstream` and `anstyle`**, for colour that honours `NO_COLOR`, `CLICOLOR` and non-terminal streams on every platform. clap already depends on `anstyle`.

Both arrive with the ticket that adds the `full` format. The other formats need nothing new. Snapshot tests use plain expected-output files compared by the tests, not a new crate. Each dependency is a maintainer decision.
