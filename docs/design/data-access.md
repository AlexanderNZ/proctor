# Design: data access (D1, D2, D3)

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency.

Code that talks to a database has three mistakes that one file's syntax tree shows: a read inside a loop, a query text built from values, and a graph path with no upper bound. Each one passes its tests on a small database and hurts on a large one. This design adds three rules for them, D1 `no-query-in-loop`, D2 `no-sql-string-concatenation` and D3 `no-unbounded-variable-length-path`, in a new pack, `database`.

| Code | Slug | The rule in one line | Recommended level |
|---|---|---|---|
| D1 | `no-query-in-loop` | A database read doesn't run once for each pass of a loop | flagged |
| D2 | `no-sql-string-concatenation` | A query text isn't built from values; the values go in as parameters | flagged |
| D3 | `no-unbounded-variable-length-path` | A Cypher variable-length path has an upper bound | flagged |

The codes are provisional: the coordinator settles the codes of all five book-rule designs together.

## The problem

**A read in a loop.** Martin Fowler's *Patterns of Enterprise Application Architecture* (PEAA) states it as a rule, in "Reading in Data": "In particular, never do repeated queries on the same table to get multiple rows. It's almost always better to pull back too much data than too little", and "It's usually better to use one query that brings back unnecessary rows than to issue 50 individual queries." His "Example: Employees and Skills" shows the cost: "Although we can load the basic employee data for many employees in a single query, we still need one query per employee to load the skills. Thus, loading a hundred employees takes 101 queries." And on ripple loading: "I've seen ripple loading cripple the performance of an application." On a test database the loop runs three times and nobody notices. In production it runs three thousand times, once per request.

**A query text built from values.** PEAA, "Some Miscellaneous Points": "A good rule of thumb is to avoid using string concatenation to put together SQL queries." Fowler's reason is speed, not security: "It's always worth making the effort to use static SQL that can be precompiled, rather than dynamic SQL that has to be compiled each time." Bill Wagner's *Effective C#* (Item 4) is closer to the security reason: "Using string interpolation to create a SQL command is very dangerous", and "String interpolation *does not* create a parameterized SQL query." The quoted text doesn't use the word injection. The injection argument, that a value written into the text can change what the query does, is general knowledge, not from these books. So the rule has two honest reasons: the book's (a constant text is prepared once and cached) and the well-known one (a value in the text can rewrite the query). The fix is the same for both: a constant text with parameters.

**A path with no upper bound.** In Cypher, `(a)-[:KNOWS*]->(b)` follows `KNOWS` relationships to any depth. *Graph Databases* (Ian Robinson, Jim Webber and Emil Eifrem), "Finding colleagues with particular interests": "However, long variable-length paths can be relatively inefficient. When writing such queries, it is advisable to restrict variable-length paths to as narrow a scope as possible." Its "Email reply example": "Cypher makes it easy to look for replies-to-replies-to-replies, and so on to an arbitrary depth (though we limit it to depth four here)". Every example in that book that uses the pattern has a bound. *The Practitioner's Guide to Graph Data* (Denise Gosnell and Matthias Broecheler) is blunter: "we strongly advise teams not to create production platforms with unbounded and unlimited traversals." On a small graph the query returns at once. On a real one it walks the whole connected graph and times out.

**What a 2,000-file Java and TypeScript monorepo shows.** Every number below was counted on the monorepo by the author, 2026-12-26. Method: a script over the committed Java files that finds loop bodies and stream lambdas by their brackets, and calls by the marks as this design defines them; it is not proctor, so the numbers are close, not exact. The monorepo's TypeScript has no database code, and it has no C# or Rust, so every count is Java.

- **D1, production code: 23 findings.** All 23 come from mark 3 (§ What a database call is). Marks 1 and 2, the libraries, find none, because services call repositories, not the database library. 20 are one lookup per item, the shape Fowler describes. 3 are named false alarms: a retry loop, a loop over a short fixed list, and a walk along a chain where each row names the next.
- **D1, test code: 6 findings.** 5 are one read per item inside a test's loop of assertions: the shape is true, and the stakes are low. 1 is a loop over a fixed list of expected tables. Mark 3 also matches 2 Mockito stubs, `when(repo.find…(..))`, in a loop; § D1 doesn't flag a read that is the argument of `when(..)` or `given(..)`, so they are not findings.
- **D2: no finding in production code.** 5 production `@Query` annotations join constants with `+`; Java allows only constants there, and an annotation isn't a call, so D2 doesn't flag them. In test code D2 finds 7, each a test value written into the text, each fixed with a parameter. 7 more test calls write a table or entity name straight after `FROM`, `INTO` or `UPDATE`, and 1 joins a constant in capitals; § D2 doesn't flag either. That exemption was chosen on this same sample, so "7 of 7 true" is an in-sample result, not a validation.
- **D3:** the monorepo has no graph database, so there's no count. D3's evidence is the books.

## Before and after

**Before.** A reviewer has to spot each of these by eye, and the N+1 is the one that hides best: the loop is in one method and the read is a repository call that looks like any other.

**After.** `proctor check` reports them:

```
src/main/java/com/example/orders/OrderService.java:57:31: flagged D1[no-query-in-loop] this database read runs once for each pass of the loop; fix: load the rows for every pass with one query before the loop
src/main/java/com/example/orders/OrderReport.java:22:40: flagged D2[no-sql-string-concatenation] this query text is built from a value, not given the value as a parameter; fix: keep the query text constant, and pass each value as a parameter
src/graph/friends.ts:14:21: flagged D3[no-unbounded-variable-length-path] this graph path has no upper bound on its length; fix: give the variable-length path an upper bound, such as `*1..4`
```

## What a database call is: the list

D1 and D2 need to know which calls reach a database. proctor can't see types, so a call is recognised by a mark that needs none, as R7b recognises an HTTP call ([limits, flags and sleeps](limits-flags-and-sleeps.md#r7b-no-call-without-timeout)). R7b's discipline is that no name stands alone: each is qualified (`reqwest::Client::new()`, `HttpRequest.newBuilder`) or needs the file to import its library (every axios call). The list is built into proctor, one entry per library, and a library not on it is missed, by design. This design keeps that discipline for marks 1 and 2: **every name on the list needs its library's import in the file, or a qualifier that § The import gate names.** The one qualifier is Prisma's client name (below), R7b's other route. The statement keyword is a second condition, never a substitute. Generic names such as `execute`, `exec`, `run` and `query` are common in code that has nothing to do with a database (`executor.execute(task)`, Node's `child_process.exec`, `Task.Run`), and an import is what tells them apart. Mark 3 has no counterpart in R7b; its own paragraph argues it.

The three marks:

1. **A text call** gives a database its query text: a call on the list whose text starts with a statement keyword. D2 uses it.
2. **A read call** runs a statement and brings rows back. D1 uses it. A call that only prepares a statement (`prepareStatement`, `createQuery`, `new SqlCommand(..)`, `prepare`) is not a read: the read is the call that runs it.
3. **A repository read**: a read method on a field whose declared type is named like a repository. D1 uses it.

**The statement keywords** are one set for SQL and Cypher: `SELECT`, `WITH`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `EXEC`, `EXECUTE`, `CALL` (a stored procedure in both), `MATCH`, `OPTIONAL MATCH`, `CREATE`, `UNWIND` and `RETURN`. The text starts with one, in any letter case, after any leading whitespace and an optional `(`, and is followed by whitespace, `(`, `*` or the end of the text: `^\s*\(?\s*(KEYWORD)(\s|\(|\*|$)`. So `MATCH(n:Person)`, `SELECT*FROM t` and `(SELECT …) UNION …` start with a keyword, and `"Selected …"`, `"Updated …"` and `"create-react-app …"` don't.

**A read text** starts with `SELECT`, `WITH`, `MATCH` or `OPTIONAL MATCH`, and holds none of the write words `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `CREATE`, `SET`, `REMOVE` or `DETACH`, as whole words in any letter case. One exception: `UPDATE` after `FOR` or `FOR NO KEY` doesn't count, because `SELECT … FOR UPDATE` and PostgreSQL's `FOR NO KEY UPDATE` are locking reads. So `MATCH (u:User {id: $id}) SET u.seen = true` and `WITH t AS (…) DELETE …` are writes. The test reads words, not SQL, so it has edges, each named in § D1: a write word inside a quoted value (`WHERE action = 'DELETE'`, `{kind: 'Set'}`) makes a read look like a write, and T-SQL's `SELECT … INTO new_table` is a write with no write word.

### The import gate

| Language | The library counts in a file that has | Not counted (missed, by design) |
|---|---|---|
| Java | an `import` of a name in the library's package or below it: a single type, an on-demand `.*`, or an `import static` | a fully qualified name in the code with no import; a class in the same package |
| C# | a `using` directive in the file for the library's namespace or one below it: `using X;`, `using static X.Y;`, `using A = X.Y;`, and `global using` in this file | a `global using` in another file, and the `<Using>` items and implicit usings of a project file: they're outside the one file a rule reads. In a .NET 6 or later project that keeps its usings in one file, marks 1 and 2 are missed in the other files |
| TypeScript and TSX | `import … from "<module>"` or `"<module>/…"`, `import type …`, `import x = require("<module>")`, or a top-level `const`, `let` or `var x = require("<module>")` | a dynamic `import()`; a client that the project's own module creates and exports, such as a TypeORM `DataSource` module or a Sequelize model file |
| Rust | `use <crate>::…` (grouped, `pub use`, or with a leading `::`), `extern crate <crate>`, or any path in the file that starts with `<crate>::` | a crate renamed in `Cargo.toml` |

**One qualifier instead of an import.** Prisma's calls also count on a chain that starts at a name `prisma` or `this.prisma`, with no import of `@prisma/client`. An injected `PrismaService` is usually imported from the project's own module, and `prisma` is the client's name in Prisma's own documentation. No other library on the list has a qualifier.

**How a gate is written.** Each gate is a `utils` entry that a rule uses as `inside: { kind: program, … has: <the import> }` around a call, as R7b's TypeScript YAML checks for an axios import. So the gates don't use the `imported` slot, and D1 keeps that slot for mark 3.

### The calls, by library

"With read text" means the call counts as a read only when its text, given in the same chain, is a literal that is a read text. A read call with no text in its chain counts as a read by its name alone, except where the table says "with read text".

| Language | Library (gate) | Text calls (mark 1, D2) | Read calls (mark 2, D1) |
|---|---|---|---|
| Java | JDBC (`java.sql`) | `executeQuery`, `executeUpdate`, `executeLargeUpdate`, `execute`, `addBatch`, `prepareStatement`, `prepareCall` | `executeQuery`; `execute` with read text |
| Java | Spring JDBC (`org.springframework.jdbc`) | `query`, `queryForObject`, `queryForList`, `queryForMap`, `queryForRowSet`, `queryForStream`, `update`, `batchUpdate`, `execute`, `sql` (`JdbcClient`) | `query`, `queryForObject`, `queryForList`, `queryForMap`, `queryForRowSet`, `queryForStream` |
| Java | JPA and Hibernate (`jakarta.persistence`, `javax.persistence`, `org.hibernate`) | `createQuery`, `createNativeQuery` | `getResultList`, `getSingleResult`, `getSingleResultOrNull`, `getResultStream`; `find(<Type>.class, ..)` |
| Java | Neo4j driver (`org.neo4j.driver`) | `run`, `executableQuery` | `run` with read text; `execute` on an `executableQuery(..)` chain with read text |
| C# | ADO.NET (`System.Data`, `System.Data.SqlClient`, `Microsoft.Data.SqlClient`, `Microsoft.Data.Sqlite`, `Npgsql`, `MySqlConnector`) | the first argument of `new <Name>Command(..)`, where the type's name ends in `Command`; the value of `<x>.CommandText = ..` | `ExecuteReader`, `ExecuteReaderAsync`, `ExecuteScalar`, `ExecuteScalarAsync` |
| C# | Dapper (`Dapper`) | `Query`, `QueryFirst`, `QueryFirstOrDefault`, `QuerySingle`, `QuerySingleOrDefault`, `QueryMultiple`, `Execute`, `ExecuteScalar`, `ExecuteReader`, each also with `Async` and with a type argument such as `Query<Order>` | the `Query…`, `ExecuteScalar…` and `ExecuteReader…` names |
| C# | EF Core (`Microsoft.EntityFrameworkCore`) | `FromSqlRaw`, `ExecuteSqlRaw`, `ExecuteSqlRawAsync`, `SqlQueryRaw` | `ToListAsync`, `ToArrayAsync`, `ToDictionaryAsync`, `FirstAsync`, `FirstOrDefaultAsync`, `SingleAsync`, `SingleOrDefaultAsync`, `LastAsync`, `LastOrDefaultAsync`, `FindAsync`, `AnyAsync`, `AllAsync`, `CountAsync`, `LongCountAsync`, `SumAsync`, `MinAsync`, `MaxAsync`, `AverageAsync`, `LoadAsync` |
| C# | Neo4j.Driver (`Neo4j.Driver`) | `Run`, `RunAsync`, `ExecutableQuery` | `Run`, `RunAsync` with read text; `ExecuteAsync` on an `ExecutableQuery(..)` chain with read text |
| TypeScript and TSX | `pg` | `query` | `query` with read text |
| TypeScript and TSX | `mysql2` | `query`, `execute` | both with read text |
| TypeScript and TSX | `better-sqlite3` | `prepare`, `exec` | `get`, `all`, `iterate` on a `prepare(..)` call in the same chain |
| TypeScript and TSX | `knex` | `raw` | `raw` with read text |
| TypeScript and TSX | Prisma (`@prisma/client`, or the qualifier `prisma` above) | `$queryRawUnsafe`, `$executeRawUnsafe` | `findUnique`, `findUniqueOrThrow`, `findFirst`, `findFirstOrThrow`, `findMany`, `count`, `aggregate`, `groupBy`, only on a model: `<client>.<model>.<method>(..)`, so `Object.groupBy(..)` and lodash's `_.groupBy(..)` don't count; `$queryRawUnsafe` with read text |
| TypeScript and TSX | TypeORM (`typeorm`) | `query` | `findOne`, `findOneBy`, `findOneOrFail`, `findOneByOrFail`, `findBy`, `findAndCount`, `findAndCountBy`, `countBy`, `getOne`, `getMany`, `getRawOne`, `getRawMany`, `getManyAndCount`; `query` with read text |
| TypeScript and TSX | Sequelize (`sequelize`) | `query` | `findAll`, `findOne`, `findByPk`, `findAndCountAll`; `query` with read text |
| TypeScript and TSX | `neo4j-driver` | `run`, `executeQuery` | both with read text |
| Rust | sqlx | `query`, `query_as`, `query_scalar`, `raw_sql` | `fetch_one`, `fetch_all`, `fetch_optional`, `fetch` |
| Rust | `postgres`, `tokio_postgres` | `query`, `query_one`, `query_opt`, `query_raw`, `execute`, `prepare`, `batch_execute`, `simple_query` | `query`, `query_one`, `query_opt`, `query_raw` |
| Rust | rusqlite | `execute`, `execute_batch`, `prepare`, `prepare_cached`, `query_row` | `query_row`, `query_map`, `query_and_then` |
| Rust | Diesel (`diesel`) | `sql_query` | `load`, `get_result`, `get_results`, `first`, each with one argument that isn't an `Ordering::…` path, so `AtomicUsize::load(Ordering::SeqCst)` doesn't count |
| Rust | neo4rs | `query` | `execute`, `run` whose argument is a `query(..)` call with read text |

A Rust name counts as a method, as a plain function, and after its crate's path, such as `sqlx::query`.

**Where a chain holds text, the text decides.** `sqlx::query("INSERT … RETURNING id").fetch_one(&pool)` is a write, not a read.

### Mark 3, repository reads

A **repository field** is declared in the file, outside any function, with a type whose name is a repository's:

- Java: a field (`private final OrderRepository orders;`).
- C#: a field or a property, or a parameter of a class's primary constructor (`class OrderService(IOrderRepository orders)`). A record's or a struct's primary constructor doesn't count: a service that holds a repository is a class.
- TypeScript and TSX: a class property, or a constructor parameter with `private`, `protected`, `public` or `readonly` (NestJS's `@InjectRepository(Order) private orders: Repository<Order>`).

**A repository's type name** is `<Prefix>Repository`, `<Prefix>Repo` or `<Prefix>Dao`, where the prefix is at least one letter (`OrderRepository`, `IOrderRepository`, `OrderDao`), or `Repository<…>` and `IRepository<…>` with a type argument (TypeORM, the generic repository of .NET). A bare `Repository`, as git2, JGit and many domain models name a git or code-hosting repository, doesn't count.

**A repository read** is a call on that field, written `orders.…`, `this.orders.…` or `_orders.…`, or a reference to one of its methods passed to an iterating method of the D1 table (Java's `orders::findById`, C#'s method group `_orders.FindById`), of a method whose name starts with `find`, `fetch`, `load`, `read`, `query`, `search`, `list`, `stream`, `count` or `exists`, in any letter case, or starts with `get` and holds `By` (`GetByIdAsync`, `getAllByOwner`) or starts with `getAll`. `getReference…`, which returns a proxy without a query in JPA and Spring Data, doesn't count. Neither does a parameter, a local or a loop variable with a repository's type: that is a test's fake, or a value, more often than a service's repository. Spring Data's deprecated `getById` holds `By` and counts, though it returns a reference without a query: a named false alarm.

**How mark 3 is built.** With the `imported` slot of the pattern engine ([pattern rules](pattern-rules.md), "A name that the file gives"): `names` matches the declared name of each repository field (the field's declarator, the primary constructor's parameter, the constructor parameter property), once for each file; `uses` matches a read on `$NAME`, `this.$NAME` or a method reference of `$NAME`, in a loop context, and captures `$NAME`. The mark 2 gates are written with `inside: program`, so D1 has its one `imported` slot free for this. Two consequences of `names` covering the whole file, not one class: a local or a parameter that shadows a field's name counts, and so does a field of the same name in another class of the file. Both are rare, and the first is a named false alarm.

**No mark 3 in Rust.** The convention has no measurement in Rust, and the strongest Rust use of the word, git2's `repo.find_commit(..)` in a walk of history, is not a database. proctor's own tests hold the same shape (`repo.read(..)` on a test git repository inside a loop). In Rust, D1 has marks 2 only.

This is a naming convention, not a library, and it is unlike R1, which matches four exact receiver names (`log`, `logger`, `LOG`, `LOGGER`). Mark 3 matches a pattern of type names, so it needs more than a name: a declaration with that type, outside any function, and a method from a fixed list. It's in the design because, on the monorepo, it found all 23 production findings, and the library marks found none.

### One list in one place

The import gates are shared: D1's mark 2 and D2's mark 1 both use them. The call names are not shared: D1 lists read calls and D2 lists text calls. So one file for each language holds the import gates as ast-grep `utils`, one entry per library, and both rules' YAML use them with `matches`. The file lives in D1's folder, `src/rules/no_query_in_loop/imports/<language>.yml`, because `tests/rule_examples.rs` (`registry_problems`) fails on a folder directly in `src/rules/` that no rule owns, and checks no deeper. Question 6 asks how the file joins each rule's YAML. The same goes for the explanation: one Markdown section, `imports/imports.md`, describes the gates, and both rules' `explain` texts end with it.

## D1 `no-query-in-loop`

**The rule in one line:** a database read inside the body of a loop. Recommended level: `flagged`. Pack: `database`, edition 1. Languages: Java, TypeScript, TSX, C# and Rust; Rust has marks 2 only.

**A read** is a call of mark 2 or mark 3. A text call that is not a read call, such as `prepareStatement`, is not a read: in

```java
for (long id : ids) {
    try (PreparedStatement ps = conn.prepareStatement("SELECT … WHERE id = ?")) {
        ps.setLong(1, id);
        try (ResultSet rs = ps.executeQuery()) { … }   // the one finding
    }
}
```

the finding is at `executeQuery()`, once. The same holds for `new SqlCommand(..)` then `cmd.ExecuteReader()`, and for `conn.prepare(..)?` then `stmt.query_map(..)`.

**Inside a loop** means inside the body of a loop, or inside a function passed to a method that iterates:

| Language | Flagged: a read inside | Not flagged |
|---|---|---|
| Java | the body of `for`, enhanced `for`, `while` and `do`; a lambda or a method reference (`orders::findById`) passed to `forEach`, and to `map`, `flatMap`, `filter`, `anyMatch`, `allMatch` or `noneMatch` in a chain that starts with `.stream()`, `.parallelStream()`, `Stream.of(..)`, `Arrays.stream(..)` or `IntStream.range(..)` | the loop's header (below); `Optional.map(..)`, which a chain with no stream start looks like |
| C# | the body of `for`, `foreach`, `while` and `do`; a lambda or a method group passed to `ForEach`, `Select` or `SelectMany` | the loop's header |
| TypeScript and TSX | the body of `for`, `for…of`, `for…in`, `while` and `do`; a function passed to `forEach`, `map` or `flatMap` | the loop's header, such as `for (const row of await pool.query("SELECT …"))` |
| Rust | the body of `for`, `while`, `while let` and `loop`; a closure passed to `map`, `for_each` or `then` in a chain that starts with `.iter()`, `.into_iter()`, `.iter_mut()` or `stream::iter(..)` | the loop's header |

A read inside a lambda inside a loop body still counts: `orderRepository.findById(id).ifPresent(order -> …)` in a `for` runs once per pass. A method reference passed to some other method in a loop body, not to one of the iterating methods above, doesn't count: the rule can't see whether it's called once or per item.

**The loop's header is out, though parts of it run every pass.** The iterable of an enhanced `for` or a `for…of` runs once. A `while` condition and a `for` condition or update run every pass, but a read there is almost always a cursor (`while ((row = dao.findNext(c)) != null)`) or a retry (`while (repo.existsByToken(t))`), the two loops that read on purpose. So the header is out, and a read in a per-pass header is missed, by design.

**One read, one finding.** A chain gives one finding, at its last read call: `jdbc.sql("SELECT …").query(Order.class).list()` gives one, at `query`. A finding starts at the read's method name, so a chain over many lines gives the line of its read; its fingerprint holds the whole call (`OffendingCode::EnclosingCall`), as R1's promise `.catch` does, so two `findById` reads in one function have two fingerprints. Today `Language::call_of_method_word` (`src/language.rs`) finds the call of a method word only in TypeScript and TSX; in every other language it returns `None`, and the fingerprint is the word alone. Ticket 1 extends it: Java, a word that is the `name` of a `method_invocation`; C#, a word that is the `name` of a `member_access_expression` that is the function of an `invocation_expression`; Rust, a `field_identifier` of a `field_expression` that is the function of a `call_expression`. Each gets a unit test beside the existing ones in `src/pattern.rs`. No existing rule uses `EnclosingCall` outside TypeScript, so no fingerprint changes. A method reference or method group isn't a call: the pattern matches the whole reference (`orders::findById`), so its fingerprint is that text. The other choice, `Matched` on the whole call, gives a chain over many lines the line where it starts, not the line of its read, and the `allow` would have to move there.

**Not flagged:**

- **A page read.** The loop that reads a page at a time is the right way to walk a large table. A read is a page read when its chain holds text with `OFFSET`, `FETCH NEXT`, or `LIMIT` followed by a parameter (`LIMIT ?`, `LIMIT $2`, `LIMIT :size`, `LIMIT @size`; a `LIMIT 1` is one row and doesn't count); when its chain holds `setFirstResult(..)` (JPA), `Skip(..)` (C#), `.skip(..)` (a TypeORM query builder) or `.offset(..)` (Diesel); when an argument is a call of `PageRequest.of(..)` (Spring Data); or when an argument is an object written in place with a `skip` or `offset` key (Prisma, TypeORM, Sequelize). The text of the read's chain counts; text given in an earlier statement, as JDBC's `prepareStatement`, isn't seen.
- **A Mockito stub:** a read that is the argument of `when(..)` or `given(..)`. It sets up a fake; it reads nothing. This holds in Java (Mockito) and in TypeScript and TSX (ts-mockito, which has the same `when(..)`). C# has no Mockito, and its mock libraries take a lambda (`Setup(r => r.FindById(1))`), which no D1 shape counts, so the C# pattern has no stub exclusion.
- **A write.** An `INSERT` or `UPDATE` per row is also a round trip per row, but the books' rule is about reads ("never do repeated queries on the same table to get multiple rows"), and a write per row is often the only way to give each row its own values. The read text above sorts the two, also for Cypher writes that start with `MATCH` and SQL writes that start with `WITH`. A batch write (`UNWIND` in Cypher, a multi-row `INSERT` in SQL) is a different question.

**False alarms, named, each with its answer:**

- **A page loop that this rule doesn't recognise:** keyset paging with `LIMIT 100`, JDBC paging whose text is in a `prepareStatement` call, a Spring `Pageable` kept in a variable (`pageable = page.nextPageable()`). The answer is an `allow` that says it's a page loop, or a page size given as a parameter where the text is in the chain.
- **A retry loop** that runs one read again until it succeeds, such as a check that a new random token isn't taken yet. The answer is an `allow` with the reason. 1 case on the monorepo.
- **A loop over a short fixed list:** shards, tables, a list of countries. The answer is an `allow` that names the list. 1 case in production code on the monorepo, and 1 in test code.
- **A walk along a chain of rows,** where each row names the next, so the next read needs the last one's result. The answer is one recursive query (`WITH RECURSIVE`), or an `allow`. 1 case on the monorepo.
- **A read that hits a cache first,** so most passes never reach the database. The answer is an `allow` that says so.
- **A type from another domain named like a repository,** such as a code-hosting client's `GHRepository` and its `listPullRequests()`. The answer is an `allow`.
- **A write whose text is in an earlier statement,** run by a call that counts as a read by its name: `new SqlCommand("INSERT …; SELECT SCOPE_IDENTITY()", conn)` then `cmd.ExecuteScalar()`, or rusqlite's `prepare("INSERT … RETURNING id")` then `stmt.query_row(..)`, in a loop. The text isn't in the run call's chain, so it isn't seen. The answer is a batch insert, or an `allow` that says it's a write.
- **T-SQL's `SELECT … INTO new_table`** in a loop, a write with no write word. The answer is an `allow`.
- **Spring Data's deprecated `getById`,** which returns a reference without a query, as `getReferenceById` does, but holds `By`. The answer is `getReferenceById`, which the rule skips.
- **A local that shadows a repository field's name** (below, § Mark 3). The answer is a different name, or an `allow`.
- **A test's loop of assertions** that reads once per item. The answer is one read before the loop, or an `allow`. 5 cases in test code on the monorepo.

**Missed, by design:**

- **A lazy load.** In an ORM, `order.getLines().size()` inside a loop runs a query, and looks like any property access. Finding it needs types.
- **A read in a method that the loop calls.** `for (id : ids) { loadDetails(id); }` where `loadDetails` holds the read. The rule reads one call at a time, not the calls it leads to.
- **A read in a per-pass loop header** (above).
- **Stream forms not in the table:** Reactor's `Flux.flatMap(..)`, `Iterable.forEach` on a method reference stored in a variable, and other iterating methods.
- **A library not on the list, an import the gate doesn't see** (§ The import gate), and a repository held in a parameter or a local.
- **A read whose text isn't a literal, on a name that also writes:** `pool.query(FIND_ORDER, [id])` in TypeScript.
- **A read whose text holds a write word inside a quoted value,** such as `SELECT … WHERE action = 'DELETE'`.
- **A TypeORM repository made at module level,** `const orders = dataSource.getRepository(Order)`: it has no declared type and isn't a class member, so mark 3 doesn't see it.
- **C#'s LINQ methods with no `Async`** (`ToList()`, `First()`): LINQ over a list in memory looks the same.
- **Rust's repository reads** (no mark 3), a read in recursion, and a read inside a Rust macro call such as `tokio::join!(..)` (limits, flags and sleeps, "One miss that applies to every rule").

**Existing linters** (from general knowledge): SonarQube has a "database call in a loop" rule for some languages. ESLint's core `no-await-in-loop` flags every `await` in a loop, database or not, and not `.map(async …)`. Rails' Bullet and ORM statistics find N+1 at run time, after the code ships. Clippy has nothing. None covers four languages without a build.

**Words.**

- Summary: "a database read inside a loop costs one round trip for each pass, where one query could load every row".
- Message: "this database read runs once for each pass of the loop". Fix: "load the rows for every pass with one query before the loop".
- Agent message: "this database read runs once for each pass of the loop, so N items cost N round trips". Agent fix: "load the rows for every pass with one query before the loop, such as `WHERE id IN (..)`, and look each one up in memory; if this is a page loop, a retry or a loop over a short fixed list, say so in your report".

### Cost on a large Java file

On pull request #134, the speed guard showed that D1 took 180 ms on Linux against a median of 43.5 ms (limit: 4 medians). #131 cut `READ_SHAPE_REPEATS` from 10 to 5 to keep it inside. Ticket #137 measured where the time goes, so that a later ticket can take the repeats back to 10. It changed no rule and no test.

**How it was measured.** The large Java file of the speed guard, written out at 5, 10 and 20 repeats. An Apple-silicon laptop with 10 cores, macOS, at background priority, load average 10 to 18, so wall times moved by a factor of 2 between runs. The tables use CPU time (user plus system) of the process, which moved by about 5%, from the median of 3 to 5 runs. "Release" is `cargo build --release`; "debug" is the build that the speed guard runs. For the ablations, a throw-away test (not committed) read D1's Java YAML from a file and timed one `Pattern::find` on the file, as the median of 3 rounds (release) or 2 rounds (debug), with the process start and the file read taken out. The ablation copies were never committed. All times are for the Java rule only, with no other rule on.

**The ratio that the guard checks**, D1 against the median of the 22 Java rules in the same session, on the debug build (the guard's build; on this machine its wall ratio at 5 repeats, 4.3, is near the 4.1 of #134):

| Repeats | File | Median rule, CPU | D1, CPU | D1 ÷ median, CPU (wall) | D1 with the change below, CPU | ÷ median, CPU (wall) |
|---|---|---|---|---|---|---|
| 5 | 231 KB | 0.73 s | 2.67 s | 3.64 (4.29) | 1.85 s | 2.53 (3.31) |
| 10 | 248 KB | 0.80 s | 2.90 s | 3.65 (3.96) | 2.10 s | 2.64 (3.00) |
| 20 | 283 KB | 0.94 s | 3.83 s | 4.08 (3.54) | 2.65 s | 2.83 (2.68) |

On the release build the ratio is lower, because the fixed cost of a run is a larger part of it: D1 is 1.95, 2.01 and 2.09 times the median (CPU) at 5, 10 and 20 repeats, and 1.52, 1.71 and 1.76 with the change below.

**Scaling.** CPU time of one `find` on the release build, in ms. The floor is the same run with D1's rule, its uses and its names switched off, that is the parse and the walk of the tree. D1's own part is D1 minus the floor.

| File | D1 | Floor | D1's own part |
|---|---|---|---|
| Guard file, 5 repeats, 231 KB | 232 | 100 | 132 |
| 10 repeats, 248 KB | 275 | 107 | 168 |
| 20 repeats, 283 KB | 329 | 122 | 207 |
| 5 repeats, other units cut to 136 KB | 135 | 58 | 77 |
| 5 repeats, other units doubled, 420 KB | 442 | 205 | 237 |
| 5 repeats, other units ×3.5, 800 KB | 827 | 356 | 471 |
| D1's units only, 111 KB | 222 | 61 | 161 |
| the same, padded with other code to 200 KB | 294 | 96 | 197 |
| the same, padded to 400 KB | 427 | 168 | 259 |
| the same, padded to 800 KB | 669 | 307 | 362 |

D1's own part grows in a straight line with the size of the file: 0.56 to 0.59 ms for each KB of the guard file at 5 repeats, 0.29 ms for each KB of plain code added to D1's units. It does not grow faster than the file. Each repeat adds 3 to 5 ms, so the repeats are not what makes D1 slow: about 110 ms of D1's 168 ms at 10 repeats is paid for the size of the file, whatever it holds.

**Ablation**, one change at a time, on the 10-repeat file (248 KB). CPU time of one `find`, in ms. A change that alters the findings has its count beside it.

| Change | Release | Debug |
|---|---|---|
| none (25 findings) | 278 | 2511 |
| floor: parse and walk only | 117 | 842 |
| `rule` and `uses` off, `names` on | 161 | 1193 |
| `rule` off, `uses` and `names` on | 223 | 1886 |
| `uses` off, `rule` and `names` on | 216 | 2006 |
| `names` off | 249 | 2155 |
| all four import gates always match | 284 | 2547 |
| each one of the four gates alone | 266 to 284 | not measured |
| `in-a-loop` never matches (0 findings) | 261 | 2505 |
| `in-a-loop` always matches (138 findings) | 285 | 2577 |
| `in-a-library-read-chain` never matches | 268 | 2597 |
| the receiver check before `in-a-loop` (approximation in the YAML) | 256 | 2434 |
| `uses` off, and `rule` has `read-name` before `inside` (compare `uses` off, above) | 190 | 1669 |
| `rule` off, and `uses` has `read-method` before `inside` (compare `rule` off, above) | 171 | 1335 |
| both orders changed (25 findings, the same ones) | 203 | 1760 |

The probes for the cause, in the same units, each on top of the floor of the run: the rule `kind: identifier` alone adds 1 ms (release) and 66 ms (debug); with `inside: { field: name, kind: method_invocation }` it adds 31 and 478; with the `read-name` regex in its place it adds 1 and 76.

**The cause.** Both of the two suspects are wrong. The four import gates cost nothing that the noise shows: a gate runs only on a call that has already passed the shape check, which is a handful of calls. The `in-a-loop` climb costs nothing either: removing it, or making it always true, leaves the time where it was. The receiver check is within the noise too (-3% in debug).

What costs is the order of the first checks in `rule` and in `imported.uses` of `java.yml`. Both start with `kind: identifier`, and then `inside: { field: name, kind: method_invocation }`, and only then the check of the name (`read-name`, `read-method`). ast-grep runs an `all` in the order that it is written, and it has no cost model. So `inside` runs on every identifier of the file, and an identifier is most of the nodes, while the cheap check of the text of the name would have thrown out about all of them first. In debug, `kind: identifier` alone costs 66 ms over the floor and `inside` after it costs 412 ms more, where the regex on the name costs 10 ms more. The change takes 337 of the 813 ms that `rule` adds, and 551 of the 693 ms that `uses` adds. The comment above `rule` ("the cheap checks come first") is wrong about `inside`. The third pass over every identifier is `imported.names`, which costs 350 ms in debug; it is also an `inside` on every identifier, and it is not changed by the proposal. We believe that the lookup of the parent node is the expensive step. This ticket did not test that.

**Where it is.** In D1's own rule files, not in the engine. The engine does what the YAML says. The C# rule (`inside` before `read-name`, and `uses` with `inside` before `read-method`) and the TypeScript `uses` (`inside` before `read-method`) have the same order, by reading the YAML; only Java was measured. The TypeScript `rule` and the Rust rule already put `read-name` first. No rule other than D1 was measured. The `names` pass is in the engine (`Pattern::find` in `src/pattern.rs`), so every pattern with an `imported` block pays it: D1 and `no-sleep-to-wait` in TypeScript.

**The change that is proposed.** In `java.yml`, move `- matches: read-name` to the line after `- kind: identifier` in `rule`, and `- matches: read-method` to the line after `- kind: identifier` in the first alternative of `imported.uses`. Do the same in `csharp.yml` (`rule` and `uses`) and `typescript.yml` (`uses`), and correct the comment. An `all` is a conjunction, so no finding changes. This was checked on the Java file: `proctor check` gives the same 25 findings byte for byte at 5, 10 and 20 repeats and on a file of D1's units only; and `tests/no_query_in_loop.rs`, `tests/import_gates.rs` and `tests/rule_examples.rs` pass (53 tests). The change takes D1's own part from 1670 ms to 920 ms in debug (-45%) and from 161 ms to 86 ms in release (-47%). The whole run falls by 28% in debug, because the floor stays. With it, D1 at 10 repeats is 3.0 times the median (wall; 2.6 by CPU time) on this machine, where D1 at 5 repeats today is 4.3 (3.6). A ticket that applies it should take `READ_SHAPE_REPEATS` back to 10 only if the speed guard on CI agrees. A second step, if it is ever needed, is the `names` pass: collect the names only when a use candidate exists, or from the field declarations only. It is a change to `src/pattern.rs`, and the measurements here do not show that it is needed.

**After the change (ticket #138).** The change is applied as proposed: `read-name` or `read-method` now comes right after `kind: identifier` in `rule` and `uses` of `java.yml` and `csharp.yml`, and in `uses` of `typescript.yml`. No `rule.rs` and no engine file changed. `READ_SHAPE_REPEATS` is back at 10, and `LIMIT_IN_MEDIANS` and `RUN_LIMIT` are as they were. `tests/no_query_in_loop.rs`, `tests/import_gates.rs` and `tests/rule_examples.rs` (53 tests) and the speed guard pass with no edit. The guard measures wall time on the debug build, with the large Java file at 10 repeats, on the same laptop as above, at background priority, load average 6 to 7. Five runs of the guard, D1 against the median of the Java rules in the same session:

| Run | D1 | Median rule | D1 ÷ median |
|---|---|---|---|
| 1 | 2.64 s | 1.13 s | 2.34 |
| 2 | 2.67 s | 1.05 s | 2.55 |
| 3 | 2.73 s | 1.09 s | 2.51 |
| 4 | 2.86 s | 1.10 s | 2.59 |
| 5 | 2.68 s | 1.07 s | 2.50 |
| median | 2.68 s | 1.09 s | 2.50 |

The limit is 4. At 10 repeats D1 was 3.0 times the median (wall) with the change in the table above, and 3.96 before it. The ratio here is a little lower than that 3.0 because the guard takes the median over every Java rule, and the load of the machine was lower. The `names` pass of the engine is not changed: the ratio shows that it is not needed.

## D2 `no-sql-string-concatenation`

**The rule in one line:** the query text of a database call is built from a value. Recommended level: `flagged`. Pack: `database`, edition 2. Languages: Java, TypeScript, TSX, C# and Rust.

**Where the rule looks:** at the text of a call of mark 1, in a file that passes the call's import gate. The text has to be built in place, in one of these forms, and its leading literal has to start with a statement keyword:

| Language | Flagged: query text built with | Not flagged |
|---|---|---|
| Java | `+` (`"SELECT … WHERE id = " + id`); `String.format("SELECT …", ..)`, `MessageFormat.format(..)`; `"…".formatted(..)` on a string or a text block | a literal or a text block with no `.formatted`; a `@Query("…" + CONDITION)` annotation, because Java allows only constants there and an annotation isn't a call |
| C# | `+`; an interpolated string `$"SELECT … {id}"`, also `$@"…"`, `@$"…"` and a raw `$"""…"""`; `string.Format("SELECT …", ..)`, `String.Format(..)` | `FromSql($"…")`, `FromSqlInterpolated`, `ExecuteSql`, `ExecuteSqlInterpolated` and `SqlQuery`: from general knowledge, they take a `FormattableString` and send each `{..}` as a parameter. They aren't on the list |
| TypeScript and TSX | `+`; a template literal with a `${..}` (`` `SELECT … ${id}` ``), untagged or with a tag not named here, such as `` String.raw`…` `` | a template tagged `sql` or `SQL` (also as a member, `Prisma.sql`), and Prisma's `` $queryRaw`…` `` and `` $executeRaw`…` ``: from general knowledge, these tags get the values apart from the text, and their libraries send them as parameters |
| Rust | `format!("SELECT … {}", id)`, also behind `&` or `.as_str()`, and with a name in the braces (`{id}`) | `sqlx::query!("…")` and its family, which take a literal checked at compile time; `concat!`, which joins literals |

**Not flagged, because nothing in the text can change:**

- **Every part is a constant.** Each operand, interpolation or format argument is a literal, or a name in capitals (`TABLE`, `Orders.TABLE`, `MAX_ROWS`), which by the Java and TypeScript naming conventions is a constant. Constants joined together are static SQL in Fowler's sense: the text is the same on every call. C# names its constants in PascalCase, so this exemption does little there (a false alarm below).
- **The value stands where SQL wants a name.** An operand, interpolation or placeholder that comes straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` (`"SELECT count(*) FROM " + table`). A parameter can't hold a table or column name, so the fix doesn't apply there. This follows Fowler's own near miss in "Metadata Mapping", a select built from metadata. On the monorepo it skips 7 test calls, all of them names.
- **The text doesn't start with a statement keyword,** or the call isn't on the list, or the file doesn't import the library: `logger.info("Select " + name)`, `executor.execute(task)`, `` child_process.exec(`create-react-app ${name}`) ``, `Task.Run(..)`, `cache.update("Updated " + key)`.

A finding starts at the start of the built text, and its fingerprint holds that text.

**False alarms, named, each with its answer:**

- **A list of placeholders for `IN (..)`,** built from a count: `"… WHERE id IN (" + placeholders + ")"`. The text holds only `?` marks, but the rule can't see that. The answer is the library's own list parameter (from general knowledge: Spring's named parameters expand a list for `IN (:ids)`, and PostgreSQL takes an array with `= ANY(?)`), or an `allow` that says the part holds only placeholders.
- **A column name, or a sort order,** from a fixed set, in a position the rule doesn't know (`ORDER BY " + column`). The answer is an `allow` that names the set the value comes from.
- **A C# constant in PascalCase,** such as `" WHERE status = " + Status.Active`. The answer is a parameter, which costs nothing here, or an `allow`.
- **A Cypher path bound built from a number,** such as `"…*1.." + depth + "]…"`. From general knowledge, Cypher doesn't take a parameter as a path bound. The answer is an `allow` that says the value is a whole number.
- **Test code that writes a test value into the text.** It isn't a risk, but it's the same code the rule exists for, and the fix is cheap. The answer is the fix. 7 cases on the monorepo, all of them in test code.
- **A format string that mixes a name and a constant,** such as `String.format("SELECT * FROM %s WHERE n = %d", table, MAX_ROWS)`. The rule judges a format string as a whole, not each placeholder with its argument: it is not a finding when each placeholder is straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE`, or when no argument is a variable, and any other mix is a finding. The answer is to write the constant into the text, or an `allow`.

**Missed, by design:**

- **Text built in a variable first.** `String sql = "SELECT … " + id; stmt.executeQuery(sql);`, `sql += " AND …"`, a `StringBuilder`. The call sees a name. Question 8 asks whether the declared-in-the-same-block form joins later.
- **A value in a name in capitals that isn't a constant,** and a value placed after `FROM` that a user chose.
- **Text whose first part isn't a literal,** such as `columns + " FROM t"`.
- **Rust's `+`** (`"SELECT …".to_owned() + &id`), which is rare; a library not on the list; an import the gate doesn't see.
- **A text call inside a Rust macro call** (limits, flags and sleeps, "One miss that applies to every rule").
- **A locale form,** `String.format(Locale.ROOT, "SELECT …", ..)`, where the literal is not the first argument, and ADO.NET's object initializer, `new SqlCommand { CommandText = "…" + id }`, which is not `<x>.CommandText = ..`.

**Existing linters** (from general knowledge): SpotBugs (`SQL_NONCONSTANT_STRING_PASSED_TO_EXECUTE`, `SQL_PREPARED_STATEMENT_GENERATED_FROM_NONCONSTANT_STRING`) and Error Prone in Java; Roslyn's CA2100 and EF Core's EF1002 in C#; Sonar's S2077 and S3649; Semgrep; `eslint-plugin-security` in TypeScript; ruff's S608 and Bandit's B608 in Python. Clippy has none. Each covers one language, and most need a build or bytecode. D2 covers four languages from the source alone, and a repository that already runs one of these can leave D2 off.

**Words.**

- Summary: "a query text built from values is compiled again on every call, and a value in it can change what the query does".
- Message: "this query text is built from a value, not given the value as a parameter". Fix: "keep the query text constant, and pass each value as a parameter".
- Agent message: "this query text has a value written into it, so the value can change the query and the database can't reuse it". Agent fix: "write a placeholder in the text and pass the value as a parameter; if the part is a table or column name from a fixed set, say so in your report".

## D3 `no-unbounded-variable-length-path`

**The rule in one line:** a string that holds a Cypher variable-length path with no upper bound. Recommended level: `flagged`. Pack: `database`, edition 3. Languages: Java, TypeScript, TSX, C# and Rust.

**D3 doesn't use the list.** A Cypher path, `(a)-[:KNOWS*]->(b)`, is its own mark: little other text a program holds looks like it. And Cypher is often kept in a constant, an annotation (Spring Data Neo4j's `@Query`) or a file of query strings, away from the call that runs it. So D3 reads every string literal: Java strings and text blocks; C# strings, verbatim, raw and interpolated strings; TypeScript strings and template literals, with the text parts of one with `${..}`; Rust strings and raw strings, also inside a macro call where the grammar gives the literal as a string node (the examples prove `format!` and `query!`). Question 7 asks about the narrower choice.

**The shape, in one literal's text:** a relationship pattern after a node, `)`, then optional whitespace, `-` or `<-`, optional whitespace and `[`. Inside the brackets: an optional variable and types (`r`, `:KNOWS`, `r:KNOWS|LIKES`), then `*`, then a range that matches `\s*\d*\s*(\.\.\s*\d*)?\s*`, then `]` or a property map `{…}`. The path is unbounded when the range has no number at all, or has `..` with no number after it. Text between `*` and `]` that isn't such a range is not a path, and isn't flagged: `"(\\d+)-[*+]"`, a regex, is not Cypher. An interpolation in the range (`` `…*1..${depth}]…` ``, `$"…*1..{depth}]…"`) counts as a bound.

| Flagged | Not flagged |
|---|---|
| `[*]`, `[:KNOWS*]`, `[r:KNOWS*]`, `[:KNOWS* {since: 2020}]` | `[*3]`, `[:KNOWS*3]`: exactly three |
| `[*2..]`, `[:KNOWS*1..]` | `[*1..5]`, `[:CHILD_OF*0..3]`, `[*..4]`: an upper bound |
| `[*..]` | `*1..${depth}` and `*1..{depth}`: an interpolation is a bound |
| `(a) -[:KNOWS*]-> (b)`, with whitespace | a path inside `shortestPath(..)` or `allShortestPaths(..)`: the engine stops at the first match |
| | `[:KNOWS]`, a relationship with no `*` |

A Cypher parameter such as `[*1..$depth]` isn't a range in the shape above, so it isn't flagged. From general knowledge, Cypher doesn't accept a parameter there, so such text never runs; the rule doesn't need to judge it.

A literal that holds `shortestPath(` or `allShortestPaths(` isn't flagged at all, which is simpler than finding which path sits inside the call. A finding starts at the literal. For a text block or a raw string over many lines, that's the line where the literal opens, not the line of the path, so an `allow` goes before the literal.

**False alarms, named, each with its answer:**

- **A graph whose shape ends every path,** such as a tree walked from its leaves to a fixed root. *Graph Databases* calls this out in "Finding the shortest delivery route using Cypher", and still writes bounded patterns elsewhere. The answer is the tree's real depth as the bound, or an `allow` that names the shape.
- **Exploration in tests, notebooks and scripts.** Gosnell: "For developmental purposes, the ability to explore and discover makes sense." The answer is an `allow`, or `check.exclude` for a folder of scripts.
- **A Cypher path written as test data,** in a string of the test code of a tool like proctor itself. The answer is an `allow`, or test data read from a file the repository excludes.
- **Text that looks like a Cypher path and isn't one,** such as a diagram in a help string. The answer is an `allow`.
- **A C# or Rust interpolation with a format specifier in the range,** such as `*1..{depth:N}`. The rule can't tell `{depth:N}` from a property map, `{since: 2020}`: both are a brace, a name and a colon. The answer is to format the number before it goes into the text, or an `allow`.

**Missed, by design:**

- **A path built from parts:** `"MATCH (a)-[:KNOWS*" + range + "]->(b)"`. Neither literal holds the whole pattern.
- **A literal with `shortestPath(..)` and a second, unbounded path.**
- **Newer Cypher's quantified path patterns,** such as `((a)-[:KNOWS]->(b))+` and `{1,}` (from general knowledge). The books predate them. They can join later as a new form.
- **Gremlin's `repeat()` with no `times(..)` or `limit(..)`,** which is the same mistake in another query language. It's a separate candidate, not in this design.
- **Cypher in its own files** (`.cypher`), which proctor doesn't read.

**Existing linters** (from general knowledge): none for Cypher held in host code. Neo4j warns about a query plan at run time, not before the code ships.

**Words.**

- Summary: "a variable-length path with no upper bound can walk the whole graph".
- Message: "this graph path has no upper bound on its length". Fix: "give the variable-length path an upper bound, such as `*1..4`".
- Agent message: "this Cypher path can follow relationships to any depth, so one query can walk the whole graph". Agent fix: "give the path the smallest upper bound the query needs, such as `*1..4`; if the graph's shape ends every path, such as a tree, say so in your report".

## The `database` pack

| Pack | For | Needs from the repository | Rules |
|---|---|---|---|
| `database` | code that reads or writes a SQL or graph database | nothing | D1 (edition 1), D2 (edition 2), D3 (edition 3) |

**Why not `core`.** "`core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack." The subject of all three rules is one kind of system, a database. There's a cost too: every repository that switches `core` on meets each rule that joins it, on trial, with a note on every run until someone reviews it (packs.md). D1 and D2 say nothing about code that doesn't import a database library or hold a repository, and most of what proctor checks doesn't. In `core`, every such repository would meet them on trial for rules that can't find anything there. And a rule never changes pack, so the choice is permanent. A pack of their own lets a repository with a database say so with one line, and leaves the rest alone.

**Why one pack, not `sql` and `graph`.** D3 is for graph databases only, but a pack per query language would be a pack of one rule. The cost of one pack: a SQL-only repository gets D3, which fires there only on text that looks like a Cypher path, such as a diagram in a help string. At `flagged`, such a finding fails no build.

**Editions.** The pack is created with D1, and each later rule adds one edition, as `layers` did. If all three ship in one release, a repository that switches the pack on writes `reviewed = 3`.

**`proctor packs` and `proctor explain database`** get the pack's block, as packs.md defines them. `database` needs nothing, so its `found` line is the fixed `nothing to set up`:

```
database (edition 3): code that reads or writes a SQL or graph database
  needs: nothing
  here: off
  found: nothing to set up
```

**The promise, and the list.** By packs.md, a name or library added to the list after a rule ships is a new form: its findings arrive at the rule's level, with no trial. Two things follow. All three rules are `flagged`, so a new form fails no build without `--strict`. And every mark of D1 ships in the release that first holds D1 (§ The work), so no mark arrives later as an untried form.

## How we'll know it works

Through the built binary, as the other rules are tested:

1. **The example test passes** for each rule in each of its languages. Each form that this design lists in its tables or text has a marked line in `bad`, and so does each name on the list: the `bad` file of each language holds one marked line for each read call (D1) or text call (D2) of each library, with its import. So the example test fails for any name the YAML loses. A Java text block cannot carry a marker, because its opening line ends with `"""`, so the text block forms (`.formatted` and `+`) are proved through the binary instead, with the line and column of the finding. The report shows one red run for each mark in each language, and one for each form of the D1 loop table, D2's build table and D3's shape table, not one per name.
2. **D1's near misses** in `good`: a read in a loop's header (the iterable of an enhanced `for`, a `for…of` over an awaited query, a `while` condition); a prepare call in a loop whose run call is outside it; a write in a loop (`INSERT`, `executeUpdate`, `save`), a Cypher `MATCH … SET` and a SQL `WITH … DELETE`; a `SELECT … FOR UPDATE` in the `bad` file, as a read; each page form; a Mockito `when(repo.findById(..))`; `Optional.map(..)` with a repository read in it; a read call in a file that doesn't import the library (`findMany` with no Prisma, `fetch_one` with no sqlx); `Object.groupBy(..)` in a file that imports Prisma; `AtomicUsize::load(Ordering::SeqCst)` in a file that uses Diesel; a call on a field of type `Repository` (bare), on a local of type `OrderRepository`, and of `getReferenceById`; a Rust `repo.find_commit(..)` in a loop; a `SELECT … FOR NO KEY UPDATE` in the `bad` file, as a read; `MATCH(n:Person)` and `(SELECT …)` in the `bad` file, as read texts; a Java method reference `orders::findById` in a stream `map` in the `bad` file; a read before the loop and its result used inside it. The `bad` files add a read inside a lambda inside a loop, a method reference in a stream `map`, a chain over many lines, and the two-statement JDBC, ADO.NET and rusqlite forms.
3. **D2's near misses** in `good`: a literal; a text block with no `.formatted`; text joined from constants in capitals; a name after `FROM`, `JOIN`, `INTO`, `UPDATE` and `TABLE`; a `sql` tagged template; C#'s `FromSql($"…")` and `ExecuteSqlInterpolated`; Rust's `sqlx::query!`; `logger.info("Select " + name)`; `executor.execute(task)`, `` child_process.exec(`create-react-app ${name}`) ``, `Task.Run(..)` and `cache.update("Updated " + key)`; a `@Query` annotation that joins constants; a text built in a variable (missed by design, so a change that starts flagging it is noticed). The `bad` files add `` String.raw`SELECT … ${id}` ``, `EXEC` and `EXECUTE`.
4. **D3's near misses** in `good`: each "Not flagged" row of its table; a bounded path inside a text block; a path inside `shortestPath(..)`; `[*1..$depth]`; the regex `"(\\d+)-[*+]"`.
5. **`proctor check`** with each rule `required`, on a copy of its `bad` file, reports every marked line with the rule's words and exits 1. On the `good` file it reports nothing.
6. **One finding for one read.** In a loop, `sqlx::query("SELECT …").fetch_one(&pool)`, `em.createQuery("SELECT …").getResultList()` and the two-statement JDBC form each give one D1 finding, at the read.
7. **The pack.** `proctor explain database` lists D1, D2 and D3 with their recommended levels and editions. `proctor explain no-query-in-loop` prints `pack: database (edition 1); recommended level: flagged`, and ends with the shared section on the import gates, as does `proctor explain no-sql-string-concatenation`. `proctor packs` prints the `database` block in the order the packs were added, and its snapshot changes with the ticket that creates the pack. The editions test passes with `database` at 1, 2 and 3. `registry_problems` passes with the shared files in D1's folder.
8. **One list** (ticket 4, the second user of the shared file). A test removes one library from the shared file and sees both D1's and D2's examples fail. Ticket 2, which has no user yet, proves the merge with a unit test instead.
9. **proctor's own code** passes all three. proctor holds no database code, and D1 has no mark 3 in Rust, so its test git repositories (`repo.read(..)` in a loop) aren't reads. D3 reads Rust strings too: a proctor test that needs an unbounded Cypher path as data either reads it from the excluded examples folder or holds an `allow` with the reason, and the D3 ticket says which. The D3 ticket (#124) took a third way: the tests and the speed guard make each path at run time from two literals, a prefix and a range, so no literal of proctor's own code holds a whole path, and the paths that are written whole are in the examples folder.

The speed guard (`tests/rule_speed.rs`) reads the registry, so it covers the three rules with no edit. D3 runs a regex on every string literal, so the speed guard is the check that it stays cheap.

## Turning it on

- **In other repositories.** Upgrade proctor everywhere first: an older proctor stops on a `[packs]` line that names `database` (packs.md, "Pack names may not run ahead"). Then `data = { level = "report-only", reviewed = 3 }`, read the findings for about a week, and raise the level if fewer than one finding in ten is a false alarm.
- **In proctor's own repository.** After a release that holds the pack is installed, for the reason packs.md gives. With the answers of proof 9, it finds nothing.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **The `database` pack, and D1 `no-query-in-loop` with mark 3,** in Java, TypeScript, TSX and C#. The pack's entry in `PACKS`, its block in `proctor packs` and its snapshot, `proctor explain database`. D1's loop and lambda shapes, the header rule, one finding per chain, the page forms that a repository read can carry (`PageRequest.of(..)`, an object with a `skip` or `offset` key), the Mockito exclusion, and mark 3 built with `imported`. The engine change of `call_of_method_word` for Java, C# and Rust, with its unit tests (§ D1, "One read, one finding"). D1 claims no Rust yet: Rust has no mark 3, so its Rust pattern arrives with mark 2 in ticket 3. The changelog entry, with a `### Consumer impact` line: nothing changes until a repository switches `database` on, and every proctor that reads the repository (hooks and CI) must be upgraded before the `[packs]` line names it | none open: packs and the pattern engine are done |
| 2 | **The shared import gates.** The engine part that question 6 picks, with a unit test of the merge (a shared entry used by a rule, a clash, a shared file that doesn't parse and the error that names it); the files `src/rules/no_query_in_loop/imports/<language>.yml` with one `utils` entry for each library; the shared explanation section `imports.md` | 1: the folder `src/rules/no_query_in_loop/` must belong to a rule, or `registry_problems` and the `bad` example lookup of `tests/agent_and_sarif.rs` fail |
| 3 | **D1's mark 2, the libraries' read calls,** in all five languages, Rust included, the read text with its write words, and the page forms that ride on a library read: text with `OFFSET`, `FETCH NEXT` or `LIMIT` and a parameter, `setFirstResult(..)`, `Skip(..)`, TypeORM's `.skip(..)` and Diesel's `.offset(..)` | 1, 2 |
| 4 | **D2 `no-sql-string-concatenation`,** edition 2, in all five, with the text calls of mark 1. Proof 8: the shared file's second user is here | 1, 2, 3 |
| 5 | **D3 `no-unbounded-variable-length-path`,** edition 3, in all five. It needs no list | 4: edition 3 needs edition 2 to exist |
| 6 | **proctor's own repository** switches `database` on | a release that holds 1 to 5, installed |

**Tickets 1 to 3 land in one run, and in one release.** The release that first holds D1 holds all of its marks and all its languages, so each gets the trial of a new rule. If a release is cut between tickets 1 and 3, two things follow. Rust joins D1 as a later language, so ticket 3 must add a `LanguageEdition` to D1's `later_languages` and a pack edition for it, as [Java imports](java-imports.md) did for the `layers` pack. And mark 2 arrives in the other four languages as a new form at `flagged`, with no trial (packs.md, "The promise, exactly"). So the coordinator merges tickets 1 to 3 in one delegate run, and cuts no release between them.

No ticket needs a new dependency. A ticket that finds it wants one stops and reports.

The coordinator makes these edits when the design is accepted:

- **[Packs](packs.md).** § Not in this design names `database` with a link here, beside `layers`.
- **[Limits, flags and sleeps](limits-flags-and-sleeps.md).** § Not in this design says that database queries without a page size, and retries without a maximum, "depend on the library, so they need a per-repository list". The line becomes: "R7 for database queries without a page size, and retries without a maximum. Both are still out. The list of database calls that [data access](data-access.md) needed is built into proctor, one entry per library, as R7b's is."
- **[Pattern rules](pattern-rules.md).** "as D1 already rules", in § A deliberate exception, means an earlier decision, not this D1. It becomes "as the agent format's design rules", so the two don't meet.

## Not in this design

- **Writes in a loop, and batch writes.**
- **A `found` line that counts the files that import a library on the list.** It would tell a maintainer whether the pack has anything to find. It's a nice extra, not a need.
- **A repository's own additions to the list.** That's a configuration table, and question 5 says why not yet.
- **Page sizes and `LIMIT`.** No book in the findings states an "always page" rule for queries.
- **Gremlin, and the other data candidates** (a wall clock to measure time, an ignored row count on an optimistic lock, a timestamp as the lock, an unanchored `MATCH`). Each was weaker in the findings than these three.
- **Python.** All three rules fit Python (a call of `cursor.execute(f"…")`, a loop over `session.get(..)`), and wait for Python support.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **A new pack, `database`, not `core`?** Recommended: `database`, for the reasons in § The `database` pack. Other choices: `core`, which puts these rules on trial in front of every repository with no database; or two packs, `sql` (D1, D2) and `graph` (D3), which makes a pack of one rule.
2. **D2's slug.** Slugs are permanent, and `no-sql-string-concatenation` says less than D2 checks: it covers Cypher too, and interpolation and format calls, not only `+`. Recommended: keep it, because "SQL string concatenation" is the name people know the mistake by, and the explanation says what it covers. Other choice: a name that says it all, such as `no-query-text-from-values`.
3. **The recommended levels: all three `flagged`?** A recommended level never changes, so this is the one chance.
   - D1: 3 of 23 production findings on the monorepo were false alarms, above the bar of one in ten.
   - D2: the books give "a good rule of thumb", for speed, and Wagner's "very dangerous" doesn't argue injection in the quoted text. The monorepo has no production finding, and the name exemption was chosen on the same sample it cleaned. The security case is general knowledge, not book backing, so `required` is not backed. If the maintainer wants it higher, the evidence to ask for is a count on a second codebase with hand-written SQL in production code.
   - D3: no real code has been measured, and Gosnell names development and exploration as fine, which test data at `required` would fail. Other choice: `required` for D3, as R7b is; but R7b rests on library defaults read from the library source, and D3 has no such fact.
4. **Mark 3, as redesigned?** It now needs a field declared with a repository's type name (a prefix before `Repository`, `Repo` or `Dao`, or a generic `Repository<…>`), a method from a fixed list, and no Rust. So a git `repo`, a bare `Repository`, a local fake and `getReference…` don't count. Recommended: yes. Other choices: drop mark 3, and D1 then finds none of the monorepo's 23 production findings, because services call repositories, not libraries; or keep Rust in with the same type test, with no evidence either way.
5. **The list built into proctor, not kept per repository?** The limits design said database rules would need a per-repository list. A built-in list, as R7b's, needs no configuration, so the pack needs nothing, and every repository gets the same reviewed list. A repository's own wrapper is missed, unless it's a repository field. Recommended: built in. Other choice: a `[data]` table of extra call names, which is a new configuration table (proctor's own repository can use it only after a release, and it's a list that proctor can't check), for a later design if users ask.
6. **How the shared import gates join each rule's YAML.** Recommended: a small engine change, a `shared_utils: Option<SharedUtils>` field on `LanguagePattern`, where `SharedUtils` holds the file's path and its text (`include_str!` gives only the text, so `rule.rs` writes the path beside it). `compile()` merges the file's `utils` into the rule's own, and an error names the path when an entry clashes or the file doesn't parse. Its cost is mechanical: every existing `LanguagePattern` gains `shared_utils: None`. Other choice: join the texts with `concat!` and `include_str!` in `rule.rs`, which needs no engine change, but works only if each rule's YAML ends with its own `utils:` key at the right indent, and a mistake shows as a confusing parse error. Either way the file stays in D1's folder, where `registry_problems` doesn't look.
7. **D3 reads every string literal, not only the text of a Cypher call?** Cypher often lives in a constant or an annotation, away from its call, and the path shape is distinctive enough to stand alone. The cost: it also reads test data, proctor's own included (proof 9). Recommended: every literal. Other choice: only the text of a call on a Cypher list and of a `@Query` annotation, which misses a query kept in a constant.
8. **D2's text built in a variable in the same block** (`String sql = "SELECT … " + id; stmt.executeQuery(sql);`)? It's likely a common form in real code, and ast-grep can match a name to its declaration in one block. Reassignments and builders stay missed. Recommended: later, as a new form, after the first form has run on real repositories. It arrives at `flagged`, so it fails no build. Other choice: in ticket 4 from the start.
9. **D2 skips constants in capitals and names after `FROM`, `JOIN`, `INTO`, `UPDATE` and `TABLE`?** Both are conventions, and each can hide a real case: a capitals name that isn't a constant, and a table name a user chose. Recommended: yes, both. Other choice: flag them, and leave them to `allow`.
10. **D1 counts only calls that run a read?** Not a prepare call, not a write, and not a Cypher or SQL text with a write word. Recommended: yes, as the books' rule says. Other choices: count a prepare call in a loop as a case of its own, with its own words; or count reads and writes, with a fix that names batch writes, which goes past the books.
11. **Tickets 1 to 3 in one run and one release?** Recommended: yes, so mark 2 and D1's Rust get the trial of a new rule, not the "new form" and "later language" paths. Other choices: merge them into one ticket, which makes it too large for one context; or allow a release between them, and add the `LanguageEdition` for Rust in ticket 3.
12. **Advice for test code.** 6 of D1's 29 findings and all 7 of D2's were in test code. `check.exclude` would remove test files from every rule, not only these. Recommended: say nothing beyond the named false alarms: the test findings are cheap to fix, and a repository that disagrees can lower these rules in `[rules]`. Other choice: advise `check.exclude` for test folders in the explanations.
