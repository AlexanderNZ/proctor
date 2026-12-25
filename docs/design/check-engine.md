# Design: the check engine

Status: **accepted** 2026-12-10, with the `annotate-snippets` (pinned to 0.12), `anstream` and `anstyle` dependencies, which arrive with the `full` format. A change to the design is a change to this document first.

proctor needs a command that reads a repository's code and says, plainly and repeatably, where it breaks the rules. This design is that command.

## The problem

We have a rule set: ten rules a tool can check, drawn from people whose code still runs decades later. Things like "never swallow an error" and "a function's name must not promise more than its signature delivers". Today nothing checks them. An agent writes code that passes its tests, a reviewer agent checks it against the ticket, and the slop goes in. The only defence is a person spotting it by eye. That's how a method called `getCurrentProfile`, which hands back anybody's profile for any id, got merged in one of my projects. Every gate passed it.

A rule nobody checks is a wish.

## Before and after

**Before.** You read the diff and hope you notice the swallowed error on line 212.

**After.** You run one command, or CI runs it for you:

```
$ proctor check --format concise
src/billing/refund.rs:212:9: required R1[no-swallowed-error] the error is dropped, not handled; fix: handle the error, pass it to the caller, or say in code why it's safe to ignore
src/people/service.rs:88:5: flagged R4[name-promises-more] the name says "current" but the function takes any `person_id`; fix: rename it, or take no id
2 findings (1 required, 1 flagged, 0 report-only) in 143 files, 0 allowed, 0.21s
```

This is the `concise` format, which CI logs show. A terminal shows `full` by default. Each finding is one line on stdout, with its message and its fix. The last line is the summary, and `check` writes it on stderr.

A required rule broken means the command fails (exit code 1), so CI goes red and the change doesn't merge. A flagged rule is printed for a person to judge, and doesn't fail the build.

## The words this design uses

- **Rule.** One check, with a permanent name (a *slug*, like `no-swallowed-error`) and a short display code (`R1`). The slug is what never changes. The code is just a nickname.
- **Finding.** One place where one rule is broken. It always says *what* is wrong at that place, in one sentence, and *what to do* about it, in one more.
- **Level.** How much a repository cares about a rule. There are four:

  | Level | Printed? | Fails the build? |
  |---|---|---|
  | `required` | yes | yes |
  | `flagged` | yes | only with `--strict` |
  | `report-only` | no, it's written to a log for a person to review later | no |
  | `off` | the rule doesn't run | no |

- **Format.** How the findings are written out. The same finding gets read by very different readers, so there's one format each (below).

## Turning rules on

A repository chooses its rules in `.proctor/config.toml`, the same file as its gates:

```toml
[rules]
no-swallowed-error = "required"
name-promises-more = "flagged"
complexity-ratchet = "report-only"
```

Every rule is `off` until a repository names it or switches on its pack; a rule that joins a pack later runs `report-only` until the repository has reviewed it ([packs](packs.md)). Adopting proctor should never turn your build red on day one with rules you didn't choose.

A rule name or level that proctor doesn't recognise is an error, and the command stops and says which file and key are wrong. A typo must never quietly switch a rule off. For the same reason, any other top-level key in the file, besides `[[gate]]`, `[rules]`, `[check]`, `[packs]`, `[layers]` and `[thresholds]` ([size limits](size-limits.md)), is an error. A repository with no `.proctor/` folder at all gets one line saying it hasn't opted in, and a pass.

The levels are `required`, `flagged`, `report-only` and `off`.

### Files that break a rule on purpose

Some files break a rule on purpose: the `bad` example of each rule is the rule's own test. A repository lists such files in the `[check]` table:

```toml
[check]
exclude = ["src/rules/*/examples/**"]
```

Each entry is a glob, relative to the top of the repository, with `/` between folder names. A `*` matches within one folder name and `**` across folders. `check` skips a file that matches, and doesn't count it. A leading `./` is ignored, as in the read-first gate. An entry that isn't a valid glob is an error. proctor's own repository uses this for its rule examples, so it can pass its own rules.

Two more keys of `[check]` say where a repository's test code is: `test-paths` adds globs to proctor's default list, and `drop-test-paths` takes globs of that list away ([values and secrets](values-and-secrets.md)). Their globs mean what `exclude`'s mean. `exclude` skips a file for every rule. The test paths skip a file only for the rules that skip test code.

## The command

```
proctor check [PATH ...] [--format concise|full|jsonl|agent|sarif] [--strict] [--include-report-only] [--no-color]
```

- **Which files.** With no paths, every file git would commit: tracked files, plus new files that `.gitignore` doesn't exclude. A file in a language proctor doesn't support is skipped.
- **Exit codes.** 0 means no required finding. 1 means at least one. 2 means proctor itself couldn't do its job: a bad argument, a bad configuration, or a bug.
- **Where output goes.** Findings go to stdout and nothing else does, so a tool can pipe them. Everything else (the summary line, the opt-in notice, errors) goes to stderr, so stdout is the same, byte for byte, on every run, and only the timing in the summary changes.
- **Seeing report-only findings.** `--include-report-only` prints the report-only findings as well, each marked `report-only`, and still writes them to the log. It never changes the exit code: a report-only finding can't fail a build, whatever the flags, and `--strict` doesn't change that.
- **When the log can't be written.** If a report-only finding exists and proctor can't write the log (no state folder can be named, or the folder or file can't be written), the command prints a warning on stderr that names the folder or file, and the exit code stays what the findings say. A report-only finding can't fail a build, and a build sandbox or a read-only container often has no state folder. The loss is still said, never hidden.
- **It never changes your files.** `proctor check` reads. That's all it does.
- **The same answer every time.** Findings are sorted by file, line and rule, so two runs on the same code give the same output, byte for byte, apart from the timing.

## One finding, four readers

| Reader | Format | What it looks like |
|---|---|---|
| A person at a terminal | `full` (the default at a terminal) | Like a Rust compiler error: the file and line, the code with the problem underlined, the reason, a `help:` line with the fix, and `see: proctor explain no-swallowed-error` |
| CI logs, scripts | `concise` (the default when piped) | One line per finding: `path:line:column: level code[rule] message; fix: fix`. The one-line summary goes to stderr. |
| A coding agent, inside a hook | `agent` | Short and direct: rule, place, fact, fix, with the offending line quoted. At most 700 characters per finding and 4,000 per message, because every word lands in the agent's limited context. It never tells the agent how to switch a rule off. |
| Other tools, and the review log | `jsonl` and `sarif` | `jsonl` is one JSON object per finding, with a versioned schema that only ever grows. `sarif` is the standard that GitHub code scanning reads. |

## Report-only, and why it exists

We agreed that no rule goes straight to failing builds. A new rule first runs in report-only mode: its findings go quietly into a log in proctor's state folder, one line each. After a week or so, a person looks at them grouped by pattern and decides whether the rule is catching real problems or crying wolf. Only then does it move to flagged or required. (The command for that review is a later design.)

The log lives on the machine that ran the check, and in CI that machine is thrown away after the run. So CI keeps its findings another way. It runs `proctor check --format jsonl --include-report-only > findings.jsonl` and uploads the file as a build artifact. Every line carries its level, so the review can pick out the report-only ones. No new flag is needed, and the log and the artifact hold the same JSON lines.

## Explaining a rule

`proctor explain no-swallowed-error` prints the rule's full story: what it catches, why it matters, a bad and a good example, and where the idea comes from. The help text inside the SARIF output is the same text, so there's one explanation per rule, not two that drift.

It knows every rule that a finding can name: the rules a repository can turn on, and the three rules about `allow` comments, so that each `see:` line leads to a page. It also knows every pack: `proctor explain <pack>` prints what the pack is for, what it needs, its edition, and each rule with its code, slug, recommended level and edition. Above a rule's explanation, `explain` prints one line from the registry: the rule's pack, edition and recommended level, or `always on, in no pack` for the three `allow` rules ([packs](packs.md) § What a pack is). For a pattern rule, that line ends with its languages, as in `; languages: C#`, and so does the rule's line in `proctor explain <pack>` ([rules for one language](language-rules.md)). For `layers`, the pack form also prints the list of folder names behind the naming mark of `proctor layers draft` ([layers](layers.md) § Bootstrapping a repository). A name that is neither a rule's slug nor a pack's name is an error: the command exits 2 and lists the known rules and packs on stderr.

## Proctor checks proctor

proctor's own repository turns each rule on the moment that rule supports Rust, and CI runs the freshly built `proctor check` on proctor itself. If proctor can't pass its own rules, it shouldn't ask anyone else to. One exception: proctor's own configuration uses a new configuration table, such as `[packs]`, only after a release that knows the table is installed, because the hooks that gate agents working on proctor are the released proctor ([packs](packs.md) § Turning it on).

## For the implementer

The shape of the code. You can skip this section if you're not building it.

```diff
 src
 ├── cli.rs           # ~ the `check` command
+├── check.rs         # `run`; `sources` finds the files; `find` runs the enabled rules and sorts
+├── allow.rs         # the `allow` comments: mark the findings they cover, add the findings about the comments
+├── explain.rs       # `proctor explain`: the explanation of one rule, by slug
+├── finding.rs       # Finding, Fingerprint, Level
+├── hash.rs          # the SHA-256 hex digest that markers, the log folder and fingerprints share
+├── log.rs           # the findings log: where it is, its date, and the append
+├── output/          # `Format`; `mod.rs` holds `full`, `concise`, `jsonl` and the summary line
+│   ├── agent.rs     # the `agent` format
+│   └── sarif.rs     # the `sarif` format
+├── rules/mod.rs     # REGISTRY: the one table of every rule
 └── config.rs        # ~ the [rules] and [check] tables
```

```rust
pub struct Finding<'a> { pub rule: &'a RuleSpec, pub level: Level, pub path: &'a str, pub line: usize, pub column: usize, pub width: usize, pub line_text: &'a str, pub fingerprint: Fingerprint, pub allow_reason: Option<String> }
pub enum Level { Required, Flagged, ReportOnly }   // `off` rules never run
pub enum Format { Full, Concise, Jsonl, Agent, Sarif }
pub struct RuleSpec { pub id: &'static str, pub code: &'static str, pub summary: &'static str, pub message: &'static str, pub fix: &'static str, pub explain: &'static str, pub agent: AgentWords, pub kind: RuleKind }
pub struct AgentWords { pub message: &'static str, pub fix: &'static str }
pub enum RuleKind { Pattern(&'static [LanguagePattern]), Allow }   // docs/design/pattern-rules.md; more kinds later; `Allow` marks the three rules about `allow` comments, which are not in the registry
```

The first ticket of [packs](packs.md) adds three facts to each rule in `REGISTRY`: its pack, its recommended level and its edition. The three `allow` rules are in no pack.

[Layers](layers.md) adds a third kind, the boundary rule: its code reads the imports of every checked file and judges them against the layer map, so it has no YAML. Its words have named gaps, and each finding fills them with its layers, file or package.

[Size limits](size-limits.md) adds a fourth kind, the measure rule (`RuleKind::Measure`): its code counts on the syntax tree, such as the depth of a block or the length of a parameter list, and flags a count past a threshold that a repository can set in `[thresholds]`. It has no YAML. Its `rule.rs` holds its words, its default threshold and, for each language, the node kinds it counts.

[Values and secrets](values-and-secrets.md) adds `skips_test_code` to `RuleSpec`: a rule that sets it doesn't run on a file under the test paths. It's false for every rule before S1.

[A layer's role](layer-keyed-rules.md) adds the role of a rule: a rule whose registry entry names a role runs only on the files of the layers that have it. `check::find` applies the filter.

The first slice differs from the first sketch of this design in these places:

- **A `Finding` borrows its `RuleSpec`.** The rule's message and fix are in one place, and a finding holds only where it is. There is no `Location` type: the path, line and column are fields of the finding.
- **No `RuleId`.** The rule's slug is its `RuleSpec::id`.
- **Only `--strict`, `--format`, `--include-report-only` and `--no-color` exist.** `PATH` comes with the slice that needs it. `--format` knows `full`, `concise`, `jsonl`, `agent` and `sarif`. With no `--format`, `check` uses `full` when stdout is a terminal and `concise` when it is not (`Format::default_for`).
- **A `Finding` holds what `full` shows.** `width` is how many characters of its first line the finding covers, so the format knows how much to underline. `line_text` is that line, borrowed from the source, so the format needs no lookup of the file. A finding that spans lines is underlined on its first line only.
- **One output folder, `output/`.** `mod.rs` holds `Format`, `full`, `concise`, `jsonl` and the summary line. `agent` and `sarif` each have a file, because each is long enough to read apart. The split changes no behaviour. The summary counts every level, and counts report-only findings that were not printed. It counts the findings that an `allow` comment covers apart from the others, as `allowed`: `1 finding (1 required, 0 flagged, 0 report-only) in 2 files, 1 allowed, 0.21s`. `concise` and `full` print nothing for an allowed finding.
- **`check::run` takes the environment** (`config::Environment`), so the log goes to the state folder of the caller and a test can choose it.
- **The level words are spelled once,** in `Level::word`. The configuration, the error text and the summary line use it.
- **The permitted top-level keys are one list** in `config.rs`, and the error for an unknown key is made from it.

- **The `agent` format.** One block per finding, and a blank line between blocks:

  ```
  R1 no-swallowed-error (required) at src/lib.rs:2:5
  fact: the error is dropped, not handled
  code: if let Err(_) = r {}
  fix: handle the error, or pass it to the caller so the caller sees it
  ```

  The `fact` and the `fix` are the rule's `agent` words (`RuleSpec::agent`), not its `message` and `fix`: R1's own fix for a person says "or say in code why it's safe to ignore", and the agent must not read a way out. The `code` line is the offending line, trimmed. A block has at most 700 characters, and the offending line is cut first (with `…`) to make it fit. A run has at most 4,000 characters. When not every finding fits, the text ends with `N more findings not shown: fix the ones above, then run `proctor check` again`, and the findings shown are the first ones in the order of the output. A report-only finding has no block, even with `--include-report-only`, because report-only mode is silent to the agent. An allowed finding has no block either. The three rules about `allow` comments have agent words that say to delete the comment: the agent text never names `allow` as a way to switch a finding off. The slug of a rule is its name, so `allow-needs-reason` still shows in the first line of such a finding. A test runs every rule's `bad` example and every `allow` rule through the format and checks that the words of the rules hold nothing about switching off, allowing or ignoring. The "stop and report after the third return of the same finding" rule needs state across runs, so it belongs to the hook design, not to this format.
- **The `sarif` format.** One run of SARIF 2.1.0, written with indentation and a final line break. `tool.driver.rules` lists every rule that a finding can name (`rules::known`: the registry and the three `allow` rules), each with its slug as `id`, its `summary` as `shortDescription`, and its explanation as `help`, in both `text` and `markdown`. That is the text that `proctor explain` prints, so each rule has one explanation. Each result has the `ruleId`, a `level` (`required` is `error`, `flagged` is `warning`, `report-only` is `note`), a message of the form `message; fix: fix`, the place (the path as a relative URI under `%SRCROOT%`, the line, and the columns in characters, with the end column one past the last character), and the fingerprint as `partialFingerprints["proctorFingerprint/v1"]`. An allowed finding is a result with `suppressions: [{ "kind": "inSource", "justification": reason }]`. `columnKind` is `unicodeCodePoints`. A result has no `ruleIndex`: the `ruleId` is enough, and an index would be a second record of the same link. The log was checked against the published 2.1.0 schema (`sarif-schema-2.1.0.json` of the OASIS repository) with a JSON Schema validator, and the tests check the properties that the standard requires. The flake check `sarif-schema` validates the output of the built binary against that schema, including a result that a reasoned `allow` suppresses. The tests of `cargo nextest` don't run a validator, because that needs a dependency that no design names.
- **One table of rules.** Every rule has exactly one entry in `rules::REGISTRY`. A test checks that every rule folder has an entry and every entry has a folder, so the list and the files can't drift apart.
- **The fingerprint.** Each finding gets an id that survives the code moving around: the SHA-256 (64 hex digits) of the rule slug, the file, the name of the innermost enclosing function, and the offending code with its whitespace squashed, with a zero byte between the parts. A finding outside any function has an empty function name. Insert ten lines above it and the fingerprint stays the same. Change the offending code and it changes. Two findings of one rule with the same code in the same function of the same file share a fingerprint. One rule is made differently: L2 `no-layer-cycle` flags the first import of an arrow, which moves when someone adds an earlier one, so its fingerprint is the SHA-256 of the rule slug and the two layer names of the arrow, and nothing else ([layers](layers.md) § How a boundary finding reads). X2 `no-deep-nesting` takes the head of the flagged block as its code, from the keyword to the start of the body, and not the body. So a change inside the body keeps the fingerprint, but a new threshold moves the finding to another block, with another fingerprint ([size limits](size-limits.md) § X2). Later designs use this to remember findings across commits.
- **The `jsonl` line.** One JSON object per finding, with the fields `schema` (`proctor.finding/1`), `rule`, `code`, `level`, `path`, `line`, `column`, `message`, `fix` and `fingerprint`. A finding that an `allow` comment covers (docs/design/pattern-rules.md) also has `"allowed": true` and `"reason"`, after `fingerprint`. The schema only grows: a new field keeps the version.
- **The log.** Report-only findings are appended as `jsonl` to `<state>/proctor/findings/<repository hash>/<date>.jsonl`, using the same state folder as the gates. The repository hash is the SHA-256 of the resolved path of the git top level (`fs::canonicalize`, so symbolic links are followed), and the date is the UTC day. Two spellings of one repository, such as a symbolic link to it, write to one folder. A top level that cannot be resolved is a failure to write the log: `log::append` returns the error, and the command warns on stderr and keeps its exit code, as for an unwritable log. It never falls back to the path as found. The built binary always gets the resolved current folder from the operating system, so a unit test of `log::append` covers the two spellings. A line of the log is the `jsonl` line of the finding, so the log and `--format jsonl --include-report-only` write the same lines.
- **Two places touch the outside world.** `check::sources` runs a process (`git ls-files`) and walks the disk. `check::write_log` reads the clock and, through `log::append`, makes folders and appends to the log. Everything else takes plain values, so it's easy to test.
- **Formats are a closed list.** `Format` is an enum matched in full, so adding a format is a compile error everywhere it needs handling.

## How we'll know it works

1. With no `.proctor/`, `proctor check` prints the opt-in line and exits 0.
2. An unknown rule name or level exits 2, naming the file and the key.
3. A required finding exits 1. A flagged one exits 0, or 1 with `--strict`. A report-only one exits 0, isn't printed, and lands in the log.
4. The output order is stable, and a finding keeps its fingerprint when lines are added above it.
5. The `concise` output matches its saved example output, and so do `full` and `sarif`.
6. `check` leaves every tracked file untouched.
7. `--include-report-only` prints the report-only findings, marked as such, and the exit code is the same as without it.
8. The `agent` output holds at most 700 characters per finding and 4,000 per run, says how many findings it left out, and never says how to switch a rule off or allow a finding.
9. The `sarif` output is a SARIF 2.1.0 log whose rule help is the rule's explanation.

Each later format and rule brings its own tests.

## Dependencies

- **`annotate-snippets`**, pinned to 0.12, draws the compiler-style underlined code for the `full` format. rustc and cargo use it. ruff keeps its own copy because a new release changed its look once, so we pin it and test its output.
- **`anstream` and `anstyle`** handle colour properly: off when the output isn't a terminal, off when `NO_COLOR` is set, right on Windows. clap already uses `anstyle`.

`annotate-snippets` and `anstream` arrived with the ticket that added the `full` format. `anstyle` did not become a direct dependency: `annotate-snippets` and `anstream` already bring it, and proctor names none of its types.

**How colour works.** `full` always renders with colour codes. `cli` writes stdout through `anstream::AutoStream`, which strips the codes unless stdout is a terminal that can show them. `NO_COLOR` and `CLICOLOR` are read by `anstream`; `--no-color` forces the strip. The `Report` of `check::run` holds the text with its codes, so the output is chosen in one place.

## Not in this design

- **Checking as the agent works.** The after-hook from the read-first gate (`proctor hook post-tool`) is the natural place: after an edit, run the enabled rules on the file just edited and hand the agent its findings in the `agent` format. The tool has already run, so the hook can't refuse the edit, only tell the agent what it broke. On Codex it must pass the findings as added context, never as "block", because a block there replaces the tool's output. Pre-commit and CI remain where a required finding actually fails. That needs its own design, because it adds a time budget per edit.
- **Running at commit time.** Wiring `proctor check` into a git pre-commit hook.
- **Reviewing report-only findings.** The command that groups the log by pattern for a person to judge.
- **Remembering findings across commits.** Baselines and ratchets, built on the fingerprint.
