# #17: The agent and sarif formats

Issue: https://github.com/AlexanderNZ/proctor/issues/17

## What to build

The `agent` and `sarif` formats (`docs/design/check-engine.md`, "One finding, four readers"). `agent` is for a coding agent inside a hook: rule, place, fact and fix, with the offending line quoted, and never a word on how to switch a rule off or allow it. `sarif` is the format GitHub code scanning reads; its help text is the rule's explanation, so there is one explanation per rule.

## Acceptance criteria

- [ ] `--format agent` writes at most 700 characters per finding and 4,000 per run, and says how many findings it left out when it hits the cap
- [ ] The `agent` output never mentions how to switch off or `allow` a rule (a test checks every rule's text)
- [ ] `--format sarif` produces SARIF 2.1.0 that validates against the schema, with each rule's help taken from its explanation
- [ ] Both formats match saved examples


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
