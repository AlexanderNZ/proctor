# #26: TypeScript: the whole-call fingerprint and the empty-catch markers

Issue: https://github.com/AlexanderNZ/proctor/issues/26

Two TypeScript points from the blind review of #19.

## What to build

- **The whole-call fingerprint applies more widely than it says.** `Language::offending_code` gives the fingerprint the whole call for *any* TypeScript method-call property, not only `.catch`. With one rule that's right, but a later TypeScript rule matching another method call would get the whole call without anyone deciding it. R1-specific knowledge also lives in `Language`. Move the decision to the rule, or check the word `catch` explicitly, with a test.
- **The markers sit inside empty blocks.** In `examples/typescript/bad.ts` (and `tsx`), the `// proctor: expect` marker on an empty `catch` lands inside the block, by the grammar. So those "empty catch" cases go through the "only comments" branch. Place the markers so a truly empty catch is tested by the example test, as `docs/design/pattern-rules.md` requires.

## Acceptance criteria

- [ ] A second TypeScript method-call shape doesn't get the whole-call fingerprint unless its rule says so; a test pins it
- [ ] The example test covers a truly empty TypeScript `catch`, and fails when the empty-body branch is removed from the YAML


## Coordinator rulings

- Prefer to move the whole-call decision to the rule (for example a field of the rule's TypeScript pattern), so `Language` holds no R1 knowledge. If that needs a change to a hotspot, check the word `catch` explicitly in `Language::offending_code` instead, and say why in the report.
- Update `docs/design/pattern-rules.md` where it names `Language::offending_code` as the place of the decision.

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
