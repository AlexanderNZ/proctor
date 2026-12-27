# no-sql-string-concatenation (D2)

A query text built from values is compiled again on every call, and a value in it can change what the query does.

## What it catches

The text of a database call that is built from a value, in place, in the call. The text has to start with a statement keyword: `SELECT`, `WITH`, `INSERT`, `UPDATE`, `DELETE`, `MERGE`, `EXEC`, `EXECUTE`, `CALL`, `MATCH`, `OPTIONAL MATCH`, `CREATE`, `UNWIND` or `RETURN`, in any letter case, after white space and an optional `(`, and followed by white space, `(`, `*` or the end of the text. So `"SELECT … WHERE id = " + id` is a finding, and `"Selected " + name` is not. The rule covers Cypher as well as SQL, and interpolation and format calls as well as `+`.

**A text call** is a call on a database library's list that gives the database its query text. It counts only in a file that imports the library (see "Which files a database library counts in" below). The rule reads the first argument of each call in the table:

| Language | Library | The text calls |
|---|---|---|
| Java | JDBC | `executeQuery`, `executeUpdate`, `executeLargeUpdate`, `execute`, `addBatch`, `prepareStatement`, `prepareCall` |
| Java | Spring JDBC | `query`, `queryForObject`, `queryForList`, `queryForMap`, `queryForRowSet`, `queryForStream`, `update`, `batchUpdate`, `execute`, `sql` |
| Java | JPA and Hibernate | `createQuery`, `createNativeQuery` |
| Java | Neo4j driver | `run`, `executableQuery` |
| C# | ADO.NET | the first argument of `new <Name>Command(..)`, where the name of the type ends in `Command`; the value of `<x>.CommandText = ..` |
| C# | Dapper | `Query`, `QueryFirst`, `QueryFirstOrDefault`, `QuerySingle`, `QuerySingleOrDefault`, `QueryMultiple`, `Execute`, `ExecuteScalar`, `ExecuteReader`, each also with `Async` and with a type argument such as `Query<Order>` |
| C# | EF Core | `FromSqlRaw`, `ExecuteSqlRaw`, `ExecuteSqlRawAsync`, `SqlQueryRaw` |
| C# | Neo4j.Driver | `Run`, `RunAsync`, `ExecutableQuery` |
| TypeScript and TSX | `pg` | `query` |
| TypeScript and TSX | `mysql2` | `query`, `execute` |
| TypeScript and TSX | `better-sqlite3` | `prepare`, `exec` |
| TypeScript and TSX | `knex` | `raw` |
| TypeScript and TSX | Prisma | `$queryRawUnsafe`, `$executeRawUnsafe` |
| TypeScript and TSX | TypeORM | `query` |
| TypeScript and TSX | Sequelize | `query` |
| TypeScript and TSX | `neo4j-driver` | `run`, `executeQuery` |
| Rust | sqlx | `query`, `query_as`, `query_scalar`, `raw_sql` |
| Rust | `postgres`, `tokio_postgres` | `query`, `query_one`, `query_opt`, `query_raw`, `execute`, `prepare`, `batch_execute`, `simple_query` |
| Rust | rusqlite | `execute`, `execute_batch`, `prepare`, `prepare_cached`, `query_row` |
| Rust | Diesel | `sql_query` |
| Rust | neo4rs | `query` |

A Rust name counts as a method, as a plain function, and after its crate's path, such as `sqlx::query`.

**Built in place** means one of these forms:

| Language | Flagged: a query text built with | Not flagged |
|---|---|---|
| Java | `+` (`"SELECT … WHERE id = " + id`); `String.format("SELECT …", ..)` and `MessageFormat.format(..)`; `"…".formatted(..)` on a string or a text block | a literal, or a text block with no `.formatted`; a `@Query("…" + CONDITION)` annotation, because Java allows only constants there and an annotation is not a call |
| C# | `+`; an interpolated string `$"SELECT … {id}"`, also `$@"…"`, `@$"…"` and a raw `$"""…"""`; `string.Format("SELECT …", ..)` and `String.Format(..)` | `FromSql($"…")`, `FromSqlInterpolated`, `ExecuteSql`, `ExecuteSqlInterpolated` and `SqlQuery`: they take a `FormattableString` and send each `{..}` as a parameter, and they are not on the list |
| TypeScript and TSX | `+`; a template literal with a `${..}`, untagged or with a tag that is not `sql` or `SQL`, such as ``String.raw`…` `` | a template tagged `sql` or `SQL` (also as a member, `Prisma.sql`), and Prisma's `` $queryRaw`…` `` and `` $executeRaw`…` ``: these tags get the values apart from the text, and their libraries send them as parameters |
| Rust | `format!("SELECT … {}", id)`, also behind `&` or `.as_str()`, and with a name in the braces (`{id}`) | `sqlx::query!("…")` and its family, which take a literal that the compiler checks; `concat!`, which joins literals |

A finding starts at the start of the built text (in Rust, at `format`), so an `allow` goes on the line above that line. For a text block or a raw string over many lines, that is the line where the text opens, not the line of the value. Its fingerprint holds the text.

### What is not a finding

- **Every part is a constant.** Each operand, interpolation or format argument is a literal, or a name in capitals (`TABLE`, `Orders.TABLE`, `MAX_ROWS`), which by the naming conventions of Java, TypeScript and Rust is a constant. Constants joined together are static SQL: the text is the same on every call. C# names its constants in PascalCase, so this does little there (see the false alarms).
- **The value stands where SQL wants a name.** An operand, interpolation or placeholder that comes straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` (`"SELECT count(*) FROM " + table`). A parameter can't hold a table or column name, so the fix doesn't apply there. In a format string (`String.format`, `string.Format`, `MessageFormat.format`, `.formatted`, `format!`), the rule judges the text as a whole: it is not a finding when each placeholder is straight after one of those words, or when no argument is a variable. A format string with a placeholder after `FROM` and an argument in capitals elsewhere is a finding, which is a false alarm that the rule can't tell apart.
- **The text doesn't start with a statement keyword,** or the call isn't on the list, or the file doesn't import the library: `logger.info("Select " + name)`, `executor.execute(task)`, `` child_process.exec(`create-react-app ${name}`) ``, `Task.Run(..)`, `cache.update("Updated " + key)`.
- **A value in a later argument,** such as the parameters of the call. Only the first argument is the text.

## Why it matters

Martin Fowler's *Patterns of Enterprise Application Architecture*, "Some Miscellaneous Points": "A good rule of thumb is to avoid using string concatenation to put together SQL queries." His reason is speed: "It's always worth making the effort to use static SQL that can be precompiled, rather than dynamic SQL that has to be compiled each time." Bill Wagner's *Effective C#*, Item 4: "Using string interpolation to create a SQL command is very dangerous", and "String interpolation *does not* create a parameterized SQL query."

The two reasons have the same fix. A constant text with parameters is prepared once and cached. And a value written into the text can change what the query does, which is the well-known injection risk; a value passed as a parameter can't.

## False alarms and what to do

- **A list of placeholders for `IN (..)`,** built from a count: `"… WHERE id IN (" + placeholders + ")"`. The text holds only `?` marks, but the rule can't see that. Answer: the library's own list parameter (Spring's named parameters expand a list for `IN (:ids)`, and PostgreSQL takes an array with `= ANY(?)`), or an `allow` that says the part holds only placeholders.
- **A column name, or a sort order,** from a fixed set, in a position the rule doesn't know (`ORDER BY " + column`). Answer: an `allow` that names the set the value comes from.
- **A C# constant in PascalCase,** such as `" WHERE status = " + Status.Active`. Answer: a parameter, which costs nothing here, or an `allow`.
- **A Cypher path bound built from a number,** such as `"…*1.." + depth + "]…"`. Cypher doesn't take a parameter as a path bound. Answer: an `allow` that says the value is a whole number.
- **Test code that writes a test value into the text.** It isn't a risk, but it's the same code the rule exists for, and the fix is cheap. Answer: the fix.

## What it misses, by design

- **Text built in a variable first.** `String sql = "SELECT … " + id; stmt.executeQuery(sql);`, `sql += " AND …"`, a `StringBuilder`. The call sees a name.
- **A value in a name in capitals that isn't a constant,** and a value placed after `FROM` that a user chose.
- **Text whose first part isn't a literal,** such as `columns + " FROM t"`.
- **Rust's `+`** (`"SELECT …".to_owned() + &id`), which is rare.
- **A library that is not on the list, and an import that the gate doesn't see** (below).
- **A text call inside a Rust macro call** such as `tokio::join!(..)`.
- **Text in a locale form,** such as `String.format(Locale.ROOT, "SELECT …", ..)`, where the literal is not the first argument.
