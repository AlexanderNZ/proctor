// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled. It uses Diesel and rusqlite, and does not use sqlx, `postgres` or neo4rs.

use diesel::prelude::*;
use rusqlite::Connection;
use std::sync::atomic::{AtomicUsize, Ordering};

// A read in the iterable of a `for`, or the condition of a `while`, is the header of the loop.
fn read_in_the_header(conn: &mut PgConnection, stmt: &mut Statement) {
    for order in orders::table.load::<Order>(conn) {
        handle(order);
    }
    while stmt.query_row([], |row| row.get::<_, bool>(0)) {
        shrink();
    }
}

// A statement made in a loop is not a read: the call that runs it is outside the loop.
fn prepare_in_the_loop(ids: &[i64], conn: &Connection) {
    let mut stmt = None;
    for id in ids {
        stmt = Some(conn.prepare("SELECT * FROM orders WHERE id = ?1"));
    }
    stmt.unwrap().query_map([], |row| row.get(0));
}

// Writes in a loop are not reads, whatever the name of the call.
fn writes_in_a_loop(ids: &[i64], conn: &Connection, stmt: &mut Statement) {
    for id in ids {
        conn.execute("INSERT INTO orders VALUES (?1)", [id]);
        conn.query_row("INSERT INTO orders VALUES (?1) RETURNING id", [id], |row| row.get(0));
        conn.query_row("WITH t AS (SELECT 1) DELETE FROM orders", [], |row| row.get(0));
        conn.query_row("UPDATE orders SET seen = 1 RETURNING id", [], |row| row.get(0));
        stmt.execute([id]);
    }
}

// A page at a time is the right way to walk a large table.
fn page_forms(conn: &Connection, db: &mut PgConnection, size: i64) {
    for page in 0..10 {
        conn.query_row("SELECT * FROM orders LIMIT ?1 OFFSET ?2", [size, page * size], |row| row.get(0));
        conn.query_row("SELECT * FROM orders ORDER BY id OFFSET ?1 ROWS FETCH NEXT ?2 ROWS ONLY", [page * size, size], |row| row.get(0));
        conn.query_row("SELECT * FROM orders LIMIT :size", [], |row| row.get(0));
        orders::table.limit(size).offset(page * size).load(db);
        orders::table
            .offset(page * size)
            .limit(size)
            .load(db);
    }
}

// `load` with an ordering is an atomic read, and `first` with no argument is a slice's.
fn atomics_and_slices(counter: &AtomicUsize, items: &[Order], ids: &[i64]) {
    for id in ids {
        counter.load(Ordering::SeqCst);
        counter.load(std::sync::atomic::Ordering::Relaxed);
        items.first();
    }
}

// The calls of a library that this file does not use are any other method.
async fn no_import_no_read(ids: &[i64], pool: &PgPool, client: &mut Client, graph: &Graph) {
    for id in ids {
        query("SELECT * FROM orders").fetch_one(pool);
        pool.fetch_all("SELECT * FROM orders");
        client.query("SELECT * FROM orders", &[]);
        graph.execute(query("MATCH (o:Order) RETURN o")).await;
    }
}

// A git repository read in a walk of history is not a database, and Rust has no repository read.
fn git_walk(ids: &[Oid], repo: &OrderRepository) {
    for id in ids {
        repo.find_commit(*id);
        repo.read(id);
    }
}

// A closure passed to a method that does not iterate, or in a chain with no iterator start.
fn closures_that_do_not_iterate(ids: &[i64], conn: &Connection, cell: Option<i64>) {
    cell.map(|id| conn.query_row("SELECT * FROM orders", [], |row| row.get(0)));
    futures::future::ready(1).then(|id| conn.query_row("SELECT * FROM orders", [], |row| row.get(0)));
}

// A read before the loop, and its result used inside it.
fn read_before_the_loop(ids: &[i64], conn: &Connection) {
    let found = conn.query_row("SELECT * FROM orders", [], |row| row.get(0));
    for id in ids {
        handle(&found, id);
    }
}

// A read outside any loop.
fn one(id: i64, conn: &Connection) {
    conn.query_row("SELECT * FROM orders WHERE id = ?1", [id], |row| row.get(0));
}
