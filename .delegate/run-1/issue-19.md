# #19: TypeScript joins proctor and brings R1

Issue: https://github.com/AlexanderNZ/proctor/issues/19

## What to build

TypeScript joins proctor and brings R1 `no-swallowed-error` with it (`docs/design/pattern-rules.md`). The rule is the unit of work and a language is a translation of it, so this ticket adds the TypeScript grammar for `.ts`, `.mts`, `.cts` and `.tsx` (TSX with its own grammar) files and R1's TypeScript YAML with its `bad` and `good` examples.

## Acceptance criteria

- [ ] `check` reads `.ts`, `.mts`, `.cts` and `.tsx` (TSX with its own grammar) files as TypeScript
- [ ] R1 in TypeScript catches: an empty `catch`, or one that only logs; a bare `catch` that doesn't rethrow; a `catch` whose only content is a TODO or FIXME comment; `.catch(() => {})`
- [ ] R1's TypeScript `bad` and `good` examples pass the example test, which is shown failing when a pattern line is removed
- [ ] `check` on a repository with R1 required and a copy of the TypeScript `bad` file reports every marked case and exits 1
- [ ] A new row of measurements (release binary size, `proctor --version` time, one hook call time) is recorded in `docs/design/pattern-rules.md`; if a hook call goes over 50 ms, the report says so


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
