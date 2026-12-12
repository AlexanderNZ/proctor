// Code that R7a no-endless-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

class Bad {
    void whileTrue() {
        while (true) { // proctor: expect
            poll();
        }
    }

    void forWithNothing() {
        for (;;) { // proctor: expect
            poll();
        }
    }

    void doWhileTrue() {
        do { // proctor: expect
            poll();
        } while (true);
    }

    void aBreakIsNotALimit(Ready ready) {
        while (true) { // proctor: expect
            if (ready.isSet()) {
                break;
            }
        }
    }

    void aBreakInAForIsNotALimit(Ready ready) {
        for (;;) { // proctor: expect
            if (ready.isSet()) {
                break;
            }
        }
    }

    void aBreakInADoIsNotALimit(Ready ready) {
        do { // proctor: expect
            if (ready.isSet()) {
                break;
            }
        } while (true);
    }

    void extraSpaces() {
        while ( true ) { // proctor: expect
            poll();
        }
    }

    void aLabelledLoop() {
        outer: while (true) { // proctor: expect
            for (;;) { // proctor: expect
                break outer;
            }
        }
    }

    void aLoopInALambda() {
        Runnable worker = () -> {
            while (true) { // proctor: expect
                poll();
            }
        };
        worker.run();
    }

    void aLoopWithoutBraces() {
        while (true) poll(); // proctor: expect
    }
}
