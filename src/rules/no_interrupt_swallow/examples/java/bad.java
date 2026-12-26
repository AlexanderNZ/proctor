// Code that C4 no-interrupt-swallow must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

import java.util.concurrent.ExecutionException;
import java.util.logging.Logger;

class Bad {
    private static final Logger LOG = Logger.getLogger("bad");

    // An empty `catch`. R1 flags it too.
    void empty() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
        }
    }

    // A `catch` that only logs. R1 flags it too.
    void onlyLogs() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            LOG.warning("interrupted");
        }
    }

    // A `catch` that does something, and still loses the interrupt.
    boolean returnsFalse() {
        try {
            Thread.sleep(10);
            return true;
        } catch (InterruptedException e) { // proctor: expect
            return false;
        }
    }

    // A multi-catch.
    void multiCatch(Future<String> future) {
        try {
            future.get();
        } catch (ExecutionException | InterruptedException e) { // proctor: expect
            LOG.warning("failed");
        }
    }

    // The full name of the type.
    void fullName() {
        try {
            Thread.sleep(10);
        } catch (java.lang.InterruptedException e) { // proctor: expect
            cleanup();
        }
    }

    // A `final` parameter.
    void finalParameter() {
        try {
            Thread.sleep(10);
        } catch (final InterruptedException e) { // proctor: expect
            cleanup();
        }
    }

    // `Thread.interrupted()` clears the flag. It does not set it.
    void interruptedClearsTheFlag() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            Thread.interrupted();
        }
    }

    // The restore is in another method. A method is judged by its own body.
    void restoreIsInAnotherMethod() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }

    void restore() {
        Thread.currentThread().interrupt();
    }

    // A constructor with no restore.
    Bad() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }

    // A lambda is judged by its own body: the restore is outside it.
    void lambdaWithTheRestoreOutside() {
        Runnable task = () -> {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) { // proctor: expect
                cleanup();
            }
        };
        task.run();
        Thread.currentThread().interrupt();
    }

    // An initializer block has no method to hold a restore.
    static {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }

    // A nested `catch`: the outer one throws, and the inner one does not.
    void innerCatchInsideAnOuterThrow() {
        try {
            work();
        } catch (IllegalStateException outer) {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) { // proctor: expect
                cleanup();
            }
            throw outer;
        }
    }
}

// A class that extends something other than `Thread`.
class Worker extends Base {
    void run() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }
}

// A class that implements `Runnable` implements no interruption policy of its own.
class Task implements Runnable {
    public void run() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }
}

// A nested class inside a class that extends `Thread` is not a `Thread`: the nearest class
// decides.
class Pool extends Thread {
    class Job implements Runnable {
        public void run() {
            try {
                Thread.sleep(10);
            } catch (InterruptedException e) { // proctor: expect
                cleanup();
            }
        }
    }

    void submit() {
        Runnable inline = new Runnable() {
            public void run() {
                try {
                    Thread.sleep(10);
                } catch (InterruptedException e) { // proctor: expect
                    cleanup();
                }
            }
        };
        inline.run();
    }
}

// A class whose name only ends in `Thread`.
class BackgroundThread extends NotAThread {
    void run() {
        try {
            Thread.sleep(10);
        } catch (InterruptedException e) { // proctor: expect
            cleanup();
        }
    }
}

// An anonymous class that is not a `Thread`.
class Starter {
    void start() {
        new Thread(new Runnable() {
            public void run() {
                try {
                    Thread.sleep(10);
                } catch (InterruptedException e) { // proctor: expect
                    cleanup();
                }
            }
        }).start();
    }
}

// An initializer block of an anonymous class is not part of the method around it: the restore
// in `anonymousInitializer` does not cover it.
class Holder {
    void anonymousInitializer() {
        Thread.currentThread().interrupt();
        Object holder = new Object() {
            {
                try {
                    queue.take();
                } catch (InterruptedException e) { // proctor: expect
                    cleanup();
                }
            }
        };
    }
}
