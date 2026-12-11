# no-swallowed-error (R1)

An error is caught and then dropped, so nobody learns that it happened.

## What it catches

In Rust:

- a `match` arm `Err(..) => {}` or `Err(..) => ()`;
- `if let Err(..) = … {}` with an empty body;
- an `Err` arm, or an `if let Err` body, that only logs: `println!`, `eprintln!`, `log::…!` or `tracing::…!`;
- `.ok();` on its own line, which turns a failure into nothing and throws it away.

A comment in the handler does not count as handling. The rule leaves `let _ = something();` alone: that is how Rust says "ignored on purpose", and whether that is allowed is a different rule.

In Java:

- an empty `catch`;
- a `catch` that only logs: `System.out.println(..)`, `System.err.println(..)`, `e.printStackTrace()`, or a call on `log`, `logger`, `LOG` or `LOGGER`;
- a `catch` whose only content is a comment, also a `TODO` or `FIXME` comment;
- a `catch` of `Exception` or `Throwable` (also in a multi-catch) that has no `throw` in its body, whatever else it does.

A `catch` of a narrower type that does real work, such as returning a fallback value, is handling and is left alone.

In TypeScript and TSX:

- an empty `catch`;
- a `catch` that only logs: `console.log(..)` or another `console` call, or a call on `log`, `logger`, `LOG` or `LOGGER`;
- a `catch` whose only content is a comment, also a `TODO` or `FIXME` comment;
- a bare `catch`, with no name for the error, that has no `throw` in its body, whatever else it does;
- a promise `.catch(..)` whose callback is empty, holds only comments, or only logs: `.catch(() => {})`, `.catch((e) => console.error(e))`.

A `catch (e)` that names the error and does real work, such as returning a fallback value, is handling and is left alone.

In C#:

- an empty `catch`;
- a `catch` that only logs: `Console.WriteLine(..)` or another `Console`, `Debug` or `Trace` call, or a call on a receiver whose name is `log` or `logger`, in any letter case, with or without a leading `_` (so `log`, `Log`, `LOGGER` and `_logger`), also at the end of a dotted path such as `this.logger`. A name that only ends in those letters, such as `auditLogger`, is not a logger here;
- a `catch` whose only content is a comment, also a `TODO` or `FIXME` comment;
- a `catch` of `Exception`, or a bare `catch`, that has no `throw` in its body, whatever else it does. A throw expression, as in `return value ?? throw new InvalidOperationException(..)`, counts as a `throw`.

A `catch` of a narrower type that does real work, such as returning a fallback value, is handling and is left alone. So is a `catch (Exception e) when (..)`: the `when` filter narrows it.

## Why it matters

A failure that nobody sees still happens. The program carries on in a state that its author did not plan for, and the first sign of trouble is a symptom far from its cause. A 2014 study of production failures in distributed systems (Yuan et al., "Simple Testing Can Prevent Most Critical Failures", OSDI) found that 92% of the catastrophic failures came from errors that were signalled and then handled badly, and 35% came from handlers this simple: empty, only logging, or a TODO.

Logging is not handling. A log line records that something went wrong, then the code carries on as if nothing did.

## Bad

```rust
match charge.refund() {
    Ok(receipt) => send(receipt),
    Err(_) => {} // the refund failed, and nobody will ever know
}
```

```java
try {
    charge.refund();
} catch (Exception e) {
    // TODO
}
```

```typescript
try {
  await charge.refund();
} catch (e) {
  // TODO
}
```

```csharp
try
{
    await charge.RefundAsync();
}
catch (Exception e)
{
    // TODO
}
```

## Good

```rust
let receipt = charge.refund()?;
send(receipt);
```

```java
try {
    charge.refund();
} catch (PaymentException e) {
    throw new IllegalStateException("refund failed", e);
}
```

```typescript
try {
  await charge.refund();
} catch (e) {
  throw new Error("refund failed", { cause: e });
}
```

```csharp
try
{
    await charge.RefundAsync();
}
catch (PaymentException e)
{
    throw new InvalidOperationException("refund failed", e);
}
```

## The fix

Handle the error, pass it to the caller, or say in code why it's safe to ignore.
