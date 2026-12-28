# no-wait-outside-loop (C2)

A `wait` outside a loop can return before the condition it waits for holds.

## What it catches

In Java: a call of `wait` that no loop of its method encloses. It matches `wait()`, `wait(ms)` and `wait(ms, ns)`, with no receiver, with `this`, or with any receiver, when no `while`, `do`, `for` or enhanced `for` encloses the call inside its method. The finding starts at the word `wait`.

A call in a loop is not flagged, also `do { wait(); } while (!ready);`. `await()` of any kind, `notify()` and `notifyAll()` are not flagged.

The search for a loop goes up from the call as far as the nearest method, constructor, lambda or class body, and no further. A lambda stops the search because its body runs when someone calls it, not once for each turn of the loop around it. So a `wait` in a lambda needs a loop inside the lambda.

The rule is for Java only. The other languages that proctor reads are left out for these reasons:

- **C#** has the same trap with `Monitor.Wait`. No source backs a rule there yet, so C# is a candidate for a later language edition of this rule.
- **Rust** has the same trap with `Condvar::wait`. No source backs a rule there yet, so Rust is a candidate for a later language edition too.
- **TypeScript** (and TSX) has no condition wait, so the problem does not exist there.

## Why it matters

A thread that calls `wait` can wake up with its condition still false. A spurious wakeup is allowed to happen, and a `notifyAll` that was meant for another condition wakes this thread too. Code that calls `wait` once, with no loop, goes on as if the condition held, and works on the wrong state. The failure is rare and does not repeat, so a test seldom finds it.

*Java Concurrency in Practice*, 14.2.2: "you must therefore always call wait from within a loop, testing the condition predicate in each iteration". *Effective Java*, Item 81: "Always use the wait loop idiom to invoke the `wait` method; never invoke it outside of a loop."

## False alarms and what to do

- **A method of another type that is named `wait`** and takes up to two arguments. The rule sees a name, not the type of the receiver. Answer: an `allow` comment that names the type.

## What it misses, by design

- **A `wait` with no lock held.** It throws `IllegalMonitorStateException` the first time it runs, so a test finds it. A pattern that looked for `synchronized` would flag a helper that only a synchronized caller calls.
- **`Condition.await()`.** *Java Concurrency in Practice* names it, but `CountDownLatch.await()` and `CyclicBarrier.await()` share the name and belong outside a loop.
- **A loop that does not test the condition.** Any loop counts.

## Bad

```java
synchronized void take() throws InterruptedException {
    wait();
    consume(queue.remove());
}
```

## Good

```java
synchronized void take() throws InterruptedException {
    while (queue.isEmpty()) {
        wait();
    }
    consume(queue.remove());
}
```

## The fix

Call `wait` inside a `while` loop that tests the condition.
