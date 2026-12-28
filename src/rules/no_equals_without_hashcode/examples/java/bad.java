// Code that C6 no-equals-without-hashcode must catch. Each line that it must flag
// ends with the expect marker. This file is test data: it is not compiled.

import java.util.Objects;

// The plain case: `equals` and no `hashCode`.
class Order {
    private final String id;

    Order(String id) {
        this.id = id;
    }

    @Override
    public boolean equals(Object other) { // proctor: expect
        return other instanceof Order o && Objects.equals(id, o.id);
    }
}

// A record that writes its own `equals`: its generated `hashCode` still uses every
// component, so the pair does not match.
record Money(long cents, String currency) {
    @Override
    public boolean equals(Object other) { // proctor: expect
        return other instanceof Money m && m.cents == cents;
    }
}

// A `final` parameter is the same parameter.
class Invoice {
    private final int number;

    Invoice(int number) {
        this.number = number;
    }

    @Override
    public boolean equals(final Object other) { // proctor: expect
        return other instanceof Invoice i && i.number == number;
    }
}

// The full name of `Object`.
class Receipt {
    private final int number;

    Receipt(int number) {
        this.number = number;
    }

    public boolean equals(java.lang.Object other) { // proctor: expect
        return other instanceof Receipt r && r.number == number;
    }
}

// An annotation on the parameter.
class Parcel {
    private final int weight;

    Parcel(int weight) {
        this.weight = weight;
    }

    public boolean equals(@Nullable Object other) { // proctor: expect
        return other instanceof Parcel p && p.weight == weight;
    }
}

// A `hashCode` that takes a parameter is an overload, not the `hashCode` of `Object`.
class Seeded {
    private final int value;

    Seeded(int value) {
        this.value = value;
    }

    public boolean equals(Object other) { // proctor: expect
        return other instanceof Seeded s && s.value == value;
    }

    public int hashCode(int seed) {
        return seed * 31 + value;
    }
}

// A name that differs in case is another method.
class Shouting {
    private final int value;

    Shouting(int value) {
        this.value = value;
    }

    public boolean equals(Object other) { // proctor: expect
        return other instanceof Shouting s && s.value == value;
    }

    public int hashcode() {
        return value;
    }
}

// A generic class.
class Box<T> {
    private final T content;

    Box(T content) {
        this.content = content;
    }

    @Override
    public boolean equals(Object other) { // proctor: expect
        return other instanceof Box<?> b && Objects.equals(content, b.content);
    }
}

// A nested class is judged by its own body: the `hashCode` of the outer class does not
// help the inner class.
class Outer {
    @Override
    public int hashCode() {
        return 1;
    }

    static class Inner {
        @Override
        public boolean equals(Object other) { // proctor: expect
            return other instanceof Inner;
        }
    }
}

// And the other way round: the `hashCode` of the inner class does not help the outer class.
class Holder {
    @Override
    public boolean equals(Object other) { // proctor: expect
        return other instanceof Holder;
    }

    static class Key {
        @Override
        public int hashCode() {
            return 1;
        }
    }
}

// A throwing `equals` still has a body.
class Strict {
    @Override
    public boolean equals(Object other) throws IllegalStateException { // proctor: expect
        throw new IllegalStateException("not comparable");
    }
}

// An abstract class: its concrete `equals` has a body, and it has no `hashCode`.
abstract class Shape {
    @Override
    public boolean equals(Object other) { // proctor: expect
        return other instanceof Shape;
    }

    abstract double area();
}

// A static nested record.
class Registry {
    record Entry(String name, int rank) {
        @Override
        public boolean equals(Object other) { // proctor: expect
            return other instanceof Entry e && e.name.equals(name);
        }
    }
}
