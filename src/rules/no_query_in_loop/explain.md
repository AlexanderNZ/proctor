# no-query-in-loop (D1)

A database read inside a loop costs one round trip for each pass, where one query could load every row.

## What it catches

A read inside the body of a loop or inside a function that a method runs for each item. There are two kinds of read: a call of a database library, and a call on a repository field. On a test database the loop runs three times and nobody notices. In production it runs three thousand times, once per request.

**A read call of a database library** counts only in a file that imports the library (see "Which files a database library counts in" below). It is a call that runs a statement and brings rows back. A call that only prepares a statement (`prepareStatement`, `createQuery`, `new SqlCommand(..)`, `prepare`) is not a read: the read is the call that runs it, so a prepare call in a loop and a run call outside it give no finding, and the two calls in the loop give one.

| Language | Library | The read calls |
|---|---|---|
| Java | JDBC | `executeQuery`; `execute` with a read text |
| Java | Spring JDBC | `query`, `queryForObject`, `queryForList`, `queryForMap`, `queryForRowSet`, `queryForStream` |
| Java | JPA and Hibernate | `getResultList`, `getSingleResult`, `getSingleResultOrNull`, `getResultStream`; `find(<Type>.class, ..)` |
| Java | Neo4j driver | `run` with a read text; `execute` on an `executableQuery(..)` chain with a read text |
| C# | ADO.NET | `ExecuteReader`, `ExecuteReaderAsync`, `ExecuteScalar`, `ExecuteScalarAsync` |
| C# | Dapper | `Query`, `QueryFirst`, `QueryFirstOrDefault`, `QuerySingle`, `QuerySingleOrDefault`, `QueryMultiple`, `ExecuteScalar`, `ExecuteReader`, each also with `Async` and with a type argument such as `Query<Order>` |
| C# | EF Core | `ToListAsync`, `ToArrayAsync`, `ToDictionaryAsync`, `FirstAsync`, `FirstOrDefaultAsync`, `SingleAsync`, `SingleOrDefaultAsync`, `LastAsync`, `LastOrDefaultAsync`, `FindAsync`, `AnyAsync`, `AllAsync`, `CountAsync`, `LongCountAsync`, `SumAsync`, `MinAsync`, `MaxAsync`, `AverageAsync`, `LoadAsync` |
| C# | Neo4j.Driver | `Run`, `RunAsync` with a read text; `ExecuteAsync` on an `ExecutableQuery(..)` chain with a read text |
| TypeScript and TSX | `pg` | `query` with a read text |
| TypeScript and TSX | `mysql2` | `query`, `execute`, both with a read text |
| TypeScript and TSX | `better-sqlite3` | `get`, `all`, `iterate` on a `prepare(..)` call in the same chain |
| TypeScript and TSX | `knex` | `raw` with a read text |
| TypeScript and TSX | Prisma | `findUnique`, `findUniqueOrThrow`, `findFirst`, `findFirstOrThrow`, `findMany`, `count`, `aggregate`, `groupBy`, only on a model: `<client>.<model>.<method>(..)`, so `Object.groupBy(..)` and lodash's `_.groupBy(..)` don't count; `$queryRawUnsafe` with a read text |
| TypeScript and TSX | TypeORM | `findOne`, `findOneBy`, `findOneOrFail`, `findOneByOrFail`, `findBy`, `findAndCount`, `findAndCountBy`, `countBy`, `getOne`, `getMany`, `getRawOne`, `getRawMany`, `getManyAndCount`; `query` with a read text |
| TypeScript and TSX | Sequelize | `findAll`, `findOne`, `findByPk`, `findAndCountAll`; `query` with a read text |
| TypeScript and TSX | `neo4j-driver` | `run`, `executeQuery`, both with a read text |
| Rust | sqlx | `fetch_one`, `fetch_all`, `fetch_optional`, `fetch` |
| Rust | `postgres`, `tokio_postgres` | `query`, `query_one`, `query_opt`, `query_raw` |
| Rust | rusqlite | `query_row`, `query_map`, `query_and_then` |
| Rust | Diesel | `load`, `get_result`, `get_results`, `first`, each with one argument that isn't an `Ordering::…` path, so `AtomicUsize::load(Ordering::SeqCst)` doesn't count |
| Rust | neo4rs | `execute`, `run` whose argument is a `query(..)` call with a read text |

In Rust a read is a method call (`pool.fetch_one(..)`), and Rust has no repository read.

**A read text** is a text that starts with `SELECT`, `WITH`, `MATCH` or `OPTIONAL MATCH`, after white space and an optional `(`, in any letter case, and holds none of the write words `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `CREATE`, `SET`, `REMOVE` or `DETACH` as whole words. `UPDATE` after `FOR` or `FOR NO KEY` is a lock, not a write, so `SELECT … FOR UPDATE` is a read. A name that says "with a read text" counts only when its text is a literal in the same call or chain and is a read text. **Where a chain holds a text, the text decides:** `sqlx::query("INSERT … RETURNING id").fetch_one(&pool)` is a write, not a read. A read call with no text in its chain, such as `ps.executeQuery()` after a `prepareStatement(..)` call in an earlier statement, counts by its name.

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
| Rust | the body of `for`, `while`, `while let` and `loop`; a closure passed to `map`, `for_each` or `then` in a chain that starts with `.iter()`, `.into_iter()`, `.iter_mut()` or `stream::iter(..)` |

A read inside a lambda inside a loop body counts too: `orders.findById(id).ifPresent(order -> …)` in a `for` runs once for each pass.

A finding starts at the name of the read method, so a chain over many lines gives the line of the read, and an `allow` goes on the line above that line. A chain gives one finding, at its last read: `jdbc.sql("SELECT …").query(Order.class).list()` gives one, at `query`, and `orders.Query().Where(o => o.Id == id).FirstOrDefaultAsync()`, a repository read that a library read ends, gives one, at `FirstOrDefaultAsync`. When the last read of a chain is a page read, the chain is not a finding.

### What is not a finding

- **A read in the loop's header.** The iterable of an enhanced `for` or a `for…of` runs once. A `while` condition and a `for` condition or update run on every pass, but a read there is almost always a cursor (`while ((row = dao.findNext(c)) != null)`) or a retry (`while (repo.existsByToken(t))`), the two loops that read on purpose.
- **A page read**, because reading a page at a time is the right way to walk a large table. A read is a page read when its chain holds a text with `OFFSET`, `FETCH NEXT`, or `LIMIT` followed by a parameter (`LIMIT ?`, `LIMIT $2`, `LIMIT :size`, `LIMIT @size`; a `LIMIT 1` is one row and doesn't count); when its chain holds `setFirstResult(..)` (JPA), `Skip(..)` (C#), `.skip(..)` (a TypeORM query builder) or `.offset(..)` (Diesel); in Java, when an argument is `PageRequest.of(..)` (Spring Data); or in TypeScript and TSX, when an argument is an object written in place with a `skip` or `offset` key (Prisma, TypeORM, Sequelize). The text of the read's chain counts; a text in an earlier statement, as JDBC's `prepareStatement`, isn't seen.
- **A Mockito stub** in Java, and a ts-mockito stub in TypeScript and TSX: a read that is the argument of `when(..)` or `given(..)`. It sets up a fake; it reads nothing.
- **A write**, such as `save`, `delete` or `executeUpdate`. A write for each row is also a round trip for each row, but the books' rule is about reads, and a write for each row is often the only way to give each row its own values. The read text sorts the two, also for a Cypher write that starts with `MATCH` (`MATCH (u:User) SET u.seen = true`) and a SQL write that starts with `WITH`.
- **A call of a library that the file doesn't import:** `findMany(..)` with no Prisma, `fetch_one(..)` with no sqlx, `session.run("MATCH …")` with no Neo4j driver.
- **A name that is not on the list's shape:** `Object.groupBy(..)` in a file that imports Prisma, `AtomicUsize::load(Ordering::SeqCst)` in a file that uses Diesel, `cache.get(id)` in a file that imports `better-sqlite3`.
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
- **A write whose text is in an earlier statement,** run by a call that counts as a read by its name: `new SqlCommand("INSERT …; SELECT SCOPE_IDENTITY()", conn)` and then `cmd.ExecuteScalar()`, or rusqlite's `prepare("INSERT … RETURNING id")` and then `stmt.query_row(..)`, in a loop. The text isn't in the run call's chain, so it isn't seen. Answer: a batch insert, or an `allow` that says it's a write.
- **T-SQL's `SELECT … INTO new_table`** in a loop, a write with no write word. Answer: an `allow`.
- **A write word inside a quoted value,** such as `WHERE action = 'DELETE'`, which makes a read look like a write, and so hides it. Answer: none needed: the finding is missed.

## What it misses, by design

- **A lazy load.** In an ORM, `order.getLines().size()` inside a loop runs a query, and looks like any property access. Finding it needs types.
- **A read in a method that the loop calls.** `for (id : ids) { loadDetails(id); }` where `loadDetails` holds the read. The rule reads one call at a time, not the calls it leads to.
- **A read in a loop header** that runs on every pass (above).
- **Stream forms not in the table:** Reactor's `Flux.flatMap(..)`, and other iterating methods.
- **A repository held in a parameter or a local**, and a TypeORM repository made at module level (`const orders = dataSource.getRepository(Order)`): it has no declared type and isn't a class member.
- **A library that is not on the list,** and an import that the gate doesn't see (below).
- **A read whose text isn't a literal, on a name that also writes:** `pool.query(FIND_ORDER, [id])` in TypeScript.
- **A read whose text holds a write word inside a quoted value,** such as `SELECT … WHERE action = 'DELETE'`.
- **C#'s LINQ methods with no `Async`** (`ToList()`, `First()`): LINQ over a list in memory looks the same.
- **Rust's repository reads.** No convention of repository names has been measured in Rust, and the strongest Rust use of the word, a git library's `repo.find_commit(..)` in a walk of history, is not a database. So in Rust this rule reads the calls of the libraries only. It also misses a read in a recursion, a read inside a macro call such as `tokio::join!(..)`, and a read that is called as a path or a plain function, not as a method.
