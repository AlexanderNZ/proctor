# no-throw-in-dispose-or-finalizer (C10)

A `throw` that can leave `Dispose`, `DisposeAsync` or a finalizer hides the error that was already on its way, or ends the process.

## What it catches

In C#: a `throw` statement or a `throw` expression whose nearest member is one of these:

- `Dispose()` or `Dispose(bool)`, also written `IDisposable.Dispose()`;
- `DisposeAsync()`, also written `IAsyncDisposable.DisposeAsync()`;
- a finalizer, `~T()`.

The finding starts at `throw`.

These are findings:

- `if (stream == null) { throw new InvalidOperationException(); }` in `Dispose`;
- `throw new X();` as the body of an expression-bodied member, and `x ?? throw new X()`, which is a `throw` expression;
- a `throw;` in a `catch` in `Dispose`: it leaves the method;
- a `throw` in the `catch` or the `finally` of a `try`, and a `throw` after the `try`;
- a `throw` in a `try` that has only a `finally`, because nothing there catches it.

These are not findings:

- a `throw` in the `try` block of a `try` that has a `catch`, at any depth, because the `catch` can take the failure. A `try` whose `catch` does not catch what its block throws counts as caught;
- a `throw` in a lambda, an anonymous method or a local function inside the method: it can run after the method has ended, so the rule does not read it;
- a `throw` in any other member: a constructor, `Run()`, a property, `Close()`, `Dispose(int)`, `Dispose(bool, bool)` or `DisposeAsync(CancellationToken)`;
- the words `throw` in a comment or a string.

The rule is for C# only. The other languages that proctor reads are left out for these reasons:

- **Java** keeps a failure of `close()` in a try-with-resources as a suppressed exception, and **TypeScript** does the same with `SuppressedError` in a `using` declaration, so the problem does not exist there.
- **Rust** has a `drop` that cannot return an error, so the problem as this rule states it does not exist there. A panic in `drop` is another rule.

## Why it matters

`Dispose` often runs in the `finally` of a `using`, while another exception is already on its way. A `throw` there replaces that exception, and the first one is lost. A finalizer runs on a thread of the runtime, and an exception that leaves it ends the process.

*Effective C#* (Bill Wagner), chapter 5: "Finalizers and `Dispose` methods must not throw exceptions. In both cases, throwing an exception can cause more problems than any alternative." On the replaced exception: "The .NET environment loses the first exception and throws the new exception. You can't catch the initial exception anywhere in your program; it was eaten by the system."

## False alarms and what to do

- **A method named `Dispose` on a type that is not disposable and is not called by `using`.** Answer: use a different name for the method. An `allow` comment also works: put it on the line above `throw`.

## What it misses, by design

- **A call that throws**, such as `ThrowIfDisposed()` or `ArgumentNullException.ThrowIfNull(x)`. The rule sees only the word `throw`.
- **A `try` whose `catch` does not catch what its block throws.** It counts as caught.

## Bad

```csharp
public void Dispose()
{
    if (stream == null)
    {
        throw new InvalidOperationException("no stream");
    }
    stream.Dispose();
}
```

## Good

```csharp
public void Dispose()
{
    try
    {
        stream.Dispose();
    }
    catch (IOException e)
    {
        log.Warn(e.Message);
    }
}
```

## The fix

Handle the failure inside the method and record it, with a log line or a counter. Do not let it leave `Dispose` or the finalizer.
