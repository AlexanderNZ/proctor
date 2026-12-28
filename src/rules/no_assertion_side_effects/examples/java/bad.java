// Code that C18 no-assertion-side-effects must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

class Queue {
    private int size;
    private int[] slots;
    private String last;

    void assignmentInTheCondition() {
        assert (size = count()) > 0; // proctor: expect
    }

    void assignmentToAField() {
        assert (this.size = count()) > 0; // proctor: expect
    }

    void assignmentToAnArrayElement(int index) {
        assert (slots[index] = 1) > 0; // proctor: expect
    }

    void addAssignment(int added) {
        assert (size += added) > 0; // proctor: expect
    }

    void subtractAssignment(int removed) {
        assert (size -= removed) >= 0; // proctor: expect
    }

    void multiplyAssignment() {
        assert (size *= 2) > 0; // proctor: expect
    }

    void divideAssignment() {
        assert (size /= 2) > 0; // proctor: expect
    }

    void remainderAssignment() {
        assert (size %= 8) > 0; // proctor: expect
    }

    void shiftAssignment() {
        assert (size <<= 1) > 0; // proctor: expect
    }

    void orAssignment() {
        assert (size |= 1) > 0; // proctor: expect
    }

    void postfixIncrement(int expected) {
        assert size++ == expected; // proctor: expect
    }

    void prefixIncrement(int expected) {
        assert ++size == expected; // proctor: expect
    }

    void postfixDecrement(int expected) {
        assert size-- == expected; // proctor: expect
    }

    void prefixDecrement(int expected) {
        assert --size == expected; // proctor: expect
    }

    void assignmentInTheMessage(boolean ok) {
        assert ok : last = "no"; // proctor: expect
    }

    void incrementInTheMessage(boolean ok) {
        assert ok : size++; // proctor: expect
    }

    void incrementInACallArgument() {
        assert check(size++); // proctor: expect
    }

    void incrementInAnAndChain(boolean ready) {
        assert ready && size++ > 0 && size < 100; // proctor: expect
    }

    void incrementUnderANot() {
        assert !(size++ > 3); // proctor: expect
    }

    void incrementInAConditional(boolean ready) {
        assert ready ? size++ > 0 : size > 0; // proctor: expect
    }

    void incrementInsideBrackets() {
        assert (((size++))) > 0; // proctor: expect
    }

    void twoSideEffectsGiveOneFinding() {
        assert (size = count()) > size++; // proctor: expect
    }

    void anAssertionThatSpansLines() {
        assert (size = count()) // proctor: expect
                > 0 : "size";
    }

    void aLambdaThatDoesWorkAndAnAssignmentOutsideIt() {
        assert run(() -> size++) && (size = 1) > 0; // proctor: expect
    }

    void anAnonymousClassThatDoesWorkAndAnIncrementOutsideIt() {
        assert new Task() { // proctor: expect
            public int get() {
                size++;
                return 1;
            }
        }.get() > size++;
    }

    void anAssertionInsideALambda() {
        run(() -> {
            assert size++ > 0; // proctor: expect
            return 1;
        });
    }

    void anAssertionInAnAnonymousClass() {
        new Task() {
            public int get() {
                assert (size = 1) > 0; // proctor: expect
                return size;
            }
        };
    }

    static int total;

    static {
        assert total++ == 0; // proctor: expect
    }

    Queue() {
        assert (size = 0) == 0; // proctor: expect
    }
}
