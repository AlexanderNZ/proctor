# no-unsafe-double-checked-locking (C3)

Double-checked locking on a field that isn't `volatile` can hand out an object before it's built.

## What it catches

In Java: double-checked locking that assigns a field which the file declares without `volatile`. The shape is a `synchronized` block in the body of an `if` that compares something with `null` by `==`. Inside the block is a second `if` that compares with `null`, and the body of that `if` assigns a field, as `f = …` or `this.f = …`. The class that holds the lock declares that field with no `volatile` modifier. The finding starts at the word `synchronized`.

It matches the classic form, `if (f == null) { synchronized (…) { if (f == null) { f = …; } } }`, and the local-copy form, `T r = f; if (r == null) { synchronized (…) { r = f; if (r == null) { f = r = …; } } }`. The first target of a chain of assignments is the field.

A field that is `volatile` is not flagged. The holder-class idiom, a `synchronized` getter and one `null` check with no lock are not flagged.

The rule is for Java only. The other languages that proctor reads are left out for these reasons:

- **C#** has a different memory model, and its `Lazy<T>` idiom is the usual answer, so the problem as this rule states it does not exist there.
- **TypeScript** (and TSX) has no shared-memory threads, so the problem does not exist there.
- **Rust** has no data race in safe code, and `OnceLock` is the idiom, so the problem does not exist there.

## Why it matters

Without `volatile`, a second thread can see the field set before the constructor of the object has run. It then uses an object that is only partly built. The failure is rare and does not repeat, so a test seldom finds it.

*Java Concurrency in Practice*, 16.2.4: "Double-checked locking is a broken idiom for reducing synchronization overhead in lazy initialization". *Effective Java*, Item 83: "Because there is no locking once the field is initialized, it is *critical* that the field be declared `volatile`."

## False alarms and what to do

- **A local with the same name as a field that isn't `volatile`**, where the second `if` assigns the local. The rule sees a name, not which variable it means. Answer: rename the local.
- **A lazy object that is immutable**, with every field `final`. The rules of Java for final fields make the idiom safe without `volatile`. Answer: declare the field `volatile` anyway. It is one word, and the next reader need not check every field of the object.

## What it misses, by design

- **A second `if` whose first assignment isn't the field**, as in `tmp = build(); f = tmp;`. The first assignment names `tmp`, which isn't a field, and nothing goes back to look at the later assignment.
- **A field that a superclass or another file declares.** One file can't show the modifiers of that field.
- **Double-checked locking on a `boolean` flag**, as in `if (!ready) { synchronized (…) { if (!ready) { init(); ready = true; } } }`. It is broken in the same way. The rule looks for `null` checks only.
- **A `static volatile` field.** It is correct. *Effective Java*, Item 83, says that the holder class idiom is a better choice for a static field, but that is advice and not a defect.

## Bad

```java
class Registry {
    private static Helper instance;

    static Helper get() {
        if (instance == null) {
            synchronized (Registry.class) {
                if (instance == null) {
                    instance = new Helper();
                }
            }
        }
        return instance;
    }
}
```

## Good

```java
class Registry {
    private static volatile Helper instance;

    static Helper get() {
        if (instance == null) {
            synchronized (Registry.class) {
                if (instance == null) {
                    instance = new Helper();
                }
            }
        }
        return instance;
    }
}
```

## The fix

Declare the field `volatile`, or replace the lazy field with a holder class.
