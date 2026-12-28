# no-async-void (C7)

An `async void` method can't be awaited, so its errors reach no caller.

## What it catches

In C#: a method or a local function that has the `async` modifier and the return type `void`, and is not an event handler or an override. The finding starts at the name of the method.

These are findings:

- `public async void Save(string path)`, with any access modifier, with `static` or `virtual`, with type parameters, with an attribute, with a block body or an expression body;
- an explicit interface implementation, such as `async void IHandler.Run()`;
- a local function: `async void Inner() { … }` inside a method;
- a method that looks like an event handler but is not one by its signature: one parameter, two parameters whose second type does not end in `EventArgs` (`EventArgsFactory` does not), the `EventArgs` parameter first, three parameters, or a second type such as `Wrapper<EventArgs>`, whose name is `Wrapper`.

These are not findings:

- `async Task`, `async Task<T>`, `async ValueTask` and every other return type that is not `void`;
- a method that returns `void` and is not `async`;
- an event handler: exactly two parameters, and the name of the type of the second ends in `EventArgs`, as in `(object sender, EventArgs e)`, `(object? sender, RoutedEventArgs e)`, `(object sender, System.EventArgs e)` or `(object sender, DataEventArgs<string> e)`. A qualifier, a `?` and type arguments are not part of the name. This holds for a local function too;
- an `override async void`: the base class fixes the signature.

The rule is for C# only. The other languages that proctor reads are left out for these reasons:

- **Java** and **Rust** have no `async void`, so the problem does not exist there.
- **TypeScript** (and TSX): an `async` function always returns a `Promise`, so the problem does not exist there. A promise that nobody awaits is a different problem, and a pattern for it needs types.

## Why it matters

A caller can't await an `async void` method, so an exception inside it can't reach the caller. It goes to the synchronization context, and it can end the process. A caller also can't know when the method has finished.

*More Effective C#* (Bill Wagner), Item 28: "Don't write `async void` methods because errors are hidden from callers." The book keeps one place for them: "That point is why you should limit the use of `async void` methods to the locations where you must write them: in event handlers. Everywhere else, never write `async void` methods."

## False alarms and what to do

- **A callback whose signature a framework fixes** but that does not follow the `EventArgs` convention, such as a command handler. Answer: an `allow` comment that names the framework. The comment goes on the line above the name of the method.

## What it misses, by design

- **An `async` lambda or an `async` anonymous method that is passed where an `Action` is expected**, as in `button.Click += async (s, e) => …`, `button.Click += async delegate { … };` or `list.ForEach(async x => …)`. Neither has a written return type: its type comes from the delegate it is converted to, which a pattern can't see.

## Bad

```csharp
public async void Save(string path)
{
    await WriteAsync(path);
}
```

## Good

```csharp
public async Task SaveAsync(string path)
{
    await WriteAsync(path);
}

private async void OnSaveClicked(object sender, EventArgs e)
{
    await SaveAsync(path);
}
```

## The fix

Return `Task`, and await it.
