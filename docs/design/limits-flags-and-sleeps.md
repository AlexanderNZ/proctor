# Design: limits, flag arguments and sleeps (R7a, R7b, F2, F7), and why R2 is a different kind of rule

Status: **accepted** 2026-12-12, with the false-alarm bar below. It adds no dependency. A change to the design is a change to this document first.

This design adds four code rules. Each one is a **pattern**: a shape that proctor looks for in the code's **syntax tree**, the structure a compiler builds from the text (this is a loop, this is a function call). The [pattern rules design](pattern-rules.md) built the engine for patterns and the first rule, R1 ("never swallow an error"). These four rules use that engine as it is.

In the codes, an R rule is meant to fail a build when it's broken, and an F rule flags code for a person to judge. R7a is the exception: it's an R rule recommended at `flagged`, and its section says why.

| Code | Slug | The rule in one line | Recommended level |
|---|---|---|---|
| R7a | `no-endless-loop` | A loop written to run forever says why | flagged |
| R7b | `no-call-without-timeout` | An HTTP call whose library would wait forever has a timeout | required |
| F2 | `no-flag-argument` | A public function isn't two functions picked by a boolean | flagged |
| F7 | `no-sleep-to-wait` | Code doesn't pause for a fixed time to wait for something | flagged |

The **level** decides what a finding does: `required` fails the build, `flagged` is printed for a person to judge, and `report-only` writes it to a log and nothing else ([the check engine design](check-engine.md)). A repository picks each rule's level. The recommended level is a fact that proctor holds for each rule; a pack uses it as that rule's level ([packs](packs.md)).

The last section explains why R2, "use every result", isn't in this list.

## The problem

Each of these passes its tests and fails in production:

- **No limit.** A `loop` that ends only when a condition comes true, or an HTTP call that waits for a reply that never comes. Both work in a demo. When the condition never comes, or the other service stops answering, the process hangs. Holzmann's "Power of Ten" (rule 2) and the coding standard for C of NASA's Jet Propulsion Laboratory (JPL, rule 3) require every loop to have an upper bound, except a loop that's *meant* never to end, which JPL requires to be marked as such. Michael Nygard's *Release It!* makes timeouts one of its core stability patterns: without them, one slow service stalls every caller.
- **A flag argument.** `pub fn save(&self, overwrite: bool) { if overwrite { … } else { … } }` is two functions sharing one name, and a caller that writes `save(true)` says nothing to a reader. Martin Fowler ("FlagArgument") and Robert Martin (*Clean Code*, chapter 3) both name it.
- **A sleep to wait.** `thread::sleep(Duration::from_secs(2))` to "give the server time to start" is too slow on a fast machine and too short on a slow one. The JPL standard (rule 7) says not to use delays to synchronise tasks. In a study of flaky tests in open-source projects (Luo et al., FSE 2014), waiting on something asynchronous was the most common cause.

## Before and after

**Before.** A reviewer has to spot each of these by eye.

**After.** `proctor check` reports them:

```
src/poll.rs:31:5: flagged R7a[no-endless-loop] this loop has no stated limit; fix: end the loop on a bound, such as a counter or a deadline
src/fetch.rs:12:18: required R7b[no-call-without-timeout] this HTTP client or call has no time limit; fix: give it a timeout
src/store.rs:52:5: flagged F2[no-flag-argument] this public function is two functions chosen by a boolean argument; fix: split it into two functions whose names say what each does
tests/server.rs:9:5: flagged F7[no-sleep-to-wait] this call pauses for a fixed time; fix: wait for the thing itself, such as a channel, a signal or a condition
```

Where a case is genuinely fine, a person says why with an `allow` comment (from the pattern rules design), for example `// proctor: allow no-endless-loop: the server runs until it gets the shutdown signal`. The exception is visible in the code and counted in every summary.

A coding agent gets each finding in proctor's **agent format**: its own message and fix for each rule, written for an agent, that never mention `allow`, so an agent fixes the code instead of switching the rule off. Issue #17 adds them as a field of each rule (`RuleSpec::agent`, a message and a fix). Each rule's agent words are given below. Where a rule has a case the agent can't fix in code, such as a loop meant to run until shutdown, the agent's fix tells it to say so in its report, so a person decides.

## R7a `no-endless-loop`

**Flagged:** every loop written to run forever.

| Language | Forms |
|---|---|
| Rust | `loop { }`, `while true { }` |
| Java, TypeScript, C# | `while (true)`, `for (;;)`, `do { } while (true)` |

**A limit** means the loop's own condition or range ends it: `for attempt in 0..MAX_ATTEMPTS`, `while (Instant.now().isBefore(deadline))`. A `break` inside an endless form doesn't count, because a loop that breaks on a condition that never comes still runs forever. A loop that's meant to run until shutdown gets an `allow` with the reason, which is the mark JPL's rule asks for.

**Missed, by design:** `while !done`, `while let Some(job) = queue.recv()`, `while (it.hasNext())` and recursion can also run forever, and a pattern can't tell. So rewriting `loop { … break }` as `while !done { … }` removes the finding without adding a limit. That's why the recommended level is `flagged`: the rule points a person at loops that look endless, and the person judges.

**Agent words.** Message: "this loop can run forever". Fix: "end it on a counter or a deadline; if it must run until shutdown, say so in your report".

## R7b `no-call-without-timeout`

**One test for every language:** flag an HTTP call only where the library's own default is to wait with no limit at all. A long default is still a limit.

| Language and library | Flagged | Not flagged, and why |
|---|---|---|
| Rust, `reqwest` | `reqwest::Client::new()`, `reqwest::Client::default()`, `reqwest::get(..)`, and a `reqwest::Client::builder()` or `reqwest::ClientBuilder::new()` chain with no `.timeout(..)`. `Client::new()`, `Client::default()`, `Client::builder()` and `ClientBuilder::new()` without the `reqwest::` prefix count in a file whose `use` lines import `reqwest::Client` or `reqwest::ClientBuilder`. Each path also counts written from the crate root, with a leading `::`. | Anything under `reqwest::blocking`: its default timeout is 30 seconds. The async client's default is "no timeout". Both are from the reqwest source (`blocking/client.rs`, `async_impl/client.rs`). |
| Java, `java.net.http` | an `HttpRequest.newBuilder(..)` or `java.net.http.HttpRequest.newBuilder(..)` chain that reaches `.build()` with no `.timeout(..)` | `HttpClient` itself: it has no reply timeout, only `connectTimeout`, which limits opening a connection. The JDK source says a request with no timeout is "the same as setting an infinite Duration, i.e. block forever". |
| TypeScript, `axios` | in a file that imports `axios` (an `import` of it, `import axios = require("axios")`, or a top-level `const axios = require("axios")`), these calls when they have no config: `axios.create()`, `axios(url)`, `axios.get`, `delete`, `head` and `options` with only a URL, and `axios.post`, `put` and `patch` with no third argument (their second argument is the request body, not a config). And these calls when their config is an object written out in place with no `timeout` key: `axios.create(config)`, `axios(config)`, the second argument of `axios(url, config)`, `axios.request(config)`, the second argument of `get`, `delete`, `head` and `options`, and the third argument of `post`, `put` and `patch`. | `fetch`: in Node its default limits are 300 seconds (undici), and its defaults depend on where the code runs, so it's left out. axios's default `timeout` is `0`, which means none. |
| C# | nothing | `HttpClient.Timeout` defaults to 100 seconds (Microsoft's API docs). |

So R7b has no C# pattern, because the problem it checks for doesn't exist there. That's a deliberate exception to "a rule covers every language", and the rule's explanation says why.

**False alarms, named, each with its answer:**
- A Rust client built without a timeout, where every request sets one (`client.get(url).timeout(d)`), is flagged where the client is built. The answer is an `allow` on the client, with the reason.
- A builder kept in a variable, with `.timeout(..)` set in a later statement, is flagged. The answer is to chain the call.
- An axios setup that sets `axios.defaults.timeout` once is flagged on every call. The answer is `const api = axios.create({ timeout })`, then call `api`.
- An axios config kept in a variable and passed as the only argument, as in `axios(options)`, is flagged, because it looks the same as `axios(url)`. The answer is to write the config out in place, or to call an instance from `axios.create({ timeout })`.

**Missed, by design:**
- An axios config that's a variable, or holds a spread (`{ ...options }`), where the call takes a config (the only argument of `create` and `request`, the second argument of `axios(url, config)`, `get`, `delete`, `head` and `options`, and the third of `post`, `put` and `patch`), can't be read, so it isn't flagged. A call with a spread argument, such as `axios.get(...args)`, isn't flagged for the same reason.
- Calls on an instance from `axios.create` aren't flagged; the `create` call is checked instead.
- An import under another name isn't recognised.
- Other HTTP libraries (Java's OkHttp, Apache HttpClient or Spring's `RestTemplate`; Node's `got` or `node-fetch`; Rust's `ureq` or `hyper`) aren't covered yet.

**Agent words.** Message: "this HTTP client or call can wait forever for a reply". Fix: "give it a timeout".

## F2 `no-flag-argument`

**Flagged:** a public function whose **whole body** is one `if` on one of its boolean parameters, with an `else`: `if flag { A } else { B }`, or `if !flag`. That body is two functions, and the boolean picks one. The fix is to split it into two, such as `save_new()` and `overwrite()`.

A function that only *starts* with a check, such as `if dry_run { return Ok(()); }` followed by more work, isn't flagged. Nor is a boolean used later in the body, passed on, or stored.

**Public, per language:**

| Language | Counted | Not counted |
|---|---|---|
| Rust | `pub fn` | `pub(crate)`, `pub(super)`, private functions, and methods inside an `impl Trait for Type` block (the trait fixes the signature) |
| Java | `public` methods | constructors, methods marked `@Override`, methods declared in an interface |
| C# | `public` methods | constructors, `override` methods, interface members |
| TypeScript | exported functions (`export function f`, `export const f = (…) =>`) and the methods of an exported class that aren't `private`, `protected`, `#name` or `override` | anything that isn't exported |

**A boolean parameter** is `bool` in Rust; `boolean` or `Boolean` in Java; `bool` or `bool?` in C#; and in TypeScript `boolean`, `flag?: boolean`, or a parameter with no type and a default of `true` or `false`.

In Rust, an `allow` for F2 goes on the line just before `pub fn`, after any attribute such as `#[must_use]`, because that's where the finding starts.

**False alarms, named:**
- A function whose callers pass a computed value, not a literal `true` or `false`. Fowler's article accepts a boolean that comes from data. A pattern can't see the callers, which is why the recommended level is `flagged`. proctor's own `Format::default_for(stdout_is_terminal: bool)` is an example.
- A method that implements an interface or a trait without saying so, so its signature is fixed: a C# method that implements an interface with no keyword, a Java override with no `@Override`, a TypeScript method that implements an interface.
- A `pub fn` inside a private Rust module, which isn't public outside the crate.

**Agent words.** Message: "this function does two different things chosen by a boolean argument". Fix: "split it into two functions whose names say what each does; if callers pass a computed value, not `true` or `false`, say so in your report".

## F7 `no-sleep-to-wait`

**Flagged:** a call that pauses for a fixed time.

| Language | Flagged |
|---|---|
| Rust | `std::thread::sleep(..)`, `thread::sleep(..)`, `tokio::time::sleep(..)`, `async_std::task::sleep(..)`, and a bare `sleep(..)` in a file whose `use` lines import one of them |
| Java | `Thread.sleep(..)`, `TimeUnit.<unit>.sleep(..)` |
| TypeScript | a `new Promise(..)` whose callback passes its `resolve` to `setTimeout`, written as `r => setTimeout(r, ms)`, `r => { setTimeout(r, ms); }` or `r => setTimeout(() => r(), ms)`; `setTimeout(ms)` imported from `node:timers/promises`, including under another name such as `import { setTimeout as sleep }`; Playwright's `page.waitForTimeout(..)`; Cypress's `cy.wait(<number>)` |
| C# | `Thread.Sleep(..)`, `Task.Delay(..)` |

That includes test code.

**Not flagged, because these are timeouts or scheduled work, not waits:**
- a sleep passed straight to `Promise.race([..])` or `Task.WhenAny(..)`;
- a `setTimeout` that calls `reject`;
- `tokio::time::timeout(..)`;
- a plain `setTimeout(callback, ms)`, which schedules work and doesn't wait;
- `cy.wait('@alias')`, which waits for a named request;
- Java's `ScheduledExecutorService.schedule(..)`.

**False alarm, named:** a delay stored in a variable and then raced, such as `var delay = Task.Delay(t); await Task.WhenAny(work, delay);`. The answer is to pass it straight in.

**Missed, by design:** a project's own `sleep` or `delay` helper. The list above is a start, not a complete catalogue. Legitimate uses, such as a scheduler, a rate limit or a backoff between retries, get an `allow` with the reason.

**Agent words.** Message: "this call pauses for a fixed time". Fix: "wait for the thing itself, such as a channel, a signal or a condition; if the pause is deliberate, such as a backoff between retries or a rate limit, say so in your report".

## One miss that applies to every rule: Rust macros

In Rust, code inside a macro call, such as `tokio::select! { .. }`, `tokio::join!(..)` or `vec![..]`, reaches the syntax tree as plain tokens, not as calls or loops. So none of these rules sees inside a macro. That hides a real `sleep` inside `select!`, and also the common `select!` timeout idiom.

## R2: a different kind of rule

R2 is "use every result, or discard it on purpose". An unused result is invisible in the syntax tree: whether `save(x);` throws away something important depends on what `save` returns, and only the compiler knows that. Each language's compiler or linter already checks it:

| Language | The check |
|---|---|
| Rust | `unused_must_use`, a warning by default; `-D warnings` makes it an error |
| Java | Error Prone's `CheckReturnValue`, which only covers methods annotated with `@CheckReturnValue` |
| TypeScript | `@typescript-eslint/no-floating-promises` |
| C# | `CS4014` and `CA1806` |

A pattern can only see deliberate discards (`let _ =` in Rust, `_ =` in C#, `void` in TypeScript, `var _ =` in Java). Those are already on purpose, and some projects write them often: proctor's own lint settings require `let _ =` for every unused value, and its code holds dozens. A pattern rule on discards would mostly flag correct code.

So R2 needs its own design: a check that a repository has turned those compiler and linter settings on. That reads build files (`Cargo.toml`, an ESLint config, a `.csproj`, a Gradle build), not source code, and it's a new kind of rule for the engine.

## How rules are tested

Each rule has, for each language it has patterns for, a **bad file** of code it must catch and a **good file** of code it must leave alone. In the bad file, each line the rule must flag ends with the marker `// proctor: expect`. The **example test** runs the rule on both files and fails unless the flagged lines in the bad file are exactly the marked lines, and the good file gets nothing. A **near miss** is a line in the good file that looks like the rule's shape but isn't, so the test fails if the rule grows too broad. (TypeScript and TSX have separate files.)

For every rule:

1. The example test passes. For each form this design lists for the rule, in its tables or its text, removing that form from the pattern file makes the example test fail.
2. `proctor check`, with the rule `required` and a copy of the rule's bad file, reports every marked line and exits 1. On the good file, it reports nothing.
3. proctor's own code passes the rule.

Each good file holds these near misses:

| Rule | Near misses |
|---|---|
| R7a | a bounded `for`; `for (; i < n;)` (Java, TypeScript, C#); `while !done` (missed by design, so a change that starts flagging it is noticed) |
| R7b | Rust: a builder chain with `.timeout(..)`, `reqwest::blocking::get(..)`, `reqwest::blocking::Client::new()`. Java: a request chain with `.timeout(..)`, `HttpClient.newHttpClient()`. TypeScript: `axios.get(url, { timeout: 5000 })`, `axios.create({ timeout })` (the shorthand key), `fetch(url)` |
| F2 | a private function; a `pub(crate)` or non-exported function; an override; a constructor; a body that is only `if flag { A }` with no `else`; `if flag { A } else { B }` followed by another statement; a body that starts with a guard and goes on; a boolean used later; `if self.flag`; a non-boolean parameter |
| F7 | a sleep passed straight to `Promise.race` or `Task.WhenAny`; a `setTimeout` that rejects; a plain `setTimeout(callback, ms)`; `cy.wait('@alias')`; `tokio::time::timeout(..)`; `ScheduledExecutorService.schedule(..)`; a bare `sleep(..)` in a Rust file with no matching import |

The bad files add the cases that catch a wrongly ordered pattern: F2's flag as the second boolean parameter, `if !flag`, and a comment before the `if`. R7b's bad files also hold `axios.post(url, { timeout: 5 })`, which is flagged because that object is the body, and Rust's grouped import `use reqwest::{Client, Url};` before `Client::new()`.

A case that needs different imports from the good file can't share it, so it's tested by a `proctor check` test on a separate file instead. Those cases are: a same-named `get` in a TypeScript file that doesn't import axios; `use reqwest::blocking::Client;` followed by `Client::new()` (not flagged); and a Rust file with its own `Client` type and no reqwest import (not flagged).

## Turning the rules on

- **In other repositories:** proctor never runs a rule above `report-only` by itself; in a pack that's switched on, a rule that joins later runs `report-only` until the repository has reviewed it ([packs](packs.md)). The advice for each new rule is to run it as `report-only` for about a week, read the log, and move it to its recommended level only if false alarms are rare: fewer than one false alarm in ten findings (the maintainer's bar, 2026-12-12).
- **In proctor's own repository:** each rule is turned on at its recommended level in the ticket that adds it, as R1 is in proctor's own configuration. The check engine design's "proctor checks proctor" makes this a deliberate exception to "no rule goes straight to failing builds". The same exception as the check engine's applies: proctor's own configuration uses `[packs]` only after a release that knows it is installed. Any case already in proctor's code is fixed, or given an `allow` with a reason, in the same ticket.

## The work

One ticket per rule, each covering every language the rule has patterns for. The four tickets don't depend on each other. All four depend on:

- the merge of the run that builds the pattern engine and the check engine (GitHub issues #8 to #20);
- C# support (issue #20), for the C# forms;
- the agent format and its per-rule agent words (issue #17).

The coordinator (the maintainer's lead agent, which alone may change these files) makes two edits to other documents:

- **`docs/foundations.md`:** a rule covers every supported language, except a language where the problem it checks for doesn't exist, as for R7b in C#. The rule's explanation says why.
- **[Pattern rules](pattern-rules.md):** the sentence that leaves `let _ =` to R2 points at this document's R2 section, and names R2 "use every result", as this document does, and § Languages gets the same exception as foundations.

## Not in this design

- R2, which needs a design of its own.
- R7 for database queries without a page size, and retries without a maximum. Both are still out. The list of database calls that [data access](data-access.md) needed is built into proctor, one entry per library, as R7b's is.
- HTTP libraries other than the four above.
- F2 for booleans used later in the body.
- F7 for a project's own sleep helpers.
