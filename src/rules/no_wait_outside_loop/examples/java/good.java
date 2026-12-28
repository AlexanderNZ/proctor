// Code that C2 no-wait-outside-loop must leave alone. This file is test data: it is not
// compiled.

import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.CyclicBarrier;
import java.util.concurrent.locks.Condition;

class Good {
    private final Object lock = new Object();
    private final CountDownLatch latch = new CountDownLatch(1);
    private final CyclicBarrier barrier = new CyclicBarrier(2);
    private final Condition condition = null;
    private boolean ready;
    private int wait;

    synchronized void waitInAWhileLoop() throws InterruptedException {
        while (!ready) {
            wait();
        }
    }

    void waitInAWhileLoopWithAReceiver() throws InterruptedException {
        synchronized (lock) {
            while (!ready) {
                lock.wait();
            }
        }
    }

    void waitWithATimeoutInALoop(long millis) throws InterruptedException {
        synchronized (lock) {
            while (!ready) {
                lock.wait(millis);
            }
        }
    }

    void waitWithNanosInALoop(long millis, int nanos) throws InterruptedException {
        synchronized (lock) {
            while (!ready) {
                this.lock.wait(millis, nanos);
            }
        }
    }

    synchronized void waitInADoWhileLoop() throws InterruptedException {
        do {
            wait();
        } while (!ready);
    }

    synchronized void waitInAForLoop() throws InterruptedException {
        for (int attempt = 0; attempt < 3 && !ready; attempt++) {
            wait(100);
        }
    }

    synchronized void waitInAnEnhancedForLoop(List<String> names) throws InterruptedException {
        for (String name : names) {
            wait();
        }
    }

    void waitDeepInsideALoop() {
        synchronized (lock) {
            while (!ready) {
                try {
                    if (!ready) {
                        lock.wait();
                    }
                } catch (InterruptedException e) {
                    Thread.currentThread().interrupt();
                }
            }
        }
    }

    void waitInTheInnerLoopOfTwo() throws InterruptedException {
        synchronized (lock) {
            for (int round = 0; round < 3; round++) {
                while (!ready) {
                    lock.wait();
                }
            }
        }
    }

    // The lambda has a loop of its own.
    void waitInALambdaWithItsOwnLoop(List<Runnable> jobs) {
        jobs.add(() -> {
            synchronized (lock) {
                while (!ready) {
                    try {
                        lock.wait();
                    } catch (InterruptedException e) {
                        Thread.currentThread().interrupt();
                    }
                }
            }
        });
    }

    // The method of an anonymous class has a loop of its own.
    Thread waitInAnAnonymousClassWithItsOwnLoop() {
        return new Thread() {
            public void run() {
                synchronized (lock) {
                    while (!ready) {
                        try {
                            lock.wait();
                        } catch (InterruptedException e) {
                            return;
                        }
                    }
                }
            }
        };
    }

    void otherWaitsAndNotifies() throws Exception {
        latch.await();
        barrier.await();
        condition.await();
        synchronized (lock) {
            lock.notify();
            lock.notifyAll();
        }
    }

    // A call of `wait` with three arguments is not Object.wait.
    void aWaitOfAnotherTypeWithThreeArguments(Scheduler scheduler) {
        scheduler.wait(1, 2, 3);
    }

    // A name `wait` that is not a call.
    int theNameIsNotACall() {
        int wait = this.wait;
        return process(wait);
    }

    // A variable named wait is the receiver of a call, not the name of one.
    void aVariableNamedWaitIsTheReceiver(Runnable wait) {
        wait.run();
    }

    Runnable aMethodReference() {
        return this::toString;
    }

    // The declaration of a method named wait is not a call of it.
    void wait(Scheduler scheduler, long millis, int nanos, boolean flag) {
        process(millis);
    }

    // A comment that holds the words lock.wait(); is not code.
    String theWordsInAString() {
        return "lock.wait();";
    }
}
