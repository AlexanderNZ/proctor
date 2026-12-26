# no-lock-without-finally-unlock (C5)

A lock released outside a `finally` stays held when the code it guards throws.

## What it catches

In Java: a statement `x.lock();` or `x.lockInterruptibly();` that no `try` with a `finally` that calls `x.unlock()` follows. The rule reads the receiver `x` as written, and it reads the statements in this order:

- The next statement after the `lock()` must be a `try` or a `try` with resources. Comments between them do not count, so a line comment, a block comment or a doc comment is passed.
- That `try` must have a `finally`, and the `finally` must call `unlock()` on the same receiver, at any depth of the `finally`.

A `lock()` statement is not a finding when it is inside the body of a `try` whose `finally` calls `unlock()` on the same receiver, at any depth of the body. The `catch` and the `finally` of that `try` are not its body. A lambda, a method, a constructor or a class body ends the search, because its code runs when someone calls it, not when the `try` runs.

These are findings:

- `lock()` and then the work and then `unlock()`, with no `try`;
- `lock()` and then a `try` that has `unlock()` in its body and no `finally`;
- `lock()` and then a `try` with a `finally` that does not call `unlock()`, or that calls `unlock()` on another receiver;
- `lock()` and then a statement that is not a `try`, also when a `try` with the right `finally` follows that statement.

The rule reads a file only when it imports `java.util.concurrent.locks` or a type from it (`import java.util.concurrent.locks.*;` and `import java.util.concurrent.locks.ReentrantLock;` both count). This keeps out the `lock()` methods of the domain, such as `account.lock()`. The finding starts at the name of the call, `lock` or `lockInterruptibly`.

The rule is for Java only. The other languages that proctor reads are left out for these reasons:

- **C#** has the same trap in `Monitor.Enter` without a `finally`. No source backs a rule there yet, so C# is a candidate for a later language edition of this rule. C# code mostly uses the `lock` statement, which releases the lock by itself.
- **TypeScript** (and TSX) has no lock, so the problem does not exist there.
- **Rust** guards release their lock when they are dropped, so the problem does not exist there.

## Why it matters

An explicit lock is not released by the language. If the code between `lock()` and `unlock()` throws, `unlock()` never runs, and the lock stays held. The failure shows long after the bug: the next thread that takes the lock waits for ever.

*Java Concurrency in Practice*, 13.1: "the lock must be released in a finally block. Otherwise, the lock would never be released if the guarded code were to throw an exception." And: "Failing to use finally to release a Lock is a ticking time bomb."

## False alarms and what to do

- **A lock that another method releases on purpose.** Hand-over-hand locking and other locking that is not in one block is what explicit locks are for. Answer: an `allow` that names the method that releases the lock.
- **The receiver written two ways**, `lock.lock()` and then `this.lock.unlock()`. The rule compares the receivers as written, so these are two locks to it. Answer: write the receiver one way.

## What it misses, by design

- **A file that names a lock type by its full name without importing it.** The import condition is what keeps out `account.lock()` and the other `lock()` methods of the domain.
- **A `lock()` inside the `try` it guards**, when the `finally` unlocks. If `lock()` fails, the `finally` unlocks a lock that this thread does not hold, which throws and hides the first error. The lock is still released on every path, so this is not the defect of this rule.
- **`tryLock()` with no `finally`.** The rule reads `lock()` and `lockInterruptibly()` only.

## Bad

```java
import java.util.concurrent.locks.Lock;

class Counter {
    private final Lock lock = new ReentrantLock();
    private int count;

    void increment() {
        lock.lock();
        count++;
        lock.unlock();
    }
}
```

## Good

```java
import java.util.concurrent.locks.Lock;

class Counter {
    private final Lock lock = new ReentrantLock();
    private int count;

    void increment() {
        lock.lock();
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }
}
```

## The fix

Follow `lock()` with `try { … } finally { unlock(); }`.
