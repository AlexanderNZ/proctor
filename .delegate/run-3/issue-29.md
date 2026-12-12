# #29: R7b no-call-without-timeout: an HTTP call that can wait forever, in Rust, Java and TypeScript

Issue: https://github.com/AlexanderNZ/proctor/issues/29

## What to build

R7b `no-call-without-timeout`: flag an HTTP call only where the library's own default is to wait with no limit at all. The spec is `docs/design/limits-flags-and-sleeps.md`, section "R7b `no-call-without-timeout`", with "How rules are tested" and "Turning the rules on". Its table names each flagged form and each form that isn't flagged.

- Rust, `reqwest` (the async client only): `reqwest::Client::new()`, `::default()`, `reqwest::get(..)`, and a builder chain with no `.timeout(..)`. Without the `reqwest::` prefix, these count only in a file whose `use` lines import `reqwest::Client` or `reqwest::ClientBuilder`, including a grouped import. Nothing under `reqwest::blocking`.
- Java, `java.net.http`: an `HttpRequest.newBuilder(..)` chain that reaches `.build()` with no `.timeout(..)`.
- TypeScript, `axios`, in a file that imports `axios`: the calls with no config, and the calls whose config is an object written in place with no `timeout` key, exactly as the design's table lists them. For `post`, `put` and `patch`, the config is the third argument, and the second is the body.
- C#: no pattern, because `HttpClient.Timeout` defaults to 100 seconds. The explanation says why. This is the exception that `docs/foundations.md` records.
- Recommended level: `required`.

## Acceptance criteria

- [ ] The example test passes for each language. For each form the design lists for this rule, removing that form from the pattern file makes the example test fail (show one red run per form in the report)
- [ ] Each good file holds the near misses that the design's table in "How rules are tested" lists for this rule
- [ ] `proctor check`, with the rule `required` and a copy of the rule's bad file, reports every marked line and exits 1; on the good file it reports nothing
- [ ] `rule.rs` holds the message, fix and agent words that the design gives; `explain.md` gives the recommended level, the false alarms and the misses that the design names, and how to answer each
- [ ] proctor's own `.proctor/config.toml` turns the rule on at its recommended level, and proctor's own code passes it: each case is fixed, or has an `allow` with a reason ("Turning the rules on")
- [ ] The saved outputs that list the rules (for example `explain` with no rule) show the new rule
- [ ] The bad files also hold `axios.post(url, { timeout: 5 })` (flagged: that object is the body) and Rust's grouped import `use reqwest::{Client, Url};` before `Client::new()`
- [ ] Separate `proctor check` tests, one file each, show no finding for: a same-named `get` in a TypeScript file that doesn't import axios; `use reqwest::blocking::Client;` followed by `Client::new()`; a Rust file with its own `Client` type and no reqwest import
- [ ] R7b has no C# pattern, and a `proctor check` test shows that a C# `new HttpClient()` gives no finding with the rule `required`


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.

## Coordinator ruling (2026-12-12), after the first attempt

The first attempt is on the branch `delegate/run-3-issue-29` (the engine can rename it to `delegate/run-3-issue-29-failed-1` when this ticket starts again). Its last commit, `f27054a`, is the coordinator's change to `docs/design/limits-flags-and-sleeps.md`, R7b section. It settles the only open review finding:
- `axios(options)`, a config in a variable passed as the only argument, is flagged, as a named false alarm with its answer (write the config out in place, or call an instance from `axios.create({ timeout })`), because it looks the same as `axios(url)`;
- the miss for a variable or spread config is narrowed to the arguments where a call takes a config, and `axios.get(...args)` is not flagged;
- the table records the forms the code reads: `::reqwest::…` paths, `java.net.http.HttpRequest`, and `require("axios")`.

Start by cherry-picking every commit of that first-attempt branch onto your branch, in order (`git log --reverse <base>..<that branch>`), including `f27054a`. Then check that the code and `explain.md` agree with the design as it now reads, fix any gap test first, and run the tests your change touches. Do not change the design again; if it is still wrong, stop and report.
