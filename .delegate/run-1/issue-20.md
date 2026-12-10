# #20: C# joins proctor and brings R1

Issue: https://github.com/AlexanderNZ/proctor/issues/20

## What to build

C# joins proctor and brings R1 `no-swallowed-error` with it (`docs/design/pattern-rules.md`). The rule is the unit of work and a language is a translation of it, so this ticket adds the C# grammar for `.cs` files and R1's C# YAML with its `bad` and `good` examples.

## Acceptance criteria

- [ ] `check` reads `.cs` files as C#
- [ ] R1 in C# catches: an empty `catch`, or one that only logs; a `catch` of `Exception`, or a bare `catch`, that doesn't rethrow; a `catch` whose only content is a TODO or FIXME comment
- [ ] R1's C# `bad` and `good` examples pass the example test, which is shown failing when a pattern line is removed
- [ ] `check` on a repository with R1 required and a copy of the C# `bad` file reports every marked case and exits 1
- [ ] A new row of measurements (release binary size, `proctor --version` time, one hook call time) is recorded in `docs/design/pattern-rules.md`; if a hook call goes over 50 ms, the report says so


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
