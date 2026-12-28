// Code that C5 no-lock-without-finally-unlock must leave alone. This file is test data: it
// is not compiled. It imports from java.util.concurrent.locks, so the rule reads it.

import java.util.concurrent.locks.Lock;
import java.util.concurrent.locks.ReentrantLock;

class Good {
    private final Lock lock = new ReentrantLock();
    private final Lock other = new ReentrantLock();
    private int count;

    // The idiom of the book.
    void idiom() {
        lock.lock();
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // `lockInterruptibly` with the same idiom.
    void interruptibly() throws InterruptedException {
        lock.lockInterruptibly();
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // A line comment between `lock()` and the `try`.
    void lineCommentBetween() {
        lock.lock();
        // From here on, the lock is held.
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // Block comments and several comments between `lock()` and the `try`.
    void severalCommentsBetween() {
        lock.lock();
        /* The lock is held. */
        // Release it in the `finally`.
        /** Another comment. */
        try {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // A `catch` before the `finally`.
    void catchAndFinally() {
        lock.lock();
        try {
            count++;
        } catch (RuntimeException e) {
            log(e);
        } finally {
            lock.unlock();
        }
    }

    // The `unlock` is not the only statement of the `finally`.
    void finallyWithMore() {
        lock.lock();
        try {
            count++;
        } finally {
            cleanup();
            lock.unlock();
        }
    }

    // The `unlock` is in a branch of the `finally`.
    void unlockInABranch(boolean held) {
        lock.lock();
        try {
            count++;
        } finally {
            if (held) {
                lock.unlock();
            }
        }
    }

    // The `lock()` inside the `try` it guards. The lock is released on every path.
    void lockInsideTheTry() {
        try {
            lock.lock();
            count++;
        } finally {
            lock.unlock();
        }
    }

    // The `lock()` deeper in the body of the `try`.
    void lockInABranchOfTheTry(boolean ready) {
        try {
            if (ready) {
                lock.lock();
            }
            count++;
        } finally {
            lock.unlock();
        }
    }

    // A `try` with resources and a `finally`.
    void resourcesAndFinally() throws Exception {
        lock.lock();
        try (AutoCloseable scope = open()) {
            count++;
        } finally {
            lock.unlock();
        }
    }

    // The `lock()` inside the body of a `try` with resources and a `finally`.
    void lockInsideResources() throws Exception {
        try (AutoCloseable scope = open()) {
            lock.lock();
            count++;
        } finally {
            lock.unlock();
        }
    }

    // Two locks, each with its own idiom.
    void twoLocks() {
        lock.lock();
        try {
            other.lock();
            try {
                count++;
            } finally {
                other.unlock();
            }
        } finally {
            lock.unlock();
        }
    }

    // The receiver written the same way in both places.
    void thisLock() {
        this.lock.lock();
        try {
            count++;
        } finally {
            this.lock.unlock();
        }
    }

    // A receiver that is a call.
    void callReceiver() {
        locks.get(count).lock();
        try {
            count++;
        } finally {
            locks.get(count).unlock();
        }
    }

    // `tryLock` is not `lock`.
    void tryLockInAnIf() {
        if (lock.tryLock()) {
            try {
                count++;
            } finally {
                lock.unlock();
            }
        }
    }

    // A `tryLock` as a statement.
    void tryLockAsAStatement() {
        lock.tryLock();
    }

    // A `lock` that takes an argument is another method.
    void lockWithAnArgument(String reason) {
        account.lock(reason);
        count++;
    }

    // A `lock()` with no receiver is a method of this class.
    void lockWithNoReceiver() {
        lock();
        count++;
    }

    // `lock` as a value, not a call.
    void lockAsAValue() {
        Lock held = lock;
        use(held);
    }

    // A `lock()` that is not a statement.
    boolean lockAsAnExpression() {
        return account.lock();
    }

    // A lambda with the idiom inside it.
    void lambdaWithTheIdiom() {
        Runnable job = () -> {
            lock.lock();
            try {
                count++;
            } finally {
                lock.unlock();
            }
        };
        job.run();
    }

    // An anonymous class with the idiom in its method.
    void anonymousClass() {
        Runnable job = new Runnable() {
            public void run() {
                lock.lock();
                try {
                    count++;
                } finally {
                    lock.unlock();
                }
            }
        };
        job.run();
    }
}
