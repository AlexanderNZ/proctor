# no-query-in-loop (D1)

A database read inside a loop costs one round trip for each pass, where one query could load every row.

## What it catches

A read on a repository field, inside the body of a loop or inside a function that a method runs for each item. On a test database the loop runs three times and nobody notices. In production it runs three thousand times, once per request.

**A repository field** is declared in the file, outside any function, with a type whose name is a repository's:

- Java: a field (`private final OrderRepository orders;`).
- C#: a field, a property, or a parameter of a class's primary constructor (`class OrderService(IOrderRepository orders)`).
- TypeScript and TSX: a class property, or a constructor parameter with `private`, `protected`, `public` or `readonly` (`@InjectRepository(Order) private orders: Repository<Order>`).

A repository's type name is `<Prefix>Repository`, `<Prefix>Repo` or `<Prefix>Dao`, where the prefix starts with a letter (`OrderRepository`, `IOrderRepository`, `OrderDao`, `CrudRepository<Order, Long>`), or `Repository<…>` or `IRepository<…>` with a type argument. A bare `Repository`, as git libraries and many domain models name a code repository, doesn't count.

**A read** is a call on that field, written `orders.…`, `this.orders.…` or `_orders.…`, of a method whose name starts with `find`, `fetch`, `load`, `read`, `query`, `search`, `list`, `stream`, `count` or `exists`, in any letter case, or starts with `get` and holds `By` (`GetByIdAsync`), or starts with `getAll`. `getReference…`, which returns a proxy without a query, doesn't count. A Java method reference (`orders::findById`) or a C# method group (`_orders.FindById`) counts when it is passed to one of the methods below that iterate.

**Inside a loop** means:

| Language | A read inside |
|---|---|
| Java | the body of `for`, enhanced `for`, `while` and `do`; a lambda or a method reference passed to `forEach`, or to `map`, `flatMap`, `filter`, `anyMatch`, `allMatch` or `noneMatch` in a chain that starts with `.stream()`, `.parallelStream()`, `Stream.of(..)`, `Arrays.stream(..)` or `IntStream.range(..)` |
| C# | the body of `for`, `foreach`, `while` and `do`; a lambda or a method group passed to `ForEach`, `Select` or `SelectMany` |
| TypeScript and TSX | the body of `for`, `for…of`, `for…in`, `while` and `do`; a function passed to `forEach`, `map` or `flatMap` |

A read inside a lambda inside a loop body counts too: `orders.findById(id).ifPresent(order -> …)` in a `for` runs once for each pass.

A finding starts at the name of the read method, so a chain over many lines gives the line of the read, and an `allow` goes on the line above that line. Each read is one finding.

### What is not a finding

- **A read in the loop's header.** The iterable of an enhanced `for` or a `for…of` runs once. A `while` condition and a `for` condition or update run on every pass, but a read there is almost always a cursor (`while ((row = dao.findNext(c)) != null)`) or a retry (`while (repo.existsByToken(t))`), the two loops that read on purpose.
- **A page read**, because reading a page at a time is the right way to walk a large table: in Java, an argument is `PageRequest.of(..)` (Spring Data); in TypeScript and TSX, an argument is an object written in place with a `skip` or `offset` key (Prisma, TypeORM, Sequelize).
- **A Mockito stub** in Java, and a ts-mockito stub in TypeScript and TSX: a read that is the argument of `when(..)` or `given(..)`. It sets up a fake; it reads nothing.
- **A write**, such as `save` or `delete`. A write for each row is also a round trip for each row, but the books' rule is about reads, and a write for each row is often the only way to give each row its own values.
- **`Optional.map(..)`** in Java, which looks like a stream's `map` but runs once: a chain with no stream start doesn't iterate.
- **A method reference or a method group passed to some other method** in a loop body, such as `cache.computeIfAbsent(id, orders::findById)`: the rule can't see whether it's called once or for each item.
- **A parameter, a local or a loop variable** with a repository's type: that is a test's fake, or a value, more often than a service's repository.

## Why it matters

Martin Fowler's *Patterns of Enterprise Application Architecture*, "Reading in Data": "In particular, never do repeated queries on the same table to get multiple rows. It's almost always better to pull back too much data than too little", and "It's usually better to use one query that brings back unnecessary rows than to issue 50 individual queries." Its "Example: Employees and Skills" shows the cost: "loading a hundred employees takes 101 queries." And on ripple loading: "I've seen ripple loading cripple the performance of an application."

## False alarms and what to do

- **A page loop that this rule doesn't recognise:** keyset paging, a Spring `Pageable` kept in a variable (`pageable = page.nextPageable()`), or a C# repository method that takes a page number. Answer: an `allow` that says it's a page loop.
- **A retry loop** that runs one read again until it succeeds, such as a check that a new random token isn't taken yet. Answer: an `allow` with the reason.
- **A loop over a short fixed list:** shards, tables, a list of countries. Answer: an `allow` that names the list.
- **A walk along a chain of rows,** where each row names the next, so the next read needs the last one's result. Answer: one recursive query (`WITH RECURSIVE`), or an `allow`.
- **A read that hits a cache first,** so most passes never reach the database. Answer: an `allow` that says so.
- **A type from another domain named like a repository,** such as a code-hosting client's `GHRepository` and its `listPullRequests()`. Answer: an `allow`.
- **Spring Data's deprecated `getById`,** which returns a reference without a query, as `getReferenceById` does, but holds `By`. Answer: `getReferenceById`, which the rule skips.
- **A local that has the name of a repository field.** The rule reads the names of the fields once for each file, so a local, a parameter or a field of another class in the file with the same name counts too. Answer: a different name, or an `allow`.
- **A test's loop of assertions** that reads once for each item. Answer: one read before the loop, or an `allow`.

## What it misses, by design

- **A lazy load.** In an ORM, `order.getLines().size()` inside a loop runs a query, and looks like any property access. Finding it needs types.
- **A read in a method that the loop calls.** `for (id : ids) { loadDetails(id); }` where `loadDetails` holds the read. The rule reads one call at a time, not the calls it leads to.
- **A read in a loop header** that runs on every pass (above).
- **Stream forms not in the table:** Reactor's `Flux.flatMap(..)`, and other iterating methods.
- **A repository held in a parameter or a local**, and a TypeORM repository made at module level (`const orders = dataSource.getRepository(Order)`): it has no declared type and isn't a class member.
- **Rust.** No convention of repository names has been measured in Rust, and the strongest Rust use of the word, a git library's `repo.find_commit(..)` in a walk of history, is not a database. So this rule has no pattern for Rust.
