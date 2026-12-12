// Code that R7a no-endless-loop must leave alone. This file is test data: it is not compiled.
//
// `while (it.hasNext())` and `while (!done)` can run forever too, but a pattern cannot tell: the
// rule misses them by design. They are here so that a change that starts to flag them is noticed.

import java.util.Iterator;
import java.util.List;

class Good {
    void aBoundedFor() {
        for (int attempt = 0; attempt < MAX_ATTEMPTS; attempt++) {
            tryOnce(attempt);
        }
    }

    void aForWithOnlyACondition(int n) {
        int i = 0;
        for (; i < n;) {
            i++;
        }
    }

    void aForWithOnlyAnInitializerAndACondition(int n) {
        for (int i = 0; i < n;) {
            i++;
        }
    }

    void aForWithAConditionAndAnUpdate(int n) {
        int i = 0;
        for (; i < n; i++) {
            poll();
        }
    }

    void aForEach(List<String> items) {
        for (String item : items) {
            handle(item);
        }
    }

    void whileNotDone(boolean done) {
        while (!done) {
            done = poll();
        }
    }

    void whileTheIteratorHasMore(Iterator<String> it) {
        while (it.hasNext()) {
            handle(it.next());
        }
    }

    void whileADeadline(Instant deadline) {
        while (Instant.now().isBefore(deadline)) {
            poll();
        }
    }

    void whileAFlagThatIsNamedTrue(boolean isTrue) {
        while (isTrue) {
            poll();
        }
    }

    void whileTrueAndSomethingElse(boolean other) {
        while (true && other) {
            poll();
        }
    }

    void whileNotFalse() {
        while (!false) {
            poll();
        }
    }

    void doWhileACondition(int n) {
        int i = 0;
        do {
            i++;
        } while (i < n);
    }

    void doWhileNotDone(boolean done) {
        do {
            done = poll();
        } while (!done);
    }

    void aLoopWordInTextAndComments() {
        // while (true) { } and for (;;) { } in a comment are not loops.
        String text = "while (true) { } for (;;) { }";
    }
}
