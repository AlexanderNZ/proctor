# no-endless-loop (R7a)

A loop is written to run forever.

Recommended level: `flagged`. The rule points a person at loops that look endless, and the person judges. It is not `required`, because a pattern cannot tell a loop that must run until shutdown from a loop that hangs, and because rewriting `loop { … break }` as `while !done { … }` removes the finding without adding a limit. Run it as `report-only` for about a week in a new repository, read the log, and move it to `flagged` if fewer than one finding in ten is a false alarm.

## What it catches

A loop whose own text says it never ends.

In Rust:

- `loop { }`, also with a label;
- `while true { }`.

In Java, TypeScript, TSX and C#:

- `while (true)`;
- `for (;;)`;
- `do { } while (true)`.

A `break` inside one of these loops does not count as a limit. A loop that breaks on a condition that never comes still runs forever.

## What it leaves alone

A loop whose own condition or range ends it, such as `for attempt in 0..MAX_ATTEMPTS` or `while (Instant.now().isBefore(deadline))`. That is a limit.

- a bounded `for`, a `for` over items, and a `for (; i < n;)` with a condition (Java, TypeScript and C#);
- `while` and `do … while` with a condition that is not the plain `true`, such as `while (true && other)`.

## Why it matters

A loop with no limit works in a demo. When the condition that ends it never comes, the process hangs. Holzmann's "Power of Ten" (rule 2) and the coding standard for C of the Jet Propulsion Laboratory (JPL, rule 3) require every loop to have an upper bound. Both make an exception for a loop that is meant never to end, and JPL requires that loop to be marked as such. The `allow` comment is that mark.

## False alarms and what to do

- **A loop that is meant to run until shutdown.** A server loop that accepts requests until it gets a shutdown signal is endless on purpose. Say why in an `allow` comment, for example `// proctor: allow no-endless-loop: the server runs until it gets the shutdown signal`. A coding agent says so in its report, and a person decides.
- **A loop that always ends through a `break`.** A loop that reads until the end of its input, with a `break` at the end, is flagged, because a `break` is not a limit. Put the limit in the loop itself, such as a `for` over the input or a counter, or say why the end always comes in an `allow` comment.

## What it misses, by design

- `while !done`, `while let Some(job) = queue.recv()` and `while (it.hasNext())` can also run forever, and a pattern cannot tell. So rewriting `loop { … break }` as `while !done { … }` removes the finding without adding a limit. That is why the recommended level is `flagged`.
- Recursion with no base case.
- In Rust, code inside a macro call, such as `tokio::select! { .. }`, reaches the syntax tree as plain tokens, so a loop in a macro is not seen. This holds for every rule.

## Bad

```rust
fn poll(ready: &Ready) {
    loop {
        if ready.is_set() {
            break;
        }
    }
}
```

```java
while (true) {
    if (ready.isSet()) {
        break;
    }
}
```

```typescript
for (;;) {
  if (ready.isSet()) {
    break;
  }
}
```

```csharp
do
{
    Poll();
} while (true);
```

## Good

```rust
fn poll(ready: &Ready) -> bool {
    for _attempt in 0..MAX_ATTEMPTS {
        if ready.is_set() {
            return true;
        }
    }
    false
}
```

```java
while (Instant.now().isBefore(deadline)) {
    if (ready.isSet()) {
        break;
    }
}
```

```typescript
for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt++) {
  if (ready.isSet()) {
    break;
  }
}
```

```csharp
while (DateTime.UtcNow < deadline)
{
    Poll();
}
```

## The fix

End the loop on a bound, such as a counter or a deadline.
