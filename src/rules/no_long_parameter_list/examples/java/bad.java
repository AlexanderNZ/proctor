// X1 `no-long-parameter-list`: each kind of declaration that the rule counts, with eight
// parameters, one past the default of seven. The finding starts at the name.

import java.time.LocalDate;
import java.util.function.Function;

class Hotel {
    // A constructor: the finding starts at the class's name.
    Hotel(String name, int rooms, int floors, String city, String street, int stars, boolean open, String phone) { // proctor: expect
    }

    // A method.
    Booking book(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean breakfast, String note) { // proctor: expect
        return null;
    }

    // A method whose eighth parameter is varargs: varargs is one.
    void notify(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean sms, String... lines) { // proctor: expect
    }

    // A method whose list runs over many lines: the finding is on the line of its name.
    public static Money quote( // proctor: expect
            String guest,
            int room,
            LocalDate from,
            LocalDate to,
            int adults,
            int children,
            boolean breakfast,
            String note) {
        return null;
    }

    // A lambda that is the value of a field, with untyped parameters.
    Octa<Integer> sum = (a, b, c, d, e, f, g, h) -> a + h; // proctor: expect

    void run() {
        // A lambda that is the value of a variable, with typed parameters.
        Octa<Integer> typed = (int a, int b, int c, int d, int e, int f, int g, int h) -> a + h; // proctor: expect
    }
}

abstract class Desk {
    // An abstract method.
    abstract void checkIn(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean breakfast, String note); // proctor: expect
}

interface Rooms {
    // An interface's method.
    Booking hold(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean breakfast, String note); // proctor: expect

    // An interface's default method.
    default void release(String guest, int room, LocalDate from, LocalDate to, int adults, int children, boolean paid, String note) { // proctor: expect
    }
}

enum Season {
    SUMMER;

    // A method of an enum.
    int price(int room, int nights, int adults, int children, int pets, int extras, int discount, int tax) { // proctor: expect
        return 0;
    }
}
