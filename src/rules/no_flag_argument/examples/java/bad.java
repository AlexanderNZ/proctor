// Code that F2 no-flag-argument must flag. Each flagged line ends with the expect marker. The
// finding starts at the first modifier or annotation of the method, so the marker is on that line.
// This file is test data: it is not compiled.

public class Bad {
    public void save(boolean overwrite) { // proctor: expect
        if (overwrite) {
            writeOver();
        } else {
            writeNew();
        }
    }

    public void theFlagIsNegated(boolean overwrite) { // proctor: expect
        if (!overwrite) {
            writeNew();
        } else {
            writeOver();
        }
    }

    public void theFlagIsTheSecondBoolean(boolean verbose, boolean overwrite) { // proctor: expect
        if (overwrite) {
            writeOver();
        } else {
            writeNew();
        }
    }

    public void theNegatedFlagIsTheSecondBoolean(boolean verbose, boolean overwrite) { // proctor: expect
        if (!overwrite) {
            writeNew();
        } else {
            writeOver();
        }
    }

    public void theFlagFollowsOtherParameters(String path, int retries, boolean overwrite) { // proctor: expect
        if (overwrite) {
            writeOver(path, retries);
        } else {
            writeNew(path, retries);
        }
    }

    public void aLineCommentComesBeforeTheIf(boolean overwrite) { // proctor: expect
        // Two ways to save, picked by the flag.
        if (overwrite) {
            writeOver();
        } else {
            writeNew();
        }
    }

    public void aBlockCommentComesBeforeTheIf(boolean overwrite) { // proctor: expect
        /* Two ways to save, picked by the flag. */
        if (overwrite) {
            writeOver();
        } else {
            writeNew();
        }
    }

    public void theBoxedType(Boolean overwrite) { // proctor: expect
        if (overwrite) {
            writeOver();
        } else {
            writeNew();
        }
    }

    public int noBraces(boolean fast) { // proctor: expect
        if (fast) return 1; else return 2;
    }

    public static int aStaticMethod(boolean fast) { // proctor: expect
        if (fast) {
            return 1;
        } else {
            return 2;
        }
    }

    public final synchronized void moreModifiers(boolean fast) { // proctor: expect
        if (fast) {
            run();
        } else {
            walk();
        }
    }

    @Deprecated // proctor: expect
    public void anAnnotationComesFirst(boolean fast) {
        if (fast) {
            run();
        } else {
            walk();
        }
    }

    @Deprecated @SuppressWarnings("unused") public void annotationsOnOneLine(boolean fast) { // proctor: expect
        if (fast) {
            run();
        } else {
            walk();
        }
    }

    public <T> T aGenericMethod(T left, T right, boolean first) { // proctor: expect
        if (first) {
            return left;
        } else {
            return right;
        }
    }

    public void theBodyIsOnOneLine(boolean fast) { if (fast) { run(); } else { walk(); } } // proctor: expect

    // An `else if` chain has an `else`, so the flag still picks the first branch against the rest.
    public void anElseIfChain(boolean overwrite) { // proctor: expect
        if (overwrite) {
            writeOver();
        } else if (cached()) {
            writeCached();
        } else {
            writeNew();
        }
    }

    public static class Nested {
        public void inANestedClass(boolean fast) { // proctor: expect
            if (fast) {
                run();
            } else {
                walk();
            }
        }
    }
}
