# #25: Check engine: design text, one-place rules, and test gaps from run 1's reviews

Issue: https://github.com/AlexanderNZ/proctor/issues/25

Small accuracy gaps in the check engine, from the blind reviews of run 1 (#12, #13, #14, #16, #17). None changes behaviour a user relies on.

## What to build

- **Design text that no longer matches the code:**
  - `docs/design/check-engine.md`, "Before and after": the example shows the richer future format (a message per place, the summary in the same block), not what `concise` prints today.
  - "For the implementer": the `output.rs` line still says `concise` and `jsonl` only.
  - The SARIF paragraph says the tests don't run a schema validator. The flake check `sarif-schema` now validates the built binary's output.
- **One rule, one place:** the key word `exclude` is spelled out three times in `src/config.rs`. The read-marker file name is built twice in `src/marker.rs`.
- **Comments that promise too much:** `src/log.rs` says "one write call", but `write_all` can make more than one.
- **A test gap:** no test has a non-ASCII character in matched code, so `first_line_width` counting bytes instead of characters isn't caught.
- **Error messages that hide the cause:** `tests/rule_examples.rs` reports every read error as "the rule claims <language> but has no <file>".
- **A fragile test:** the boundary tests in `tests/agent_and_sarif.rs` subtract with `usize`, so longer agent words panic with an unclear message.
- **The log folder key:** the report-only log folder is the hash of the top-level path as found, with no canonicalisation, so a symlinked path writes to a second folder. Decide, record it in the design, and test it.

## Acceptance criteria

- [ ] `check-engine.md` matches the code in the three places named
- [ ] `exclude` and the read-marker name each come from one place
- [ ] A test with a non-ASCII character in matched code fails when width counts bytes
- [ ] `rule_examples` reports the real read error
- [ ] The boundary tests fail with a clear message, not an underflow panic
- [ ] The log folder rule for symlinked paths is decided, recorded and tested


## Coordinator rulings

- **The log folder key:** canonicalise the git top-level path before it is hashed, so a symlinked spelling of the same repository writes to the same folder. A failure to canonicalise is an error that the report-only log handles as it handles an unwritable log today (a warning, and the exit code does not change). It is never a silent fallback to the path as found. Record the rule in `docs/design/check-engine.md` and test it with a symlink to a test repository.
- **The SARIF paragraph** of `docs/design/check-engine.md`: the flake check `sarif-schema` validates the built binary's output against the SARIF 2.1.0 schema, including a result suppressed by a reasoned `allow` (added on main for #27).

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
