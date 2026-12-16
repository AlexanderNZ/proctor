// A comment that holds `use sqlx::Pool;` is not an import.
use crate::sqlx::helper;
use serde::Serialize;
use sqlx; // proctor: expect
use sqlx::postgres::PgPool; // proctor: expect
use tokio_util::codec::Framed;
use {
    std::fmt,
    sqlx::Row, // proctor: expect
};

const NOTE: &str = "use sqlx::Pool;";

pub fn load(pool: &PgPool) {
    let sqlx = 1;
    let rows = sqlx::query("select 1"); // proctor: expect
    let id = ::sqlx::query_scalar("select 2"); // proctor: expect
    sqlx::query!("select 3"); // proctor: expect
}

// The path inside the brackets of a derive is loose tokens, so it is not read.
#[derive(sqlx::FromRow)]
pub struct Order {
    pub id: u64,
}
