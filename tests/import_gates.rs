//! The import gates of the database libraries (docs/design/data-access.md, "The import gate"):
//! one shared file of `utils` for each language, in `src/rules/no_query_in_loop/imports/`. No rule
//! uses the gates yet, so these tests use each gate through a probe pattern, as a rule will: a
//! call of `probe` counts only where the gate lets it. Each import form that the design counts
//! has a case that must count, and each form that it doesn't count has a case that must not.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use proctor::language::Language;
use proctor::pattern::{LanguagePattern, OffendingCode, SharedUtils};
use proctor::rules::no_query_in_loop::rule::{
    CSHARP_IMPORTS, JAVA_IMPORTS, RUST_IMPORTS, TYPESCRIPT_IMPORTS,
};

/// One case: the gate, a source that calls `probe` once, and whether the call counts.
struct Case {
    gate: &'static str,
    source: &'static str,
    counts: bool,
}

const fn counts(gate: &'static str, source: &'static str) -> Case {
    Case {
        gate,
        source,
        counts: true,
    }
}

const fn not_counted(gate: &'static str, source: &'static str) -> Case {
    Case {
        gate,
        source,
        counts: false,
    }
}

/// The node kinds of the word `probe` in a call, for each language.
fn probe_kinds(language: Language) -> &'static str {
    match language {
        Language::Rust | Language::Java | Language::CSharp => "    - kind: identifier\n",
        Language::TypeScript | Language::Tsx => {
            "    - kind: identifier\n    - kind: property_identifier\n"
        }
    }
}

/// Each case whose `probe` call the gate counts or doesn't count against the case, one line each.
/// No line means every case passes.
fn wrong_cases(language: Language, shared: SharedUtils, cases: &[Case]) -> Vec<String> {
    cases
        .iter()
        .filter_map(|case| {
            let yaml = format!(
                "rule:\n  any:\n{}  regex: '^probe$'\n  matches: {}\n",
                probe_kinds(language),
                case.gate
            );
            let pattern = LanguagePattern {
                language,
                yaml: Box::leak(yaml.into_boxed_str()),
                offending_code: OffendingCode::Matched,
                shared_utils: Some(shared),
            }
            .compile()
            .unwrap();
            let found = pattern.find(case.source).len();
            assert!(
                found <= 1,
                "{}: more than one probe in {:?}",
                case.gate,
                case.source
            );
            let counted = found == 1;
            (counted != case.counts).then(|| {
                format!(
                    "{} {}: the probe {} in {:?}",
                    language.name(),
                    case.gate,
                    if counted { "counts" } else { "doesn't count" },
                    case.source
                )
            })
        })
        .collect()
}

#[test]
fn a_java_gate_counts_an_import_of_its_package_or_below_and_nothing_else() {
    let cases = [
        counts(
            "gate-jdbc",
            "import java.sql.Connection;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-jdbc",
            "import java.sql.*;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-jdbc",
            "import static java.sql.Types.INTEGER;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-spring-jdbc",
            "import org.springframework.jdbc.core.JdbcTemplate;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-spring-jdbc",
            "import org.springframework.jdbc.core.simple.*;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-jpa",
            "import jakarta.persistence.EntityManager;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-jpa",
            "import javax.persistence.EntityManager;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-jpa",
            "import org.hibernate.Session;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-neo4j-driver",
            "import org.neo4j.driver.Driver;\nclass A { void f() { probe(); } }\n",
        ),
        counts(
            "gate-neo4j-driver",
            "import static org.neo4j.driver.Values.parameters;\nclass A { void f() { probe(); } }\n",
        ),
        // A fully qualified name in the code with no import, and no import at all.
        not_counted(
            "gate-jdbc",
            "class A { void f(java.sql.Connection c) { probe(); } }\n",
        ),
        not_counted(
            "gate-jdbc",
            "package java.sql;\nclass A { void f() { probe(); } }\n",
        ),
        // A package whose name only starts with the library's package.
        not_counted(
            "gate-jdbc",
            "import java.sqlx.Connection;\nclass A { void f() { probe(); } }\n",
        ),
        not_counted(
            "gate-spring-jdbc",
            "import org.springframework.jdbcx.Template;\nclass A { void f() { probe(); } }\n",
        ),
        not_counted(
            "gate-jpa",
            "import org.hibernatex.Session;\nclass A { void f() { probe(); } }\n",
        ),
        not_counted(
            "gate-neo4j-driver",
            "import org.neo4j.drivers.Driver;\nclass A { void f() { probe(); } }\n",
        ),
        // Another library's import.
        not_counted(
            "gate-jdbc",
            "import org.neo4j.driver.Driver;\nclass A { void f() { probe(); } }\n",
        ),
        not_counted(
            "gate-jpa",
            "import java.sql.Connection;\nclass A { void f() { probe(); } }\n",
        ),
    ];

    let wrong = wrong_cases(Language::Java, JAVA_IMPORTS, &cases);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_csharp_gate_counts_a_using_directive_of_its_namespace_or_below_in_the_file_and_nothing_else() {
    let cases = [
        counts(
            "gate-ado-net",
            "using System.Data;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using System.Data.SqlClient;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using Microsoft.Data.SqlClient;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using Microsoft.Data.Sqlite;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using Npgsql;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using MySqlConnector;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ado-net",
            "using Db = Npgsql.NpgsqlConnection;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-dapper",
            "using Dapper;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-dapper",
            "using static Dapper.SqlMapper;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-dapper",
            "global using Dapper;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ef-core",
            "using Microsoft.EntityFrameworkCore;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-ef-core",
            "namespace N { using Microsoft.EntityFrameworkCore; class A { void F() { probe(); } } }\n",
        ),
        counts(
            "gate-neo4j-driver",
            "using Neo4j.Driver;\nclass A { void F() { probe(); } }\n",
        ),
        counts(
            "gate-neo4j-driver",
            "namespace N;\nusing Neo4j.Driver;\nclass A { void F() { probe(); } }\n",
        ),
        // A fully qualified name in the code with no using directive.
        not_counted(
            "gate-dapper",
            "class A { void F() { Dapper.SqlMapper.Query(c, q); probe(); } }\n",
        ),
        // A namespace whose name only starts with the library's namespace.
        not_counted(
            "gate-dapper",
            "using DapperExtensions;\nclass A { void F() { probe(); } }\n",
        ),
        not_counted(
            "gate-ado-net",
            "using System.DataAnnotations;\nclass A { void F() { probe(); } }\n",
        ),
        not_counted(
            "gate-ado-net",
            "using NpgsqlTypes2;\nclass A { void F() { probe(); } }\n",
        ),
        not_counted(
            "gate-ef-core",
            "using Microsoft.EntityFrameworkCoreX;\nclass A { void F() { probe(); } }\n",
        ),
        not_counted(
            "gate-neo4j-driver",
            "using Neo4j.Drivers;\nclass A { void F() { probe(); } }\n",
        ),
        // An alias whose own name is the library's name.
        not_counted(
            "gate-dapper",
            "using Dapper = Other.Mapper;\nclass A { void F() { probe(); } }\n",
        ),
        // Another library's using directive.
        not_counted(
            "gate-dapper",
            "using Npgsql;\nclass A { void F() { probe(); } }\n",
        ),
    ];

    let wrong = wrong_cases(Language::CSharp, CSHARP_IMPORTS, &cases);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The cases of the TypeScript gates. TSX shares the file, so each case runs in both.
const TYPESCRIPT_CASES: &[Case] = &[
    counts(
        "gate-pg",
        "import { Pool } from \"pg\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-pg",
        "import pg from 'pg';\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-pg",
        "import type { PoolClient } from \"pg\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-pg",
        "import pg = require(\"pg\");\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-pg",
        "const { Pool } = require(\"pg\");\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-mysql2",
        "import mysql from \"mysql2/promise\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-mysql2",
        "let mysql = require('mysql2');\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-better-sqlite3",
        "import Database from \"better-sqlite3\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-better-sqlite3",
        "var Database = require(\"better-sqlite3\");\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-knex",
        "import knex from \"knex\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-prisma",
        "import { PrismaClient } from \"@prisma/client\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-typeorm",
        "import { Repository } from \"typeorm\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-sequelize",
        "import { Sequelize } from \"sequelize\";\nfunction f() { probe(); }\n",
    ),
    counts(
        "gate-neo4j-driver",
        "import neo4j from \"neo4j-driver\";\nfunction f() { probe(); }\n",
    ),
    // Prisma's qualifier: a chain that starts at `prisma` or `this.prisma`, with no import.
    counts("gate-prisma", "function f() { prisma.order.probe(); }\n"),
    counts(
        "gate-prisma",
        "class S { f() { return this.prisma.order.probe({}); } }\n",
    ),
    counts(
        "gate-prisma",
        "async function f() { await prisma.order.probe(); }\n",
    ),
    not_counted("gate-prisma", "function f() { db.order.probe(); }\n"),
    not_counted(
        "gate-prisma",
        "function f() { prismaClient.order.probe(); }\n",
    ),
    // A call that is only an argument of a `prisma` chain is not on the chain.
    not_counted(
        "gate-prisma",
        "function f() { prisma.order.create(other.probe()); }\n",
    ),
    // The qualifier is Prisma's only: no other library has one.
    not_counted("gate-typeorm", "function f() { prisma.order.probe(); }\n"),
    // A dynamic `import()`, and a `require` inside a function.
    not_counted(
        "gate-pg",
        "async function f() { const pg = await import(\"pg\"); probe(); }\n",
    ),
    not_counted(
        "gate-pg",
        "function f() { const pg = require(\"pg\"); probe(); }\n",
    ),
    not_counted(
        "gate-pg",
        "const db = (() => { const pg = require(\"pg\"); return pg; })();\nfunction f() { probe(); }\n",
    ),
    // A module whose name only starts with the library's name, and a string that is not a module.
    not_counted(
        "gate-pg",
        "import pgp from \"pg-promise\";\nfunction f() { probe(); }\n",
    ),
    not_counted(
        "gate-knex",
        "import x from \"knexfile\";\nfunction f() { probe(); }\n",
    ),
    not_counted(
        "gate-pg",
        "const name = \"pg\";\nfunction f() { probe(); }\n",
    ),
    not_counted(
        "gate-pg",
        "const pool = connect(\"pg\");\nfunction f() { probe(); }\n",
    ),
    // Another library's import.
    not_counted(
        "gate-pg",
        "import { DataSource } from \"typeorm\";\nfunction f() { probe(); }\n",
    ),
];

#[test]
fn a_typescript_gate_counts_an_import_of_its_module_or_below_and_nothing_else() {
    let wrong = wrong_cases(Language::TypeScript, TYPESCRIPT_IMPORTS, TYPESCRIPT_CASES);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_tsx_gate_counts_an_import_of_its_module_or_below_and_nothing_else() {
    let wrong = wrong_cases(Language::Tsx, TYPESCRIPT_IMPORTS, TYPESCRIPT_CASES);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_rust_gate_counts_a_use_of_its_crate_or_a_path_from_it_and_nothing_else() {
    let cases = [
        counts("gate-sqlx", "use sqlx::query;\nfn f() { probe(); }\n"),
        counts(
            "gate-sqlx",
            "use sqlx::{query, Pool};\nfn f() { probe(); }\n",
        ),
        counts("gate-sqlx", "pub use sqlx::query;\nfn f() { probe(); }\n"),
        counts(
            "gate-sqlx",
            "pub(crate) use ::sqlx::query;\nfn f() { probe(); }\n",
        ),
        counts("gate-sqlx", "use sqlx::*;\nfn f() { probe(); }\n"),
        counts("gate-sqlx", "use sqlx;\nfn f() { probe(); }\n"),
        counts("gate-sqlx", "use sqlx as db;\nfn f() { probe(); }\n"),
        counts("gate-sqlx", "extern crate sqlx;\nfn f() { probe(); }\n"),
        counts(
            "gate-sqlx",
            "fn f() { sqlx::query(\"SELECT 1\"); probe(); }\n",
        ),
        counts("gate-sqlx", "fn f(pool: &sqlx::PgPool) { probe(); }\n"),
        counts(
            "gate-sqlx",
            "mod db { use sqlx::query; }\nfn f() { probe(); }\n",
        ),
        counts(
            "gate-postgres",
            "use postgres::Client;\nfn f() { probe(); }\n",
        ),
        counts(
            "gate-postgres",
            "use tokio_postgres::{Client, NoTls};\nfn f() { probe(); }\n",
        ),
        counts(
            "gate-rusqlite",
            "use rusqlite::Connection;\nfn f() { probe(); }\n",
        ),
        counts(
            "gate-diesel",
            "use diesel::prelude::*;\nfn f() { probe(); }\n",
        ),
        counts("gate-neo4rs", "use neo4rs::query;\nfn f() { probe(); }\n"),
        // A crate whose name only ends or starts with the library's name.
        not_counted("gate-sqlx", "use mysqlx::query;\nfn f() { probe(); }\n"),
        not_counted("gate-sqlx", "use sqlx_core::query;\nfn f() { probe(); }\n"),
        not_counted(
            "gate-postgres",
            "use postgres_types::ToSql;\nfn f() { probe(); }\n",
        ),
        not_counted(
            "gate-diesel",
            "extern crate diesel_migrations;\nfn f() { probe(); }\n",
        ),
        // A module of the crate's own with the library's name.
        not_counted(
            "gate-sqlx",
            "use crate::sqlx::query;\nfn f() { probe(); }\n",
        ),
        // The name alone, not as a path.
        not_counted("gate-rusqlite", "fn f(rusqlite: u8) { probe(); }\n"),
        // Another library's use.
        not_counted(
            "gate-sqlx",
            "use rusqlite::Connection;\nfn f() { probe(); }\n",
        ),
    ];

    let wrong = wrong_cases(Language::Rust, RUST_IMPORTS, &cases);

    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
