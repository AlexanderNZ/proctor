// Code that C2 no-wait-outside-loop must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

import java.util.List;

class Bad {
    private final Object lock = new Object();
    private boolean ready;

    synchronized void waitWithNoReceiver() throws InterruptedException {
        wait(); // proctor: expect
    }

    synchronized void waitWithATimeout(long millis) throws InterruptedException {
        wait(millis); // proctor: expect
    }

    synchronized void waitWithATimeoutAndNanos(long millis, int nanos) throws InterruptedException {
        wait(millis, nanos); // proctor: expect
    }

    synchronized void waitOnThis() throws InterruptedException {
        this.wait(); // proctor: expect
    }

    void waitOnAField() throws InterruptedException {
        synchronized (lock) {
            lock.wait(); // proctor: expect
        }
    }

    void waitOnAFieldWithATimeout() throws InterruptedException {
        synchronized (lock) {
            this.lock.wait(250); // proctor: expect
        }
    }

    void waitInAnIf() throws InterruptedException {
        synchronized (lock) {
            if (!ready) {
                lock.wait(); // proctor: expect
            }
        }
    }

    void waitInATry() {
        synchronized (lock) {
            try {
                lock.wait(); // proctor: expect
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        }
    }

    void waitAfterALoopHasEnded() throws InterruptedException {
        synchronized (lock) {
            while (!ready) {
                poll();
            }
            lock.wait(); // proctor: expect
        }
    }

    void waitBeforeALoopStarts() throws InterruptedException {
        synchronized (lock) {
            lock.wait(); // proctor: expect
            while (!ready) {
                poll();
            }
        }
    }

    // The loop is outside the lambda, so the lambda needs a loop of its own.
    void waitInALambdaInALoop(List<Runnable> jobs) {
        while (!ready) {
            jobs.add(() -> {
                synchronized (lock) {
                    try {
                        lock.wait(); // proctor: expect
                    } catch (InterruptedException e) {
                        Thread.currentThread().interrupt();
                    }
                }
            });
        }
    }

    // The same for a lambda with an expression body.
    void waitInAnExpressionLambdaInALoop(List<Callable> jobs) {
        for (int i = 0; i < 3; i++) {
            jobs.add(() -> lock.wait()); // proctor: expect
        }
    }

    // A loop around a class does not cover the methods of the class.
    void waitInAnAnonymousClassInALoop(List<Thread> threads) {
        while (!ready) {
            threads.add(new Thread() {
                public void run() {
                    synchronized (lock) {
                        try {
                            lock.wait(); // proctor: expect
                        } catch (InterruptedException e) {
                            return;
                        }
                    }
                }
            });
        }
    }

    // A loop around a method does not cover its body: a method of a local class.
    void waitInALocalClassInALoop() {
        for (Object item : items()) {
            class Waiter {
                void await() throws InterruptedException {
                    synchronized (item) {
                        item.wait(); // proctor: expect
                    }
                }
            }
        }
    }

    Bad() throws InterruptedException {
        synchronized (lock) {
            lock.wait(); // proctor: expect
        }
    }

    static {
        try {
            Bad.class.wait(); // proctor: expect
        } catch (Exception e) {
            // The class initializer has no loop.
        }
    }

    void waitInTheElseOfALoopsIf() throws InterruptedException {
        synchronized (lock) {
            if (ready) {
                while (!ready) {
                    poll();
                }
            } else {
                lock.wait(); // proctor: expect
            }
        }
    }

    // An instance initializer of an anonymous class runs once for each object, and the loop
    // around the class does not cover it.
    void waitInAnInitializerInALoop(List<Object> items) {
        while (!ready) {
            items.add(new Object() {
                {
                    lock.wait(10); // proctor: expect
                }
            });
        }
    }

    // An enum body is not a class body: the stop is at its method and its constructor.
    void waitInALocalEnumInALoop() {
        for (Object item : items()) {
            enum Gate {
                OPEN;

                Gate() {
                    synchronized (this) {
                        this.wait(1); // proctor: expect
                    }
                }

                void pass() throws InterruptedException {
                    synchronized (this) {
                        this.wait(); // proctor: expect
                    }
                }
            }
        }
    }
}
