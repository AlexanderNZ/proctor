# #35: R1 in Java, TypeScript and C#: a catch is a finding only when it drops the error

Issue: https://github.com/AlexanderNZ/proctor/issues/35

## What to build

Narrow R1 `no-swallowed-error` in Java, TypeScript and C# to what its words say: the handler drops the error. Today each of those languages also flags a catch of every error (`Exception` or `Throwable` in Java, `Exception` or a bare `catch` in C#, a bare `catch` in TypeScript) that has no `throw`, "whatever else the body does". On a 2,000-file Java and TypeScript monorepo, about 43 of 78 R1 findings were handlers that do handle the error: they set an error state shown to the user, return a fallback value or a failure result, or record the failure in a job report. Each got the message that the error "is caught and then dropped", which is false. That is far above the maintainer's bar of fewer than one false alarm in ten findings.

After this change, a `catch` (of any type) is an R1 finding when its body is empty, holds only comments, or holds only logging, as it is today; a catch of every error that does something else is not an R1 finding. Rust's R1 is unchanged. The maintainer ruled this change on 2026-12-12.

## Acceptance criteria

- [ ] `docs/design/pattern-rules.md` records the change and the reason (the false-alarm rate above), in R1's sections for Java, TypeScript and C#, and in the C# `when`-filter note.
- [ ] In each of the three languages, a catch of every error whose body does real work (for example sets a value, returns a fallback, or records the failure) is a near miss in the good examples; an empty one, a comments-only one and a logging-only one stay marked in the bad examples.
- [ ] The example test fails when the empty-body form or the logging-only form is removed from a language's pattern (show one red run per form and language).
- [ ] R1's explanation (`proctor explain no-swallowed-error`) no longer describes the catch-all case.
- [ ] proctor's own code still passes R1.

## Blocked by

None (can start immediately).


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
