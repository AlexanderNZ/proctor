//! A file of the layer `domain`, which may import `root` and `shared`.

// A layer on the list, a file of the same layer and two libraries.
use crate::domain::customer::Customer;
use crate::shared::Money;
use serde::Serialize;
use std::collections::HashMap;
// `super::` that stays inside the layer.
use super::customer::Customer as Buyer;
// `crate::Error` leads to `src/lib.rs`, which is in `root`, a layer on the list.
use crate::Error;

// A type from the first file of a module: `crate::web` is `src/web.rs`.
use crate::web::Session; // proctor: expect

// One bad path among good ones.
use crate::{
    shared::Money as Cash,
    web::handlers::Handler, // proctor: expect
    Error as Failure,
};

// A file in no layer, and a file in no layer that `check.exclude` skips.
use crate::bridge::Bridge; // proctor: expect
use crate::generated::schema::Row; // proctor: expect
// An `except` glob takes `legacy` out of this layer, so it is in no layer.
use super::legacy::Ledger; // proctor: expect

// A path in the code, not in a `use` line.
pub type Page = crate::web::Page; // proctor: expect

// A name from an earlier `use` is not followed.
use crate::web as front; // proctor: expect
pub type Front = front::Session;

// A path inside a macro call is not read.
pub fn log() {
    println!("{}", crate::web::NAME);
}

// A path in a visibility marker is no import.
pub(in crate::web) struct Hidden;

// The same words in a comment: use crate::web::Session;
pub const TEXT: &str = "use crate::web::Session;";

pub struct Order;

#[cfg(test)]
mod tests {
    // `super` inside `mod tests` is this file.
    use super::*;
}
