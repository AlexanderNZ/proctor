# no-lock-on-public-object (C8)

A `lock` on an object that other code can reach can deadlock with code you don't control.

## What it catches

In C#: a `lock` statement whose object is `this`, a `typeof` expression, or a string literal. The finding starts at `lock`.

These are findings:

- `lock (this)`, in a method, a lambda, a local function or an accessor, with a block body or a single statement as the body;
- `lock (typeof(Orders))`, also with a generic or a qualified type, such as `typeof(List<int>)`;
- `lock ("orders")`, also a verbatim string (`@"orders"`), a raw string (`"""orders"""`) and an empty string;
- a `lock` on `this` inside a `lock` on a field. Only the inner `lock` is a finding.

These are not findings:

- `lock (_gate)`, `lock (this._gate)` and any other identifier or member, also `lock (Registry.Gate)`, a parameter, or the result of a call;
- `this` in the body of a `lock`, as in `lock (_gate) { Log(this); }`;
- a call named `Lock`, `Monitor.Enter(this)`, and the words `lock (this)` in a comment or a string;
- an interpolated string, `lock ($"orders-{name}")`: it builds a new string each time it runs.

The rule is for C# only. The other languages that proctor reads are left out for these reasons:

- **Java**: `synchronized (this)` takes the same lock, but a `synchronized` method locks `this` and a `static synchronized` method locks the class. Both are the standard Java monitor pattern, and the Java books mined back no rule against them. A pattern that flagged `synchronized (this)` and not the method would push code to the method, which locks the same object. No source backs a rule there, and Java's idiom differs, so Java is not a candidate for a later edition.
- **TypeScript** (and TSX) has no lock, so the problem does not exist there.
- **Rust**: a `Mutex` owns its data, so nothing else can lock it, and the problem does not exist there.

## Why it matters

`lock(this)` and `lock(typeof(MyType))` have the nasty effect of creating your lock object based on a publicly accessible instance. Any code that can reach the object can lock it too, and a deadlock between them is hard to trace. The runtime shares one object for each string literal across the process, so a `lock` on a literal is the same case.

*More Effective C#* (Bill Wagner), chapter 4 "Parallel Processing": "When you decide what to lock, pick a private field that's not visible to any callers. Do not lock a publicly visible object." Locking on `this` "relies on all clients in the entire world knowing that they can never lock on anything except the current object or the current type. It will fail, because it can't be enforced."

## False alarms and what to do

- **`lock (this)` in a `private` nested class** that nothing outside can reach. Answer: lock a private field anyway. It costs one line. An `allow` comment also works: put it on the line above `lock`.

## What it misses, by design

- **A `lock` on a `public` field or property.** The book's "a publicly visible object" covers it, but to see that a member is public the rule would need its declaration. The rule keeps to the three forms that are public by construction.
- **`this` in parentheses or behind a cast**, as in `lock ((this))` or `lock (this as object)`. The rule reads the object as written.

## Bad

```csharp
public class Orders
{
    private int count;

    public void Add()
    {
        lock (this)
        {
            count++;
        }
    }
}
```

## Good

```csharp
public class Orders
{
    private readonly object gate = new object();
    private int count;

    public void Add()
    {
        lock (gate)
        {
            count++;
        }
    }
}
```

## The fix

Lock a private `readonly` field that holds a new object.
