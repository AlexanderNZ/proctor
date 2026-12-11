# #24: R1's words and explanations: language-neutral fixes, one source, C# and Java gaps

Issue: https://github.com/AlexanderNZ/proctor/issues/24

Small fixes to R1's words and explanations, from the blind reviews of run 1 (#12, #17, #18, #20).

## What to build

- **Language-neutral fix words.** R1's fix says "return it with `?`", and its agent fix says "return it with `?` so the caller sees it". `?` is Rust-only, but R1 now runs on Java, TypeScript and C# too. Use words that hold in every language, such as "handle the error, pass it to the caller, or say in code why it's safe to ignore". The agent fix never mentions `allow`. Update `docs/design/pattern-rules.md`, which holds R1's words.
- **One text, one place.** `explain.md` repeats the summary and fix that `rule.rs` holds, so the two can drift. Generate those lines from `rule.rs`, or add a test that fails when they differ.
- **C# logger list.** `explain.md` names `log`, `logger`, `Log` and `Logger`, but `csharp.yml` matches any letter case and any receiver ending in `.log` (`this.logger`). Make the explanation say what the rule does.
- **C# throw expressions.** A broad `catch` that rethrows through a throw expression (`return x ?? throw new InvalidOperationException(..., e);`) is a finding, because only `throw_statement` counts as a rethrow. Count throw expressions as a rethrow, with a test.
- **Java limits on record.** R1 in Java doesn't flag a `catch` whose body is only `;`, a log call inside an `if`, or a fluent logger (`logger.atWarn().log(..)`), and a `throw` inside a lambda counts as a rethrow. Record these limits in the design.

## Acceptance criteria

- [ ] R1's message, fix and agent words hold in all four languages; the design and the saved outputs match
- [ ] A test fails when `explain.md` and `rule.rs` disagree, or the shared lines come from one source
- [ ] The C# explanation matches `csharp.yml`
- [ ] `?? throw` in a broad catch is not a finding; a test shows it failing before the fix
- [ ] `docs/design/pattern-rules.md` records the Java limits


## Coordinator rulings

- **One text, one place:** generate the shared lines of `explain.md` from `rule.rs` if the build can do so with no new dependency. If it cannot, add the test that fails when the two disagree. Do not add a dependency for this.
- The words that a person reads (message, fix, explain) are plain English. The agent words follow `docs/foundations.md` § Interaction. The agent words still never mention `allow` (D1): the issue's note that "the agent fix never mentions allow" describes the current state, and it stays so.

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
