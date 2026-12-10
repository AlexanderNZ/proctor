# #15: Deliberate exceptions: the reasoned allow comment

Issue: https://github.com/AlexanderNZ/proctor/issues/15

## What to build

A deliberate exception, said in code (`docs/design/pattern-rules.md`, "A deliberate exception, said in code"). The comment `// proctor: allow <rule slug>: <reason>`, on the line before a finding or at the end of its line, suppresses that one finding. Exceptions stay visible and argued, never silent.

## Acceptance criteria

- [ ] An `allow` with a rule slug and a reason suppresses the finding it covers
- [ ] An `allow` with no reason suppresses nothing and is a finding of its own
- [ ] An `allow` naming an unknown rule is a finding of its own
- [ ] An `allow` that suppresses nothing is a finding of its own
- [ ] There's no way to allow every rule at once
- [ ] The summary counts allowed findings (for example "2 findings, 3 allowed"), and `jsonl` writes each with `"allowed": true` and its reason


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
