// Code that C4 no-interrupt-swallow must leave alone. This file is test data: it is not
// compiled.

import java.util.concurrent.ExecutionException;
import java.util.concurrent.locks.Lock;

class Good {
    private boolean interrupted;

    // The restore, in the `catch`.
    void restores() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    // The restore, with a return after it.
    boolean restoresAndReturns() {
        try {
            Thread.sleep(10);
            return true;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }

    // A rethrow.
    void rethrows() throws InterruptedException {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            throw e;
        }
    }

    // A wrap, with a `throw`.
    void wraps() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            throw new IllegalStateException("stopped", e);
        }
    }

    // A `throw` in a branch of the `catch`, and no restore in the method: the `throw` is the
    // only reason this is not a finding.
    void throwsInABranch(boolean strict) {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            if (strict) {
                throw new IllegalStateException(e);
            }
        }
    }

    // A multi-catch with a restore.
    void multiCatch(Future<String> future) {
        try {
            future.get();
        } catch (ExecutionException | InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    // The full name of the type, with a restore.
    void fullName() {
        try {
            Thread.sleep(10);
        } catch (java.lang.InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    // The book's noncancelable task: keep a flag, and restore the interrupt in a `finally`
    // that follows.
    String noncancelable(BlockingQueue<String> queue) {
        boolean interrupted = false;
        try {
            while (true) {
                try {
                    return queue.take();
                } catch (InterruptedException e) {
                    interrupted = true;
                }
            }
        } finally {
            if (interrupted) {
                Thread.currentThread().interrupt();
            }
        }
    }

    // A call named `interrupt` on another thread counts as a restore: the rule sees names.
    void interruptsAWorker(Thread worker) {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            worker.interrupt();
        }
    }

    // A lambda that restores the interrupt itself.
    void lambdaWithItsOwnRestore() {
        Runnable task = () -> {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        };
        task.run();
    }

    // A constructor that restores.
    Good() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    // Other exceptions are not this rule's subject, also when the name looks alike.
    void otherTypes() {
        try {
            work();
        } catch (IllegalStateException e) {
            cleanup();
        }
        try {
            work();
        } catch (MyInterruptedException e) {
            cleanup();
        }
        try {
            work();
        } catch (InterruptedExceptionHandler e) {
            cleanup();
        }
    }

    // Code that does not catch the exception at all.
    void declaresIt() throws InterruptedException {
        Thread.sleep(10);
    }
}

// The book's one exception: a class that extends `Thread` controls all the code above it on
// the stack.
class Poller extends Thread {
    public void run() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            cleanup();
        }
    }

    // A lambda in the class belongs to the same class.
    void schedule() {
        Runnable task = () -> {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) {
                cleanup();
            }
        };
        task.run();
    }
}

// The same, with the full name of the superclass.
class Reader extends java.lang.Thread {
    public void run() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) {
            cleanup();
        }
    }
}

// An anonymous class that extends `Thread`.
class Starter {
    void start() {
        new Thread() {
            public void run() {
                try {
                    Thread.sleep(10);
                } catch (InterruptedException e) {
                    cleanup();
                }
            }
        }.start();
    }
}

// A `catch` of another type in a method of a class that does not extend `Thread`.
class Plain {
    void run() {
        try {
            work();
        } catch (RuntimeException e) {
            cleanup();
        }
    }
}

// An initializer block of an anonymous class, in a method that does not restore the interrupt,
// but whose block throws.
class Gate {
    void anonymousInitializer() {
        Object holder = new Object() {
            {
                try {
                    queue.take();
                } catch (InterruptedException e) {
                    throw new IllegalStateException(e);
                }
            }
        };
    }
}
