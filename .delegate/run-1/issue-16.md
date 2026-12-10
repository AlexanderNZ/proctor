# #16: The full format and proctor explain

Issue: https://github.com/AlexanderNZ/proctor/issues/16

## What to build

The `full` format and `proctor explain` (`docs/design/check-engine.md`). At a terminal, `check` shows each finding like a compiler error: the file and line, the code with the problem underlined, the reason, a `help:` line with the fix, and `see: proctor explain <slug>`. `proctor explain <slug>` prints the rule's long explanation.

This ticket adds `annotate-snippets` (pinned to 0.12), `anstream` and `anstyle`, accepted with the design.

## Acceptance criteria

- [ ] `full` is the default when stdout is a terminal, and `concise` the default when it's piped; `--format` overrides both
- [ ] The `full` output matches saved examples, with colour off
- [ ] Colour is off when the output isn't a terminal, when `NO_COLOR` is set, and with `--no-color`
- [ ] `proctor explain no-swallowed-error` prints R1's explanation; an unknown slug exits 2 and lists the known ones


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
