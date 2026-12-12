# no-sleep-to-wait (F7)

A call pauses for a fixed time instead of waiting for the thing it needs.

Recommended level: `flagged`. The rule points a person at code that waits for a fixed time, and the person judges whether the wait is right. Run it as `report-only` for about a week in a new repository, read the log, and move it to `flagged` if fewer than one finding in ten is a false alarm.

## What it catches

A call that pauses for a fixed time, also in test code.

In Rust:

- `std::thread::sleep(..)`, `thread::sleep(..)`, `tokio::time::sleep(..)` and `async_std::task::sleep(..)`;
- a bare `sleep(..)`, only in a file whose `use` lines import `sleep` from `std::thread`, `tokio::time` or `async_std::task`. A file with no such import and its own `sleep` function is left alone.

In Java:

- `Thread.sleep(..)`;
- `TimeUnit.<unit>.sleep(..)`, such as `TimeUnit.SECONDS.sleep(2)`.

In TypeScript and TSX:

- a `new Promise(..)` whose callback passes its `resolve` to `setTimeout`, written as `r => setTimeout(r, ms)`, `r => { setTimeout(r, ms); }` or `r => setTimeout(() => r(), ms)`, with or without brackets round the parameter;
- `setTimeout(ms)` imported from `node:timers/promises`, also under another name, such as `import { setTimeout as sleep }`: a call of `sleep(ms)` is a finding;
- Playwright's `page.waitForTimeout(..)`;
- Cypress's `cy.wait(<number>)`.

In C#:

- `Thread.Sleep(..)`;
- `Task.Delay(..)`.

## What it leaves alone

These are time limits or scheduled work, not waits:

- a sleep passed straight to `Promise.race([..])` or `Task.WhenAny(..)`;
- a `setTimeout` that calls `reject`;
- `tokio::time::timeout(..)`;
- a plain `setTimeout(callback, ms)`, which schedules work and does not wait;
- `cy.wait('@alias')`, which waits for a named request;
- Java's `ScheduledExecutorService.schedule(..)`.

## Why it matters

A sleep that waits for something is wrong in two ways. `thread::sleep(Duration::from_secs(2))` to "give the server time to start" is too slow on a fast machine, and too short on a slow one. In a test, the second case is a flaky test. In a study of flaky tests in open-source projects (Luo et al., "An Empirical Analysis of Flaky Tests", FSE 2014), waiting for something asynchronous was the most common cause. The coding standard for C of the Jet Propulsion Laboratory (JPL, rule 7) says not to use delays to synchronise tasks.

## False alarms and what to do

- **A deliberate pause.** A scheduler, a rate limit, or a backoff between retries pauses on purpose. Say why in an `allow` comment, for example `// proctor: allow no-sleep-to-wait: the API allows one request each second`. A coding agent says so in its report, and a person decides.
- **A delay kept in a variable and then raced.** `var delay = Task.Delay(t); await Task.WhenAny(work, delay);` is a time limit, but the rule cannot follow the variable, so it flags `Task.Delay`. Pass the delay straight in: `await Task.WhenAny(work, Task.Delay(t));`.

## What it misses, by design

- A project's own `sleep` or `delay` helper. The list above is a start, not a complete catalogue.
- An import from `timers/promises`, without the `node:` prefix: only `node:timers/promises` is read.
- A `setTimeout` of `node:timers/promises` under a name that the file did not import: only the names in the file's own `import` line are known. An import of the whole module, as in `import * as timers`, is not read.
- In Rust, a `use` of `sleep` under another name (`use std::thread::sleep as nap;`) is not read, so the bare call is not a finding. A plain path, a group, a group nested in another group, and a glob of the module (`use tokio::time::*;`) are read.
- In Rust, code inside a macro call, such as `tokio::select! { .. }`, reaches the syntax tree as plain tokens, so a `sleep` in a macro is not seen. This holds for every rule.

## Bad

```rust
fn start() {
    server::spawn();
    std::thread::sleep(Duration::from_secs(2)); // hopes that the server is ready
    assert!(server::is_up());
}
```

```java
Thread.sleep(2000);
assertTrue(serverIsUp());
```

```typescript
await new Promise((r) => setTimeout(r, 2000));
expect(await serverIsUp()).toBe(true);
```

```csharp
await Task.Delay(2000);
Assert.True(ServerIsUp());
```

## Good

```rust
fn start() {
    let ready = server::spawn();
    ready.recv().unwrap(); // the server says when it is up
    assert!(server::is_up());
}
```

```java
ready.await(5, TimeUnit.SECONDS);
assertTrue(serverIsUp());
```

```typescript
await waitFor(() => serverIsUp());
expect(await serverIsUp()).toBe(true);
```

```csharp
await ready.WaitAsync();
Assert.True(ServerIsUp());
```

## The fix

Wait for the thing itself, such as a channel, a signal or a condition.
