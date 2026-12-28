# no-throw-ex (C9)

`throw e;` in a `catch` starts the stack trace again at that line, so the place where the error began is lost.

## What it catches

In C#: a `throw` statement that throws a plain name, inside a `catch` that declares the same name. The finding starts at `throw`.

These are findings:

- `catch (IOException e) { Log(e); throw e; }`, also when the `catch` has a `when` filter;
- a `throw e;` in a branch, a `switch` or a nested `try` inside the `catch`;
- an inner `catch` that throws the name of an outer `catch`, as in `catch (IOException outer) { try { … } catch (TimeoutException inner) { throw outer; } }`. An inner `catch` with another name does not hide the outer one;
- a `catch` that sits inside a lambda, an anonymous method or a local function, and throws its own name.

These are not findings:

- `throw;`, with or without a name on the `catch`, and a `catch` with no name;
- `throw new StoreException("…", e)`, `throw other;`, `throw e.InnerException;` and `ExceptionDispatchInfo.Capture(e).Throw()`;
- a `throw` of a name that no `catch` around it declares, also after the `catch` has ended;
- a `throw e;` in a lambda, an anonymous method or a local function inside the `catch`: it can run after the `catch` has ended, so the rule does not read it;
- a `throw` expression, as in `x ?? throw e`;
- the words `throw e;` in a comment or a string.

The rule is for C# only. The other languages that proctor reads are left out for these reasons:

- **Java** and **TypeScript** keep the original stack trace when a caught exception is thrown again by name, so the problem does not exist there.
- **Rust** has no `throw`, so the problem does not exist there.

## Why it matters

`throw e;` throws the object again, but the runtime sets its stack trace to the line of the `throw`. The frames that show where the error began are gone, and the person who reads the log sees only the `catch`. `throw;` keeps the trace.

*Effective C#* (Bill Wagner), chapter 5 "Exception Practices": "Don't throw the exception explicitly; that creates a new exception object and creates a new origin of the throw point."

## False alarms and what to do

- **A `catch` variable that the body assigns a new exception before it throws it**, as in `e = new X(…); throw e;`. A new exception has no trace to lose. It is rare. Answer: write `throw new X(…)` directly. An `allow` comment also works: put it on the line above `throw`.

## What it misses, by design

- **`throw ex;` where `ex` is a copy of the variable of the `catch`.** The rule reads the name as written and does not follow a copy.

## Bad

```csharp
public void Delete(string path)
{
    try
    {
        File.Delete(path);
    }
    catch (IOException e)
    {
        log.Warn(e.Message);
        throw e;
    }
}
```

## Good

```csharp
public void Delete(string path)
{
    try
    {
        File.Delete(path);
    }
    catch (IOException e)
    {
        log.Warn(e.Message);
        throw;
    }
}
```

## The fix

Write `throw;`. To change the type of the error, throw a new exception that takes the caught one as its inner exception.
