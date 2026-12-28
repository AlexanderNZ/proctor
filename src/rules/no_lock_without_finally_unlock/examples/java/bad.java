// Code that C5 no-lock-without-finally-unlock must catch. Each line that it must flag
// ends with the expect marker. This file is test data: it is not compiled.

import java.util.concurrent.locks.Lock;
import java.util.concurrent.locks.ReentrantLock;

class Bad {
    private final Lock lock = new ReentrantLock();
    private final Lock other = new ReentrantLock();
    private int count;

    // The lock is released, but no `try` guards the code between.
    void noTry() {
        lock.lock(); // proctor: expect
        count++;
        lock.unlock();
    }

    // `lockInterruptibly` is the same trap.
    void interruptibly() throws InterruptedException {
        lock.lockInterruptibly(); // proctor: expect
        count++;
        lock.unlock();
    }

    // The `unlock` is in the body of the `try`, not in a `finally`.
    void unlockInTheBody() {
        lock.lock(); // proctor: expect
        try {
            count++;
            lock.unlock();
        } catch (RuntimeException e) {
            log(e);
        }
    }

    // A `finally` that does not unlock.
    void finallyWithoutUnlock() {
        lock.lock(); // proctor: expect
        try {
            count++;
        } finally {
            cleanup();
        }
    }

    // A comment before a `try` that has no `finally`.
    void commentThenTryWithoutFinally() {
        lock.lock(); // proctor: expect
        // From here on, the lock is held.
        try {
            count++;
        } catch (RuntimeException e) {
            log(e);
        }
        lock.unlock();
    }

    // The `finally` unlocks another lock: the receiver must be the same. A binding of the
    // receiver that came too late would take `other` from the `finally` and miss this.
    void wrongReceiver() {
        lock.lock(); // proctor: expect
        try {
            count++;
        } finally {
            other.unlock();
        }
    }

    // The same, with the two statements in the other order.
    void wrongReceiverTheOtherWay() {
        other.lock(); // proctor: expect
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // The next statement is not the `try`: code between can throw.
    void workBeforeTheTry() {
        lock.lock(); // proctor: expect
        count++;
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // A comment does not make the next statement a `try`.
    void commentThenWork() {
        lock.lock(); // proctor: expect
        // A comment.
        count++;
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // The last statement of a block: there is no `try` after it.
    void lastStatement() {
        lock.lock(); // proctor: expect
    }

    // The receiver is written two ways: `this.lock` and `lock` are two names to the rule.
    void receiverWrittenTwoWays() {
        this.lock.lock(); // proctor: expect
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // A `lock()` inside a `try` whose `finally` unlocks another lock.
    void insideATryThatUnlocksAnotherLock() {
        try {
            lock.lock(); // proctor: expect
            count++;
        } finally {
            other.unlock();
        }
    }

    // A `lock()` inside a `try` that has no `finally`.
    void insideATryWithoutFinally() {
        try {
            lock.lock(); // proctor: expect
            count++;
            lock.unlock();
        } catch (RuntimeException e) {
            log(e);
        }
    }

    // A `lock()` in the `catch` of a `try` whose `finally` unlocks: the `finally` runs
    // whether or not this `catch` took the lock, but a `catch` is not the body.
    void inTheCatch() {
        try {
            count++;
        } catch (RuntimeException e) {
            lock.lock(); // proctor: expect
            count--;
            lock.unlock();
        } finally {
            lock.unlock();
        }
    }

    // A `lock()` in the `finally` of a `try` that unlocks: the same.
    void inTheFinally() {
        try {
            count++;
        } finally {
            lock.lock(); // proctor: expect
            count--;
            lock.unlock();
        }
    }

    // A `lock()` as the body of an `if`, with no braces.
    void inAnIf(boolean ready) {
        if (ready)
            lock.lock(); // proctor: expect
        count++;
        lock.unlock();
    }

    // A lock in a lambda: the `try` outside it does not guard the lambda.
    void inALambda() {
        try {
            Runnable job = () -> {
                lock.lock(); // proctor: expect
                count++;
                lock.unlock();
            };
            job.run();
        } finally {
            lock.unlock();
        }
    }

    // A receiver that is a call.
    void callReceiver() {
        locks.get(count).lock(); // proctor: expect
        count++;
        locks.get(count).unlock();
    }

    // A `try` with resources and no `finally`.
    void resourcesWithoutFinally() throws Exception {
        lock.lock(); // proctor: expect
        try (AutoCloseable scope = open()) {
            count++;
        }
        lock.unlock();
    }
}
