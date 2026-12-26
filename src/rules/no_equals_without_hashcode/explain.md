# no-equals-without-hashcode (C6)

A class that overrides `equals` without `hashCode` breaks every hash-based collection.

## What it catches

In Java: a `class` or a `record` whose own body declares `equals` and does not declare `hashCode()`. The `equals` method has one parameter of type `Object` (also `final Object`, `@Nullable Object` and `java.lang.Object`) and a body. The finding starts at the name `equals`, so an `allow` goes on the line above it.

These are findings:

- a class with `equals(Object other)` and no `hashCode()`;
- a `record` with `equals(Object other)` and no `hashCode()`;
- a class whose only `hashCode` takes a parameter, because that is another method.

A `record` is a finding too. A record that declares neither method needs no pair, but a record that writes its own `equals` may compare fewer fields than all its components, and its generated `hashCode` still uses all of them. That is the same defect.

Classes inside the class are judged by their own bodies. The `hashCode` of an outer class does not help an inner class, and the other way round.

These are not findings:

- a class or a record with both methods;
- a record that declares neither method;
- an overload such as `equals(Order other)`, an `equals` with two parameters, a varargs `equals(Object... others)` and an `equals(Object[] others)`: they are not `Object.equals`;
- an `abstract` `equals` with no body, and an `equals` in an interface.

The rule is for Java only. The other languages that proctor reads are left out for these reasons:

- **C#** warns about `Equals(object)` without `GetHashCode()` by default (compiler warning CS0659), so the compiler already checks it.
- **TypeScript** (and TSX) has no hash protocol, so the problem does not exist there.
- **Rust** can implement `PartialEq` without `Hash` legally, so the problem as this rule states it does not exist there. A hand-written `PartialEq` beside a derived `Hash` is a different trap and needs its own rule.

## Why it matters

Two equal objects with different hash codes are two keys in a `HashMap` and two members of a `HashSet`. The failure is silent: a lookup with an equal key finds nothing, and a set holds a duplicate.

*Effective Java* (Joshua Bloch), Item 11: "you *must* override `hashCode` in every class that overrides `equals`. If you fail to do so, your class will violate the general contract for `hashCode`, which will prevent it from functioning properly in collections such as `HashMap` and `HashSet`."

## False alarms and what to do

- **A superclass whose `hashCode` already fits the new `equals`.** Override `hashCode` and call `super.hashCode()`. This says so in code, and it ends the finding.

## What it misses, by design

- **An anonymous class with `equals`.** Its class body has no class declaration of its own, so the rule does not read it.
- **A `hashCode` that does not use the fields that `equals` compares.** To judge this, the rule would need to know what each method reads. A pattern cannot do that.

## Bad

```java
class Order {
    private final String id;

    Order(String id) {
        this.id = id;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Order o && id.equals(o.id);
    }
}
```

## Good

```java
class Order {
    private final String id;

    Order(String id) {
        this.id = id;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Order o && id.equals(o.id);
    }

    @Override
    public int hashCode() {
        return id.hashCode();
    }
}
```

## The fix

Override `hashCode` from the same fields that `equals` compares.
