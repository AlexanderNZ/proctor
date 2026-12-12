// Code that F7 no-sleep-to-wait must leave alone. This file is test data: it is
// not compiled.

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.TimeUnit;

class Good {
    void schedulesWorkInsteadOfWaiting(ScheduledExecutorService scheduler, Runnable task) {
        scheduler.schedule(task, 5, TimeUnit.SECONDS);
    }

    boolean waitsForTheSignalWithALimit(CountDownLatch ready) throws InterruptedException {
        return ready.await(5, TimeUnit.SECONDS);
    }

    long convertsATimeUnit() {
        return TimeUnit.SECONDS.toMillis(2);
    }

    void waitsForAThreadToFinish(Thread worker) throws InterruptedException {
        worker.join();
    }

    void aMethodThatIsNamedSleep(RateLimiter limiter) {
        limiter.sleep();
    }

    String mentionsAPauseInText() {
        // Thread.sleep(1000) is only a comment here.
        return "Thread.sleep(1000) is only text here";
    }
}
