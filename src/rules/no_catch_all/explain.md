# no-catch-all (C1)

A `catch` takes every error, so a bug gets the same handling as the failure the code expected.

This rule is for a person to read, not for a build to fail on. Run it as `report-only`, read what it finds with `proctor check --include-report-only`, and decide for each finding whether the `catch` is the right code. Many are: see "False alarms and what to do".

## What it catches

A `catch` that takes every error and has no `throw` anywhere in its body.

In Java: a `catch` of `Exception` or `Throwable`, alone, in a multi-catch such as `catch (Exception | Error e)`, or written with its package, `java.lang.Exception` or `java.lang.Throwable`.

In C#: a `catch` of `Exception`, with or without a name, also written `System.Exception` or `global::System.Exception`, and a bare `catch`. A `catch` with a `when` filter is never flagged: the filter narrows it.

In TypeScript and TSX: a bare `catch { … }`, with no name for the error. A `catch` in TypeScript takes every error, because the language has no typed `catch`. Flagging each one would flag every `try`. A bare `catch` is the one that cannot look at what it caught, so it cannot tell a bug from the failure it expected. A `catch (e)` can check `e instanceof …` and rethrow the rest, and whether it does is beyond a pattern.

In every language, a `catch` with a `throw` anywhere in its body is not flagged. That includes `throw;`, `throw e`, `throw new X(e)` and C#'s `x ?? throw …`.

In Rust, nothing is flagged, and the rule has no Rust pattern. A bug in Rust is a panic, not an `Err`, and the errors that a function can return are in its signature. So a `match` with `Err(_) => fallback` handles errors of a type that the code names. The one way to take every panic, `std::panic::catch_unwind`, is rare. It sits at the places that this rule's false alarms name: a thread pool, a test harness, a call across FFI. The problem that the rule checks for does not exist in Rust's error handling.

## Why it matters

A `catch (Exception e)` around a database call takes the `SQLException` that it was written for, and also the `NullPointerException` from a bug on the line above. The user sees "That didn't go through", and nobody sees the bug. The failure that the code expected and the bug that nobody expected get the same handling.

This is not the same as R1 `no-swallowed-error`. R1 says that an error is dropped. A catch of every error often does handle the error: it tells the user, returns a fallback, or records the failure. C1 says something else, and it is true for that handler too: the `catch` cannot tell the error it expected from a bug.

An empty `catch (Exception e) {}` is both. It gets two findings, one of R1 and one of C1, and each says a true thing. An `allow` comment for R1 covers R1 only.

## False alarms and what to do

- **A top-level handler**: a scheduled job, a startup listener, an event listener, a `main`. An error that leaves it stops the application or loses the next run. Answer: an `allow` comment that says so.
- **A fallback around one call that throws for bad input**, such as `new URL(text)`, `JSON.parse(text)`, `Intl.NumberFormat` or `localStorage`. In TypeScript they throw errors that a `catch` cannot pick out by type. Answer: an `allow` comment, or a narrower `try`.
- **Test code that catches to assert on the error.** Answer: the test framework's own assertion for a thrown error, or an `allow` comment.

## What it misses, by design

- **A type that is wide but is not every error**: Java's `RuntimeException`, a library's own base exception.
- **TypeScript's `catch (e)` that never reads `e`**, and a promise `.catch(() => …)` whose callback takes no error. Both are the bare `catch` in another form. They are not flagged yet.
- **A `throw` that is in the body but rarely runs**, in one branch or in a nested function. Any `throw` counts as rethrowing.
- **A C# `when` filter that is always true.**
- **In Rust**, `catch_unwind`, and an `Err(_)` arm on a type that holds any error (`anyhow::Error`, `Box<dyn Error>`). A pattern cannot see the type of an expression.

## Bad

```java
try {
    charge.refund();
} catch (Exception e) {
    showError("That didn't go through");
}
```

```typescript
try {
  await charge.refund();
} catch {
  setError("That didn't go through");
}
```

```csharp
try
{
    await charge.RefundAsync();
}
catch (Exception)
{
    ShowError("That didn't go through");
}
```

## Good

```java
try {
    charge.refund();
} catch (PaymentException e) {
    showError("That didn't go through");
}
```

```typescript
try {
  await charge.refund();
} catch (e) {
  if (!(e instanceof PaymentError)) {
    throw e;
  }
  setError("That didn't go through");
}
```

```csharp
try
{
    await charge.RefundAsync();
}
catch (Exception e) when (e is PaymentException)
{
    ShowError("That didn't go through");
}
```

## The fix

Catch the errors you expect, and rethrow the rest.
