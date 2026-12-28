## Which files a database library counts in

proctor can't see types, so it can't tell a database call from any other call with the same name. Names such as `execute`, `run` and `query` are common in code that has nothing to do with a database. So a call of a database library counts only in a file that imports that library. The list of libraries is built into proctor, and a library that isn't on it is missed.

| Language | Libraries | A library counts in a file that has | Not counted |
|---|---|---|---|
| Java | JDBC (`java.sql`), Spring JDBC (`org.springframework.jdbc`), JPA and Hibernate (`jakarta.persistence`, `javax.persistence`, `org.hibernate`), the Neo4j driver (`org.neo4j.driver`) | an `import` of a name in the library's package or a package below it: one type, an on-demand `.*`, or an `import static` | a fully qualified name in the code with no import; a class in the same package |
| C# | ADO.NET (`System.Data`, `System.Data.SqlClient`, `Microsoft.Data.SqlClient`, `Microsoft.Data.Sqlite`, `Npgsql`, `MySqlConnector`), Dapper (`Dapper`), EF Core (`Microsoft.EntityFrameworkCore`), the Neo4j driver (`Neo4j.Driver`) | a `using` directive in the file for the library's namespace or a namespace below it: `using X;`, `using static X.Y;`, `using A = X.Y;`, and `global using` in this file | a `global using` in another file, and the `<Using>` items and implicit usings of a project file: they're outside the one file that a rule reads |
| TypeScript and TSX | `pg`, `mysql2`, `better-sqlite3`, `knex`, Prisma (`@prisma/client`), TypeORM (`typeorm`), Sequelize (`sequelize`), `neo4j-driver` | `import … from "<module>"` or `"<module>/…"`, `import type …`, `import x = require("<module>")`, or a `const`, `let` or `var x = require("<module>")` outside any function | a dynamic `import()`; a client that the project's own module creates and exports, such as a TypeORM `DataSource` module or a Sequelize model file |
| Rust | `sqlx`, `postgres` and `tokio_postgres`, `rusqlite`, Diesel (`diesel`), `neo4rs` | `use <crate>::…` (grouped, `pub use`, or with a leading `::`), `use <crate>;`, `extern crate <crate>`, or any path in the file that starts with `<crate>::`, such as `sqlx::query(..)` | a crate renamed in `Cargo.toml` |

**Prisma's calls** also count, with no import, on a chain that starts at a name `prisma` or `this.prisma`, such as `this.prisma.order.findMany(..)`. An injected `PrismaService` is usually imported from the project's own module, and `prisma` is the client's name in Prisma's own documentation. No other library counts without its import.

In a .NET 6 or later project that keeps its usings in one file, a library's calls are missed in the other files.
