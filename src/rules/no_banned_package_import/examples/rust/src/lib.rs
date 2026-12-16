//! A file in no layer: no list applies to it, so its imports are never a finding. It also
//! keeps each entry of the lists alive, as the design asks: an entry must match an import
//! somewhere in the repository.
use axum::Router;
use http::Method;
use rand::rngs::OsRng;
use sqlx::Pool;
use tokio::runtime::Runtime;

pub mod domain;
pub mod web;
