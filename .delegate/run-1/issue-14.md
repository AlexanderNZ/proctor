# #14: Report-only: the findings log, the jsonl format and fingerprints

Issue: https://github.com/AlexanderNZ/proctor/issues/14

## What to build

The report-only level, so a new rule can run quietly before anyone trusts it (`docs/design/check-engine.md`). Report-only findings aren't printed and never fail a build; they're appended as JSON lines to a log in proctor's state folder. This ticket also brings the `jsonl` format, with its versioned schema, and the fingerprint that identifies a finding across edits.

## Acceptance criteria

- [ ] A report-only finding exits 0, isn't printed, and lands in the log under the state folder, one JSON line per finding
- [ ] `--include-report-only` prints report-only findings, each marked `report-only`, still writes them to the log, and never changes the exit code
- [ ] `--format jsonl` prints one JSON object per finding with a `schema` field (`proctor.finding/1`) and the finding's level and fingerprint
- [ ] A finding keeps its fingerprint when lines are added above it, and gets a new one when the offending code changes
- [ ] The log and `--format jsonl --include-report-only` write the same JSON lines for the same findings


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
