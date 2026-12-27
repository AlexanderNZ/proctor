# no-public-setter-on-value-equal-class (M1)

A domain class that compares by value can be changed by other code, so a copy that someone holds, or a key in a hash map, changes under them.

## What it catches

In the domain layer, a class with its own equality has a setter or a writable field that code outside the class can use. It is a rule of the `domain-model` pack, in Java, TypeScript, TSX and C#. Rust has no pattern (below). The rule runs only on the checked files of the layers that are the domain: a layer with `role = "domain"` in its table of the layer map, or a layer named `domain` in any letter case that has no `role` key. A file in no layer, a file in another layer and a file that `check.exclude` skips are not read.

A class **has its own equality** when its body declares it, or the language gives it:

| Language | Has its own equality | Doesn't |
|---|---|---|
| Java | a method `equals` with one parameter; Lombok's `@Data` or `@EqualsAndHashCode` on the class | equality from a base class; a `record`, which has no setter and no writable field, so it can't be a finding; an `enum`; an `interface` |
| C# | an `override` of `Equals` or `GetHashCode`; `IEquatable<..>` in its base list; an `override` of `GetEqualityComponents` (the common `ValueObject` base class); a `record`, also `record class` and `record struct`, whose equality the language writes | equality from a base class, other than `GetEqualityComponents`; a `struct` with no equality of its own |
| TypeScript and TSX | a method named `equals` | equality from a base class |

In such a class, each **member that code outside the class can use to change it** is a finding:

| Language | Flagged | Not flagged |
|---|---|---|
| Java | a method that isn't `private`, whose name is `set` and a capital letter, with a parameter; a field that isn't `private`, `final` or `static`; Lombok's `@Setter` on the class or on a field, also a `private` field, since the setter it writes is `public`; `@Data` on a class with a field that isn't `final` or `static` (Lombok writes it a setter) | a `private` setter; a `final` field; `@Value`; `@Setter(AccessLevel.PRIVATE)` and `AccessLevel.NONE`; a method that returns a new instance (`withAmount`) |
| C# | a property that is `public` or `internal` with a `set` accessor that isn't `private`, `protected` or `private protected`; a field that is `public` or `internal` and isn't `readonly`, `const` or `static`; a positional `record struct` that isn't `readonly`, whose properties the compiler writes with `set` | an `init` accessor; a `private set`; a `readonly` field; a positional `record` (`record class`) or `readonly record struct`, whose properties are `init` |
| TypeScript and TSX | a `set` accessor; a property, also a constructor parameter property (`constructor(public amount: number)`), with no `readonly`; a method whose name is `set` and a capital letter. In each case, not `private`, `protected`, `static` or a `#name` | `readonly`; `private`; `#amount` |

**Where a finding starts.** At the setter, the field or the property. A positional `record struct` declares no property, so its finding starts at the declaration. Lombok's `@Data` and a class-level `@Setter` give one finding, at the annotation, however many fields they write setters for, because the annotation is the one thing to change. A field's own `@Setter` gives one finding at the field. An `allow` goes on the line before the finding. The fingerprint holds the matched text.

**The class must be the nearest one.** A member counts for the class whose body holds it directly, so a `Builder` with setters nested inside a value class isn't a finding of the value class.

**The fix:** set every field in the constructor, and return a new value instead of changing this one.

## An entity isn't a value

An entity has equality too, by its identity, and its other fields change by design. Its setters are its behaviour, and the rule would cry wolf on each one. So a class whose equality covers only its identity is an entity, and is skipped.

An **id name** is a name or a member access whose last name is `id`, `ID`, `_id`, or a name that ends in `Id` or `ID` (`orderId`, `userID`), or a getter call whose method is `getId` or ends in `Id` (`getOrderId()`), whatever the receiver: `id`, `this.id`, `other.id`, `that.getId()`. In C#, `Id` and a name that ends in `Id` or `ID`, in the same way.

**The skip reads the hash code first, and `equals` when there's none.** A hash code is one expression that lists what equality covers. An `equals` body is a run of type tests, casts and null checks around its comparisons, so it's the harder of the two to read.

| Language | Skipped as an entity |
|---|---|
| Java | a `hashCode` that hashes one id name: `return x.hashCode();`, `return x != null ? x.hashCode() : 0;`, `return Objects.hash(x);` or `return Objects.hashCode(x);`. A `hashCode` that reads no member at all (`return getClass().hashCode();`, `return 31;`), with an `equals` whose comparisons are all of id names. With no `hashCode`, an `equals` whose comparisons are all of id names. Lombok's `@EqualsAndHashCode(of = "id")`, and `@EqualsAndHashCode(onlyExplicitlyIncluded = true)` with `@EqualsAndHashCode.Include` on one field, whose name is an id name |
| C# | a `GetHashCode` that returns `X.GetHashCode()`, `X?.GetHashCode() ?? 0` or `HashCode.Combine(X)`, with `X` an id name, written with `return` or with `=>`. A `GetHashCode` that reads no member, with an `Equals` whose comparisons are all of id names. With no `GetHashCode`, an `Equals` whose comparisons are all of id names |
| TypeScript and TSX | an `equals` whose comparisons are all of id names, after any guard `if`s: `if (!(other instanceof Order)) return false; return this.id === other.id;` |

"Comparisons are all of id names" means: the body holds **at least one** comparison, and every comparison has an id name on each side. A comparison is `a.equals(b)`, `a.Equals(b)` (C#'s instance form), `Objects.equals(a, b)`, `Equals(a, b)`, `a == b`, `a != b`, `a === b` and `a !== b`. Any other call in the body that takes a member of both objects (`Arrays.equals(digits, o.digits)`, `a.equalsIgnoreCase(b)`, a helper such as `isEqual(this.props, other.props)`) is a comparison that isn't of id names, so the class isn't skipped. A comparison with `null`, `this` or the class of an object (`getClass()`, `GetType()`, `constructor`), and a type test, don't count either way. So an `equals` that compares nothing the list knows, or calls a helper, is read as a value's, and its setters are findings: a false alarm at worst, never a silent skip.

A hash of two members (`Objects.hash(orderId, lineId)`) is a composite key, which is a value, and isn't skipped. Changing one in a hash map is the bug this rule is for.

## Why it matters

`Money` compares by its amount and currency. It also has `setAmount`. Put a `Money` in a `HashSet`, call `setAmount`, and `contains` says it isn't there: it sits in the bucket of its old hash code, where no lookup will look. Or two orders share one `Money`, one changes it, and both have changed. Both bugs pass every test that doesn't share a value. *Implementing Domain-Driven Design* (Vernon, "Chapter 6 Value Objects"):

> you should still not design Value Objects with full JavaBean capabilities that would allow their state to be initialized through public setters. That would violate their essential Value immutability characteristic.

and ("Keeping Values Immutable"): "Since all setter methods in a Value Object are always private scope, there is no opportunity for attributes to be exposed to mutation by consumers." *Domain-Driven Design* (Evans, "Special Cases: When to Allow Mutability"): "Whether you will be sharing or not, design VALUE OBJECTS as immutable when you can."

**Why only in the domain.** The hash-map bug can happen in any layer, which is why IntelliJ IDEA and ReSharper check for it everywhere. The reason to keep this rule in the domain is its false alarms. Outside the domain, classes with equality and setters are mostly correct by their trade: Lombok `@Data` DTOs in the web layer, ORM rows in persistence, form models in a front end. They're made to be filled field by field. In the domain, the books say a class that compares by value is a value, and a value doesn't change.

## Allowed, from the books

- **A private setter.** Vernon uses them inside the class: "I recommend the use of self-delegation and demonstrate its use here with private setters." So `private`, and in C# `init`, are never flagged.
- **A value that must change for speed.** Evans: "there are cases when performance considerations will favor allowing a VALUE OBJECT to be mutable", and then it "*must not* be shared." Vernon: "There are times when a Value Object can be designed as mutable, but the need is usually rare." The answer is an `allow` that says why, on each member.

## False alarms and what to do

- **An entity whose identity isn't an id name** (`code`, `key`, `getSku()`), or whose equality covers its id and a version. Answer: an `allow` that says it's an entity.
- **An entity whose `equals` calls something with an argument,** such as `Objects.requireNonNull(o)`, `Hibernate.getClass(o)` or `ArgumentNullException.ThrowIfNull(o)`, beside its comparisons of id names. The rule can't tell which members a call reads, so it counts every such call as a comparison that isn't of id names, and reads the class as a value. Answer: move the call out of `equals` (a type test such as `o instanceof Order` or `o is Order` needs no call), or an `allow` that says it's an entity.
- **A class that an ORM or a serialiser fills through setters.** JPA can use fields with no setter, EF Core can map a `private set`, and Jackson and System.Text.Json can use a constructor. Vernon says the ORM works with hidden ones. Answer: hide the setter, which is the rule's own fix.
- **A builder, a DTO or a test helper with `equals`, in the domain layer.** Answer: move it out, or an `except` glob for it.

## What it misses, by design

- **Equality from a base class:** a Java or TypeScript `ValueObject` base class. C#'s `GetEqualityComponents` is the one base-class form the rule reads, because its name says what it is.
- **A C# `partial` class** with its equality in one file and a settable property in another. The rule reads one file at a time, and each file holds half the shape.
- **A method that changes a field but isn't named like a setter:** `rename(..)`, `add(..)`. A pattern can't tell a value's change from an entity's behaviour by its name.
- **A `final` field or a getter that hands out a mutable object,** such as a `List`: the field can't change, and what it holds can.
- **TypeScript values that aren't classes,** such as an object type with no `readonly`.
- **A domain class in a file in no layer, or in a layer that isn't the domain.**
- **An entity skipped as one that also has a setter for its id.** Vernon's identity stability asks for that to be hidden too, and the research kept it out as a weak rule of its own.

## J5 and M1 on one class

A Java domain class with `equals` and no `hashCode` is a C6 `no-equals-without-hashcode` finding. If its `equals` compares only id names, M1 reads `equals`, skips it as an entity, and adds nothing. If it compares other fields, M1 flags its setters too. Each says a true thing: C6 that the hash code is missing, M1 that the value can change.

## Why Rust has no pattern

The two bugs this rule guards against can't happen in safe Rust. A value that two owners share is shared by `&` reference, and nothing can change it through one while the other holds it. A key in a `HashMap` can't be changed in place: the map hands out no `&mut` to its keys. A Rust type that derives `PartialEq` and has `pub` fields is ordinary Rust, and changing it needs `&mut`, which the borrow checker grants to one owner at a time. The one way round, a `Cell` or `RefCell` inside a key, is what clippy's `mutable_key_type` finds. So the problem this rule checks for doesn't exist in Rust, as the problem of `no-catch-all` doesn't.

## Turning it on

The rule is in the `domain-model` pack, which needs a layer map with a layer that is the domain. A repository whose domain layer is named `domain` needs nothing more. A repository that calls it something else says so once:

```toml
[layers.model]
paths = ["src/main/java/com/example/orders/model/**"]
may-import = []
role = "domain"
```

Two layers may have the role, as in a modular monolith with `orders-domain` and `billing-domain`. Switch the pack on with `domain-model = { level = "report-only", reviewed = 1 }`, read the findings for about a week, and raise the level when fewer than one in ten is a false alarm.

When the repository asks for this rule and no layer is the domain, `proctor check` stops with exit code 2, and the message says what to write: name a layer `domain`, or give one `role = "domain"`. It stops the same way when `check.exclude` skips every file of the layers that are the domain.
