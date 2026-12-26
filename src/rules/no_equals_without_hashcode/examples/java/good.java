// Code that C6 no-equals-without-hashcode must leave alone. This file is test data: it is
// not compiled.

import java.util.Objects;

// The pair.
class Order {
    private final String id;

    Order(String id) {
        this.id = id;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Order o && Objects.equals(id, o.id);
    }

    @Override
    public int hashCode() {
        return Objects.hash(id);
    }
}

// The pair, with `hashCode` first.
class Customer {
    private final String name;

    Customer(String name) {
        this.name = name;
    }

    @Override
    public int hashCode() {
        return name.hashCode();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Customer c && name.equals(c.name);
    }
}

// A record that declares neither method. It needs no pair.
record Point(int x, int y) {}

// A record with a `hashCode` that goes with its `equals`.
record Money(long cents, String currency) {
    @Override
    public boolean equals(Object other) {
        return other instanceof Money m && m.cents == cents;
    }

    @Override
    public int hashCode() {
        return Long.hashCode(cents);
    }
}

// An overload: the parameter is not `Object`, so this is not `Object.equals`.
class Quote {
    private final String id;

    Quote(String id) {
        this.id = id;
    }

    public boolean equals(Quote other) {
        return other != null && id.equals(other.id);
    }
}

// An overload with two parameters.
class Comparer {
    public boolean equals(Object left, Object right) {
        return left == right;
    }
}

// A varargs method is not `Object.equals`.
class Varargs {
    public boolean equals(Object... others) {
        return others.length == 0;
    }
}

// An array parameter is not `Object`.
class Arrays {
    public boolean equals(Object[] others) {
        return others.length == 0;
    }
}

// A parameter that is a type variable is not `Object`.
class Generic<T> {
    public boolean equals(T other) {
        return other != null;
    }
}

// A method with no parameter.
class Plain {
    public boolean equals() {
        return true;
    }
}

// An abstract `equals` has no body, so it does not define equality.
abstract class Base {
    public abstract boolean equals(Object other);
}

// An interface may declare `equals`, with no body.
interface Same {
    boolean equals(Object other);
}

// A nested class with the pair, in an outer class with neither.
class Cache {
    static class Key {
        @Override
        public boolean equals(Object other) {
            return other instanceof Key;
        }

        @Override
        public int hashCode() {
            return 1;
        }
    }
}

// A `hashCode` that is abstract is still declared in this class.
abstract class Declared {
    @Override
    public boolean equals(Object other) {
        return other instanceof Declared;
    }

    @Override
    public abstract int hashCode();
}

// An anonymous class is not read, by design: it has no class declaration of its own.
class Anonymous {
    Object make() {
        return new Object() {
            @Override
            public boolean equals(Object other) {
                return true;
            }
        };
    }
}

// An enum cannot override `equals`, and a method of an enum body is not read.
enum Level {
    LOW, HIGH;
}

// A call of `equals` is not a declaration.
class Caller {
    boolean same(Object a, Object b) {
        return a.equals(b);
    }
}
