// Code that C18 no-assertion-side-effects must not flag. This file is test data: it is not
// compiled.

class Queue {
    private int size;
    private int[] slots;
    private Set<Integer> seen;

    void comparisonsOnly(int count) {
        assert size == count;
        assert size != count;
        assert size < count && size >= 0;
        assert size <= count || count > 1;
    }

    void withAMessage(boolean ok) {
        assert ok : "the queue is ready";
        assert size > 0 : "size " + size;
        assert size > 0 : String.valueOf(size) + "items";
    }

    void arithmeticIsNotAnUpdate(int count) {
        assert size + 1 > count - 1;
        assert -size < 0 && +size >= 0;
        assert size - -count > 0;
        assert !(size > 3);
        assert slots[size] == count;
    }

    void theWorkOnItsOwnLine() {
        int count = size++;
        assert count >= 0;
        size = count();
        assert size > 0 : size;
    }

    void anAssignmentInALambdaDoesWorkWhenItIsCalled() {
        assert run(() -> size++) > 0;
        assert run(() -> size = 1) > 0;
        assert run(() -> {
            size++;
            return size;
        }) > 0;
        assert items.stream().allMatch(item -> (size += item) > 0);
        assert items.stream().allMatch(item -> { int copy = item; copy++; return copy > 0; });
    }

    void anIncrementInAnAnonymousClassDoesWorkWhenItIsCalled() {
        assert new Task() {
            public int get() {
                size++;
                return 1;
            }
        }.get() > 0;
    }

    void aCallThatChangesStateIsNotReadBecauseItsNameDoesNotSayIt(int id) {
        assert seen.add(id);
        assert iterator.next() != null;
        assert queue.poll() != null : queue.size();
    }

    void aLibraryAssertionIsACallAndNotAnAssertStatement(int expected) {
        assertEquals(size++, expected);
        Assertions.assertTrue((size = 1) > 0);
        Objects.requireNonNull(last = "x");
    }

    void theSameWordsInACommentOrAString() {
        // assert size++ > 0;
        String text = "assert (size = 1) > 0";
        /* assert --size == 0; */
        run(text);
    }

    void aDeclarationIsNotAnAssignment() {
        assert items.stream().allMatch(item -> { int copy = item; return copy > 0; });
    }

    void noAssertionAtAll() {
        size++;
        size = 3;
        slots[0] += 1;
    }
}
