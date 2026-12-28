# no-interrupt-swallow (C4)

A caught interrupt that isn't restored is lost, so the code that asked the thread to stop never learns it.

## What it catches

In Java: a `catch` of `InterruptedException` that neither rethrows nor restores the interrupt. The `catch` can name the type alone, in a multi-catch (`catch (ExecutionException | InterruptedException e)`), or by its full name (`java.lang.InterruptedException`). It is a finding when both of these hold:

- the body of the `catch` has no `throw`, at any depth, so `throw e;`, `throw new X(e);` and a `throw` in a branch all pass it;
- the nearest method, constructor or lambda has no call named `interrupt`, in the `catch` or anywhere else in its body. `Thread.currentThread().interrupt()` in the `catch` passes, and so does the same call in a later `finally`.

An empty `catch`, one that only logs, and one that does something else, such as `return false;`, are all findings. The finding starts at the word `catch`.

A `catch` in a class that extends `Thread` is not flagged, also when the superclass is written `java.lang.Thread`, and also in the body of `new Thread() { … }`. Only the nearest class body counts: a nested class or an anonymous class in a `Thread` is judged by its own superclass.

A lambda is judged by its own body, so a call of `interrupt` outside the lambda does not cover a `catch` inside it. A call named `interrupt` in another method does not cover this one.

The rule is for Java only. The other languages that proctor reads are left out for these reasons:

- **C#** has `Thread.Interrupt`, and a `catch` of `ThreadInterruptedException` can swallow it the same way. No source backs a rule there yet, so C# is a candidate for a later language edition of this rule. C# code mostly stops work with a cancellation token.
- **TypeScript** (and TSX) has no thread interrupt, so the problem does not exist there.
- **Rust** has no thread interrupt, so the problem does not exist there.

## Why it matters

The interrupt is how the code above asks this thread to stop. Catching `InterruptedException` clears the flag, so unless the `catch` sets it again, nobody above can see the request. The thread goes on working after it was told to stop, and a shutdown waits for it.

*Java Concurrency in Practice*, 5.4 and 7.1.3: "General-purpose task and library code should never swallow interruption requests." The book's fix: "you must catch InterruptedException and restore the interrupted status by calling interrupt on the current thread, so that code higher up the call stack can see that an interrupt was issued".

The book allows one case: "The only situation in which it is acceptable to swallow an interrupt is when you are extending Thread and therefore control all the code higher up on the call stack." So a class that extends `Thread` is not flagged. The book's noncancelable task keeps a flag and restores the interrupt in a `finally`, which the search of the whole method accepts.

## False alarms and what to do

- **A `Runnable` or a loop that implements the interruption policy of its thread** without extending `Thread`. Only code that implements the policy of a thread may swallow an interruption request. Answer: restore the interrupt anyway. It costs one line, and it is right on any thread.
- **A `catch` that stores the exception and rethrows it later.** The body has no `throw`, so the rule flags it. Answer: restore the interrupt too, or an `allow` that says where the rethrow is.

## What it misses, by design

- **A `catch (Exception e)`** that takes an `InterruptedException` with everything else. That is the question of `no-catch-all`.
- **A call named `interrupt` on another thread**, which counts as a restore. The rule sees names, not receivers.

## Bad

```java
class Worker {
    void pause() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            log.warn("interrupted");
        }
    }
}
```

## Good

```java
class Worker {
    void pause() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }
}
```

## The fix

Call `Thread.currentThread().interrupt()` in the `catch`, or rethrow.
