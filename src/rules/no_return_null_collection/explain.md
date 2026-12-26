# no-return-null-collection (C16)

A method that returns a collection returns `null`, so every caller needs a null check, and one of them will forget.

## What it catches

In Java, TypeScript, TSX and C#: a `return` of `null`, in a function whose written return type is an array, an `Optional`, or a collection. The finding starts at `return`, so an `allow` goes on the line above it. An expression body that is `null` is a finding too (`=> null`): in C# it starts at the `=>`, and in TypeScript at the expression after the `=>`, so an `allow` goes on the line above that line.

A `return` that holds a conditional with `null` as one branch is a finding too: `return found ? items : null;`.

A `return` belongs to the innermost function around it. A lambda, an anonymous class, the method of a local class, a C# local function or anonymous method, and a TypeScript nested function or arrow function are each a function of their own. A nested function that has a written type is judged by that type, by itself. A lambda has no written type, so it is never judged.

### The types, by language

- **Java.** An array (`T[]`); `Optional`, `OptionalInt`, `OptionalLong`, `OptionalDouble`; `Stream`; `Collection`, `Iterable`, `List`, `Set`, `SortedSet`, `NavigableSet`, `Map`, `SortedMap`, `NavigableMap`, `Queue`, `Deque`; and the JDK classes `ArrayList`, `LinkedList`, `HashSet`, `LinkedHashSet`, `TreeSet`, `HashMap`, `LinkedHashMap`, `TreeMap`. A name with or without type arguments or a package counts. A method with `@Nullable` or `@CheckForNull` from any package is not flagged, also when the annotation sits before the type (`@Nullable List<T>`).
- **C#.** `return null;` and `=> null`, in a method, a local function or a property getter, whose type is an array, or `IEnumerable`, `ICollection`, `IList`, `IReadOnlyCollection`, `IReadOnlyList`, `IDictionary`, `IReadOnlyDictionary`, `ISet`, `IReadOnlySet`, `List`, `Dictionary`, `HashSet`, `Queue` or `Stack`, with or without type arguments or a namespace. A nullable type (`List<T>?`, `int[]?`) is not flagged, and neither is a member with `[CanBeNull]` or `[MaybeNull]`, also as `[return: MaybeNull]`.
- **TypeScript and TSX.** `return null` and `return undefined`, and an arrow function whose expression body is `null` or `undefined`, in a function, a method, a getter or an arrow function whose written return type is an array (`T[]`, `readonly T[]`), `Array`, `ReadonlyArray`, `Set`, `ReadonlySet`, `Map` or `ReadonlyMap`. A union (`T[] | null`, `T[] | undefined`) is not flagged, and neither is a function with no written return type.

### The same type, inside a promise

In each language, the type can also be the one type argument of the language's async wrapper: Java's `CompletableFuture` and `CompletionStage`, C#'s `Task` and `ValueTask`, and TypeScript's `Promise`. A `return null` there gives the caller a null collection (in an `async` method) or a null wrapper (in any other method), and each crashes the same way one step later. A declared "none" inside the wrapper is not flagged, exactly as at the top level: `Task<List<T>?>`, `Promise<T[] | null>`, `CompletableFuture<@Nullable List<T>>`. A nullable wrapper (`Task<List<T>>?`) is not flagged either.

### What is not a finding

- A method that returns an empty collection: `return Collections.emptyList()`, `return []`, `return new List<int>()`.
- A return type that is not in the lists above: a project's own collection class, a type alias of a collection, a type of a library (Guava's `ImmutableList`, C#'s `IAsyncEnumerable`), `Record<string, T>`, `Iterable<T>`, a tuple, `Map.Entry`.
- A method that returns another type and `null`, such as `User` or `String`. The book dislikes them too, but nothing in the shape tells a defect from a contract.
- A `null` that reaches the `return` through a variable (`List<T> result = null; … return result;`), and C#'s `return default;`.

## Why Rust has no pattern

Rust has no `null`. A function that may return no list says so in its type, as `Option<Vec<T>>`, and its callers must handle `None` to compile. The problem does not exist there.

## Why TypeScript is on the list when its compiler already says no

With `strictNullChecks` on, as `strict` sets, `return null` in a function declared `string[]` is a compile error. Without it, the compiler says nothing, and the bug is the same. The rule cannot read `tsconfig.json`, and does not need to: in a strict codebase it finds nothing, and in a loose one it finds exactly the cases that the compiler would have.

## Why it matters

*Clean Code* (Robert C. Martin), "Don't Return Null": "When we return null, we are essentially creating work for ourselves and foisting problems upon our callers. All it takes is one missing null check to send an application spinning out of control."

*Effective Java* (Joshua Bloch), Item 54: "Never return null instead of a zero-length array." And: "never return `null` in place of an empty array or collection. It makes your API more difficult to use and more prone to error, and it has no performance advantages." Item 55 says the same of `Optional`: never return a null value from an `Optional`-returning method, because it defeats the entire purpose of the facility.

## False alarms and what to do

- **`null` that means "not given", as apart from "empty".** Answer: say so in the type, where the caller can see it: `@Nullable` in Java, `List<T>?` in C#, `T[] | null` in TypeScript. The rule does not flag a declared nullable return, so the finding goes away because the contract is now visible, not because it was hidden.
- **An override whose contract returns `null`**, in an interface that the code does not own. Answer: an `allow` that names the contract.
- **Generated code.** Answer: `[check] exclude` for the generated folder.

## What it misses, by design

- A `null` through a variable (`List<T> result = null; … return result;`), and C#'s `return default;`.
- A return type that is a project's own collection class, a type alias of a collection, or a collection type that the lists do not hold.
- A method that returns another type and `null`.
- Java's `@Nullable` that comes from a package-level default (`@NullMarked`, `@ParametersAreNullableByDefault`): it is in another file.

## Bad

```java
List<Order> findOpen(Customer customer) {
    if (customer.orders().isEmpty()) {
        return null;
    }
    return customer.orders();
}
```

## Good

```java
List<Order> findOpen(Customer customer) {
    if (customer.orders().isEmpty()) {
        return List.of();
    }
    return customer.orders();
}
```

## The fix

Return an empty collection, or throw. An empty array or collection can be shared, so allocation is not a reason to return `null`. When a caller must tell "none" from "empty", declare it in the type (`@Nullable`, `List<T>?`, `T[] | null`), so that the caller sees it. When a third-party method returns `null`, wrap it in a method that returns an empty collection.
