// Code that F7 no-sleep-to-wait must flag. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.

import java.util.concurrent.TimeUnit;

class Bad {
    void waitsForTheServer() throws InterruptedException {
        Thread.sleep(2000); // proctor: expect
    }

    void waitsWithATimeUnit() throws InterruptedException {
        TimeUnit.SECONDS.sleep(2); // proctor: expect
    }

    void waitsWithAnotherTimeUnit() throws InterruptedException {
        TimeUnit.MILLISECONDS.sleep(250); // proctor: expect
    }

    void pollsUntilTheServerIsUp() throws InterruptedException {
        while (!serverIsUp()) {
            Thread.sleep(100); // proctor: expect
        }
    }

    void startsOnTheFirstLineOfALongCall() throws InterruptedException {
        Thread.sleep( // proctor: expect
            2000);
    }

    @Test
    void aTestWaitsForTheServerToStart() throws InterruptedException {
        startServer();
        Thread.sleep(3000); // proctor: expect
        assertTrue(serverIsUp());
    }
}
