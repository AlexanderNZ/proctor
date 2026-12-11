# #31: F7 no-sleep-to-wait: a call that pauses for a fixed time, in every language

Issue: https://github.com/AlexanderNZ/proctor/issues/31

## What to build

F7 `no-sleep-to-wait`: flag a call that pauses for a fixed time, also in test code. Do this in Rust, Java, TypeScript (with TSX) and C#. The spec is `docs/design/limits-flags-and-sleeps.md`, section "F7 `no-sleep-to-wait`", with "How rules are tested" and "Turning the rules on".

- Rust: `std::thread::sleep`, `thread::sleep`, `tokio::time::sleep`, `async_std::task::sleep`, and a bare `sleep(..)` only in a file whose `use` lines import one of them.
- Java: `Thread.sleep` and `TimeUnit.<unit>.sleep`. C#: `Thread.Sleep` and `Task.Delay`.
- TypeScript: the three `new Promise` + `setTimeout(resolve)` shapes; `setTimeout(ms)` from `node:timers/promises`, also under another name; Playwright's `page.waitForTimeout`; and Cypress's `cy.wait(<number>)`.
- Not flagged: a sleep passed straight to `Promise.race` or `Task.WhenAny`, a `setTimeout` that calls `reject`, `tokio::time::timeout`, a plain `setTimeout(callback, ms)`, `cy.wait('@alias')` and `ScheduledExecutorService.schedule`.
- Recommended level: `flagged`.

## Acceptance criteria

- [ ] The example test passes for each language. For each form the design lists for this rule, removing that form from the pattern file makes the example test fail (show one red run per form in the report)
- [ ] Each good file holds the near misses that the design's table in "How rules are tested" lists for this rule
- [ ] `proctor check`, with the rule `required` and a copy of the rule's bad file, reports every marked line and exits 1; on the good file it reports nothing
- [ ] `rule.rs` holds the message, fix and agent words that the design gives; `explain.md` gives the recommended level, the false alarms and the misses that the design names, and how to answer each
- [ ] proctor's own `.proctor/config.toml` turns the rule on at its recommended level, and proctor's own code passes it: each case is fixed, or has an `allow` with a reason ("Turning the rules on")
- [ ] The saved outputs that list the rules (for example `explain` with no rule) show the new rule
- [ ] A `proctor check` test shows that `setTimeout` imported as `sleep` from `node:timers/promises` is flagged, and that a bare Rust `sleep(..)` with no matching import is not


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
