# #28: R7a no-endless-loop: a loop written to run forever, in every language

Issue: https://github.com/AlexanderNZ/proctor/issues/28

## What to build

R7a `no-endless-loop`: flag every loop written to run forever, in Rust, Java, TypeScript (with TSX) and C#. The spec is `docs/design/limits-flags-and-sleeps.md`, section "R7a `no-endless-loop`", with "How rules are tested" and "Turning the rules on".

- Rust: `loop { }` and `while true { }`. Java, TypeScript and C#: `while (true)`, `for (;;)` and `do { } while (true)`.
- A `break` inside an endless form doesn't count as a limit.
- `while !done`, `while let`, `while (it.hasNext())` and recursion are missed by design. The good files hold `while !done`, so a change that starts flagging it is noticed.
- Recommended level: `flagged`. The explanation says why: rewriting `loop { … break }` as `while !done` removes the finding without adding a limit.

## Acceptance criteria

- [ ] The example test passes for each language. For each form the design lists for this rule, removing that form from the pattern file makes the example test fail (show one red run per form in the report)
- [ ] Each good file holds the near misses that the design's table in "How rules are tested" lists for this rule
- [ ] `proctor check`, with the rule `required` and a copy of the rule's bad file, reports every marked line and exits 1; on the good file it reports nothing
- [ ] `rule.rs` holds the message, fix and agent words that the design gives; `explain.md` gives the recommended level, the false alarms and the misses that the design names, and how to answer each
- [ ] proctor's own `.proctor/config.toml` turns the rule on at its recommended level, and proctor's own code passes it: each case is fixed, or has an `allow` with a reason ("Turning the rules on")
- [ ] The saved outputs that list the rules (for example `explain` with no rule) show the new rule


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
