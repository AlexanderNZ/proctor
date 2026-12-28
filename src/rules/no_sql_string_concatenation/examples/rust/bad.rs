// Code that D2 no-sql-string-concatenation must flag. Each flagged line ends with the expect
// marker, and a finding starts where the built text starts: at `format`. This file is test data:
// it is not compiled.

use diesel::prelude::*;
use neo4rs::{query, Graph};
use postgres::Client;
use rusqlite::Connection;
use sqlx::PgPool;

// sqlx: each text call of the crate, as a path, as a plain function and with type arguments.
fn sqlx_calls(pool: &PgPool, id: i64) {
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::query_as::<_, Order>(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::query_scalar(&format!("SELECT count(*) FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::raw_sql(&format!("DELETE FROM orders WHERE id = {}", id)); // proctor: expect
}

// `postgres` and `tokio_postgres`: each text call of the crates, as a method.
fn postgres_calls(client: &mut Client, id: i64) {
    client.query(&format!("SELECT * FROM orders WHERE id = {}", id), &[]); // proctor: expect
    client.query_one(&format!("SELECT * FROM orders WHERE id = {}", id), &[]); // proctor: expect
    client.query_opt(&format!("SELECT * FROM orders WHERE id = {}", id), &[]); // proctor: expect
    client.query_raw(&format!("SELECT * FROM orders WHERE id = {}", id), params); // proctor: expect
    client.execute(&format!("DELETE FROM orders WHERE id = {}", id), &[]); // proctor: expect
    client.prepare(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    client.batch_execute(&format!("DELETE FROM orders WHERE id = {}", id)); // proctor: expect
    client.simple_query(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
}

// rusqlite: each text call of the crate, as a method.
fn rusqlite_calls(conn: &Connection, id: i64) {
    conn.execute(&format!("DELETE FROM orders WHERE id = {}", id), []); // proctor: expect
    conn.execute_batch(&format!("DELETE FROM orders WHERE id = {}", id)); // proctor: expect
    conn.prepare(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    conn.prepare_cached(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    conn.query_row(&format!("SELECT * FROM orders WHERE id = {}", id), [], map_order); // proctor: expect
}

// Diesel and neo4rs: the text call of each crate, as a path and as a plain function.
fn graph_and_diesel_calls(conn: &mut PgConnection, name: &str) {
    diesel::sql_query(&format!("SELECT * FROM orders WHERE name = '{}'", name)); // proctor: expect
    sql_query(&format!("SELECT * FROM orders WHERE name = '{}'", name)); // proctor: expect
    query(&format!("MATCH (p:Person {{name: '{}'}}) RETURN p", name)); // proctor: expect
    neo4rs::query(&format!("MERGE (p:Person {{name: '{}'}})", name)); // proctor: expect
}

// The other statement keywords of the list, in any letter case, and after white space and a
// bracket.
fn statement_keywords(pool: &PgPool, id: i64) {
    sqlx::query(&format!("WITH t AS (SELECT 1) SELECT * FROM t WHERE id = {}", id)); // proctor: expect
    sqlx::query(&format!("EXEC archive_order {}", id)); // proctor: expect
    sqlx::query(&format!("EXECUTE archive_order {}", id)); // proctor: expect
    sqlx::query(&format!("exec archive_order {}", id)); // proctor: expect
    sqlx::query(&format!("  select * from orders where id = {}", id)); // proctor: expect
    sqlx::query(&format!("(SELECT id FROM orders) UNION (SELECT id FROM old WHERE a = {})", id)); // proctor: expect
    sqlx::query(&format!("SELECT*FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::query(&format!("CALL archive({})", id)); // proctor: expect
    sqlx::query(&format!("UNWIND {} AS n RETURN n", id)); // proctor: expect
}

// The forms of built text: `format!` behind `&`, behind `.as_str()` and with no wrapper, with
// arguments, with a name in the braces and with a raw string.
fn forms(pool: &PgPool, id: i64, table: &str) {
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::query(format!("SELECT * FROM orders WHERE id = {}", id).as_str()); // proctor: expect
    sqlx::query(format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {id}")); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {id:?}")); // proctor: expect
    sqlx::query(&format!(r#"SELECT * FROM orders WHERE name = "{}""#, id)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM {} WHERE id = {}", table, id)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM {table} WHERE id = {id}")); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {} AND open = {}", id, 1)); // proctor: expect
    sqlx::query(&std::format!("SELECT * FROM orders WHERE id = {}", id)); // proctor: expect
}

// A value that is not a name: a field, a call, a conversion.
fn kinds_of_value(pool: &PgPool, order: &Order) {
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", order.id)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", order.id())); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", order.id + 1)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", i64::from(order.small))); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE id = {}", ids[0])); // proctor: expect
}

// A table name beside a value: the value is still a finding. A name in lower case is not a
// constant, and a name after `WHERE` is not a name position.
fn value_beside_a_name(pool: &PgPool, table: &str, id: i64) {
    sqlx::query(&format!("SELECT * FROM {} WHERE id = {}", table, id)); // proctor: expect
    sqlx::query(&format!("SELECT * FROM orders WHERE {} = 1", table)); // proctor: expect
}
