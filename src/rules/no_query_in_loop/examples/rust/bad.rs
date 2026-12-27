// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

use diesel::prelude::*;
use futures::stream;
use neo4rs::{query, Graph};
use postgres::Client;
use rusqlite::Connection;
use sqlx::PgPool;

fn sqlx_reads(ids: &[i64], pool: &PgPool) {
    for id in ids {
        sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
        sqlx::query("SELECT * FROM orders").fetch_all(pool); // proctor: expect
        sqlx::query("SELECT * FROM orders").fetch_optional(pool); // proctor: expect
        sqlx::query_as::<_, Order>("SELECT * FROM orders").fetch(pool); // proctor: expect
        sqlx::query_scalar(ORDERS).fetch_one(pool); // proctor: expect
    }
}

fn postgres_reads(ids: &[i64], client: &mut Client) {
    for id in ids {
        client.query("SELECT * FROM orders", &[]); // proctor: expect
        client.query_one("SELECT * FROM orders", &[]); // proctor: expect
        client.query_opt("SELECT * FROM orders", &[]); // proctor: expect
        client.query_raw("SELECT * FROM orders", params); // proctor: expect
    }
}

fn rusqlite_reads(ids: &[i64], conn: &Connection, stmt: &mut Statement) {
    for id in ids {
        conn.query_row("SELECT * FROM orders", [], |row| row.get(0)); // proctor: expect
        stmt.query_map([], |row| row.get(0)); // proctor: expect
        stmt.query_and_then([], |row| row.get(0)); // proctor: expect
    }
}

fn diesel_reads(ids: &[i64], conn: &mut PgConnection) {
    for id in ids {
        orders::table.load(conn); // proctor: expect
        orders::table.filter(orders::id.eq(id)).get_result(conn); // proctor: expect
        orders::table.filter(orders::id.eq(id)).get_results(conn); // proctor: expect
        orders::table.filter(orders::id.eq(id)).first(conn); // proctor: expect
    }
}

async fn neo4rs_reads(ids: &[i64], graph: &Graph) {
    for id in ids {
        graph.execute(query("MATCH (o:Order) RETURN o")).await; // proctor: expect
        graph.run(query("MATCH (o:Order) RETURN o")).await; // proctor: expect
        graph.execute(query("MATCH (o:Order {id: $id}) RETURN o").param("id", *id)).await; // proctor: expect
    }
}

// The loops: the body of `for`, `while`, `while let` and `loop`, at any depth.
fn loops(ids: &[i64], pool: &PgPool, mut cursor: Cursor) {
    for id in ids {
        sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
    }
    let mut n = 0;
    while n < 10 {
        sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
        n += 1;
    }
    while let Some(id) = cursor.next() {
        sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
    }
    loop {
        sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
        break;
    }
    for group in groups {
        for id in group {
            if id > 0 {
                sqlx::query("SELECT * FROM orders").fetch_one(pool); // proctor: expect
            }
        }
    }
}

// The closures that iterate: `map`, `for_each` and `then` in a chain that starts with `.iter()`,
// `.into_iter()`, `.iter_mut()` or `stream::iter(..)`.
async fn closures(ids: Vec<i64>, pool: &PgPool) {
    ids.iter().map(|id| sqlx::query("SELECT * FROM orders").fetch_one(pool)).count(); // proctor: expect
    ids.clone().into_iter().for_each(|id| { sqlx::query("SELECT * FROM orders").fetch_one(pool); }); // proctor: expect
    ids.clone().iter_mut().map(|id| sqlx::query("SELECT * FROM orders").fetch_one(pool)).count(); // proctor: expect
    stream::iter(ids).then(|id| async move { sqlx::query("SELECT * FROM orders").fetch_one(pool).await }); // proctor: expect
    ids.iter().filter(|id| **id > 0).map(|id| sqlx::query("SELECT * FROM orders").fetch_one(pool)).count(); // proctor: expect
}

// The two-statement form: the read is the call that runs the statement, once.
fn prepare_then_run(ids: &[i64], conn: &Connection) {
    for id in ids {
        let mut stmt = conn.prepare("SELECT * FROM orders WHERE id = ?1")?;
        stmt.query_map([id], |row| row.get(0)); // proctor: expect
    }
}

// A chain gives one finding, at its read, also over many lines.
fn chain_over_many_lines(ids: &[i64], pool: &PgPool) {
    for id in ids {
        sqlx::query("SELECT * FROM orders WHERE id = $1")
            .bind(id)
            .fetch_one(pool); // proctor: expect
    }
}

// A lock is a read, and `MATCH(..)` and `(SELECT ..)` start with a keyword.
async fn texts_that_are_reads(ids: &[i64], client: &mut Client, graph: &Graph) {
    for id in ids {
        client.query("SELECT * FROM orders WHERE id = 1 FOR UPDATE", &[]); // proctor: expect
        client.query("SELECT * FROM orders WHERE id = 1 FOR NO KEY UPDATE", &[]); // proctor: expect
        client.query("(SELECT id FROM a) UNION (SELECT id FROM b)", &[]); // proctor: expect
        client.query("with t as (select 1) select * from t", &[]); // proctor: expect
        client.query(r#"SELECT * FROM "orders""#, &[]); // proctor: expect
        graph.run(query("MATCH(n:Person) RETURN n")).await; // proctor: expect
        graph.run(query("OPTIONAL MATCH (n:Person) RETURN n")).await; // proctor: expect
    }
}

// A page of one row is not a page: `LIMIT 1` takes a number, not a parameter.
fn limit_of_one_row(ids: &[i64], pool: &PgPool) {
    for id in ids {
        sqlx::query("SELECT * FROM orders LIMIT 1").fetch_one(pool); // proctor: expect
    }
}
