# #30: F2 no-flag-argument: a public function that is two functions chosen by a boolean, in every language

Issue: https://github.com/AlexanderNZ/proctor/issues/30

## What to build

F2 `no-flag-argument`: flag a public function whose whole body is one `if` on one of its boolean parameters, with an `else` (`if flag { A } else { B }`, or `if !flag`). Do this in Rust, Java, TypeScript (with TSX) and C#. The spec is `docs/design/limits-flags-and-sleeps.md`, section "F2 `no-flag-argument`", with "How rules are tested" and "Turning the rules on".

- "Public" and "a boolean parameter" are defined per language in the design's tables. That includes what isn't counted: `pub(crate)`, `impl Trait for Type` methods, constructors, overrides and interface members.
- A body that only starts with a guard and goes on, or that uses the boolean later, isn't flagged.
- In Rust the finding starts at `pub fn`, after any attribute, so an `allow` goes on the line just before `pub fn`.
- Recommended level: `flagged`. The explanation names the false alarms in the design, such as a boolean that callers compute from data.

## Acceptance criteria

- [ ] The example test passes for each language. For each form the design lists for this rule, removing that form from the pattern file makes the example test fail (show one red run per form in the report)
- [ ] Each good file holds the near misses that the design's table in "How rules are tested" lists for this rule
- [ ] `proctor check`, with the rule `required` and a copy of the rule's bad file, reports every marked line and exits 1; on the good file it reports nothing
- [ ] `rule.rs` holds the message, fix and agent words that the design gives; `explain.md` gives the recommended level, the false alarms and the misses that the design names, and how to answer each
- [ ] proctor's own `.proctor/config.toml` turns the rule on at its recommended level, and proctor's own code passes it: each case is fixed, or has an `allow` with a reason ("Turning the rules on")
- [ ] The saved outputs that list the rules (for example `explain` with no rule) show the new rule
- [ ] The bad files also hold the cases that catch a wrongly ordered pattern: the flag as the second boolean parameter, `if !flag`, and a comment before the `if`
- [ ] A Rust test shows that an `allow` on the line before `pub fn`, after an attribute such as `#[must_use]`, suppresses the finding


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
