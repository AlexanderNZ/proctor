# #47: Layers 4: a finding's words can hold gaps that each finding fills

Issue: https://github.com/AlexanderNZ/proctor/issues/47

## What to build

A prefactor for the boundary rules (`docs/design/layers.md` § How a boundary finding reads): "a rule's words keep their one home in its `rule.rs`, with named gaps that each finding fills". Today each finding of a rule carries the rule's fixed message, fix and agent words. After this change a rule's words may name gaps, a finding carries the values that fill them, and every output format prints the filled words. No rule in the registry uses a gap yet, so no output changes.

## Acceptance criteria

- [ ] Every existing snapshot test passes unchanged: the output of the five rules and the three `allow` rules is the same, byte for byte, in every format.
- [ ] A unit test of the pure formatting function gives a rule with gaps and a finding with values, and shows the filled message and fix in `concise`, `full`, `agent`, `jsonl` and `sarif`. The SARIF rule help stays the rule's explanation.
- [ ] A gap that a finding doesn't fill can't print as an empty or a raw gap: the type or a test that fails shows it. The report names which.
- [ ] The fingerprint doesn't change: it's made from the code, not the words.

## Blocked by

None (can start immediately).

