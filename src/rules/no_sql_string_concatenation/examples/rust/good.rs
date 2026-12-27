// Code that D2 no-sql-string-concatenation must not flag: near misses. This file is test data: it
// is not compiled.

use neo4rs::{query, Graph};
use postgres::Client;
use sqlx::PgPool;

const TABLE: &str = "orders";
const MAX_ROWS: i64 = 100;

// A literal, and a literal with a parameter: the value goes in as a parameter.
fn parameters(pool: &PgPool, client: &mut Client, id: i64) {
    sqlx::query("SELECT * FROM orders WHERE id = 1");
    sqlx::query("SELECT * FROM orders WHERE id = $1").bind(id);
    client.query("SELECT * FROM orders WHERE id = $1", &[&id]);
    query("MATCH (p:Person {name: $name}) RETURN p").param("name", "x");
}

// `sqlx::query!` and its family take a literal that the compiler checks, and `concat!` joins
// literals.
fn compiled(pool: &PgPool, id: i64) {
    sqlx::query!("SELECT * FROM orders WHERE id = {}", id);
    sqlx::query_as!(Order, "SELECT * FROM orders WHERE id = $1", id);
    sqlx::query(concat!("SELECT * FROM orders ", "WHERE open = 1"));
}

// Each part is a constant: a literal, or a name in capitals alone or after a path.
fn constants(pool: &PgPool) {
    sqlx::query(&format!("SELECT * FROM {} LIMIT {}", TABLE, MAX_ROWS));
    sqlx::query(&format!("SELECT * FROM {TABLE} LIMIT {MAX_ROWS}"));
    sqlx::query(&format!("SELECT * FROM orders LIMIT {}", 10));
    sqlx::query(&format!("SELECT * FROM orders WHERE open = {}", true));
    sqlx::query(&format!("SELECT * FROM {} LIMIT {}", Orders::TABLE, Self::MAX_ROWS));
    sqlx::query(&format!("SELECT * FROM orders WHERE name = {}", "x"));
}

// A value straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` stands where SQL wants a
// name, and a parameter cannot go there.
fn names(pool: &PgPool, table: &str, other: &str) {
    sqlx::query(&format!("SELECT count(*) FROM {}", table));
    sqlx::query(&format!("SELECT count(*) FROM {table}"));
    sqlx::query(&format!("SELECT * FROM orders o JOIN {} ON o.id = 1", other));
    sqlx::query(&format!("select * from {} where open = 1", table));
    sqlx::query(&format!("INSERT INTO {} (id) VALUES (1)", table));
    sqlx::query(&format!("UPDATE {} SET open = 0", table));
    sqlx::query(&format!("CREATE TABLE {} (id int)", table));
    sqlx::query(&format!("SELECT * FROM {} JOIN {} ON 1 = 1", table, other));
    sqlx::query(&format!("SELECT * FROM {table} JOIN {other} ON 1 = 1"));
}

// The text does not start with a statement keyword, or the call is not on the list.
fn not_a_query(pool: &PgPool, client: &mut Client, name: &str, key: &str) {
    log::info!("{}", format!("Select {}", name));
    cache.update(&format!("Updated {}", key));
    sqlx::query(&format!("Selected {}", name));
    sqlx::query(&format!("Updated rows of {}", name));
    sqlx::query(&format!("Order {} found", name));
    sqlx::query(&format!("{} FROM orders", name));
    other.run(&format!("SELECT * FROM orders WHERE id = {}", name));
    sqlx::query("SELECT * FROM orders").bind(format!("SELECT {}", name));
    client.query("SELECT * FROM orders", &format!("SELECT {}", name));
}

// Text built in a variable first is missed, by design: the call sees a name.
fn built_in_a_variable(pool: &PgPool, id: i64) {
    let text = format!("SELECT * FROM orders WHERE id = {}", id);
    sqlx::query(&text);
    let joined = "SELECT * FROM orders WHERE id = ".to_owned() + &id.to_string();
    sqlx::query(&joined);
}
