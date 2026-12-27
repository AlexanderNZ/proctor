// X1 `no-long-parameter-list`: near misses. Each declaration here takes at most seven
// parameters by the rule's count, or is one that the rule does not count.

import java.time.LocalDate;
import java.util.List;

class Hotel extends Building implements Rooms {
    // Seven parameters: the default threshold passes.
    Booking book(String guest, int room, LocalDate from, LocalDate to, int adults, int children, String note) {
        return null;
    }

    // Seven and a receiver parameter: `Hotel this` is not a parameter.
    void hold(Hotel this, String guest, int room, LocalDate from, LocalDate to, int adults, int children, String note) {
    }

    // Varargs as the seventh: varargs is one.
    void notify(String guest, int room, LocalDate from, LocalDate to, int adults, boolean sms, String... lines) {
    }

    // A method marked `@Override` with nine: the base type fixed the list.
    @Override
    public void release(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean paid, String note, int tip) {
    }

    // `@Override` after another annotation, and written with its package.
    @Deprecated
    @java.lang.Override
    public void close(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean paid, String note, int tip) {
    }

    // A `native` method with nine: it describes a function written elsewhere.
    private native void lock(int a, int b, int c, int d, int e, int f, int g, int h, int i);

    void run(List<Integer> items) {
        // A lambda with eight passed as an argument: the method it is passed to fixed its list.
        apply((a, b, c, d, e, f, g, h) -> a + h);

        // A lambda with seven in a variable.
        Septa<Integer> seven = (a, b, c, d, e, f, g) -> a + g;

        // A lambda with one bare name in a variable.
        Function<Integer, Integer> twice = x -> x * 2;
    }
}

// A record of ten components: a record is data, and it is the fix.
record Stay(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean breakfast, String note, int tip, int floor) {
}
