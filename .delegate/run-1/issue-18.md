# #18: Java joins proctor and brings R1

Issue: https://github.com/AlexanderNZ/proctor/issues/18

## What to build

Java joins proctor and brings R1 `no-swallowed-error` with it (`docs/design/pattern-rules.md`). The rule is the unit of work and a language is a translation of it, so this ticket adds the Java grammar for `.java` files and R1's Java YAML with its `bad` and `good` examples.

## Acceptance criteria

- [ ] `check` reads `.java` files as Java
- [ ] R1 in Java catches: an empty `catch`, or one that only logs; a `catch` of `Exception` or `Throwable` that doesn't rethrow; a `catch` whose only content is a TODO or FIXME comment
- [ ] R1's Java `bad` and `good` examples pass the example test, which is shown failing when a pattern line is removed
- [ ] `check` on a repository with R1 required and a copy of the Java `bad` file reports every marked case and exits 1
- [ ] A new row of measurements (release binary size, `proctor --version` time, one hook call time) is recorded in `docs/design/pattern-rules.md`; if a hook call goes over 50 ms, the report says so


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
