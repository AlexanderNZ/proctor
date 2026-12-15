//! The first file of the crate. It is in the layer `root`, which may import `domain` and
//! `shared`.

mod domain;
mod shared;
mod web;

pub struct Error;

// The file declares `mod web;`, so a path that starts with `web` is an import.
pub use web::Session; // proctor: expect
use self::web::handlers::Handler; // proctor: expect

// Layers on the list.
pub use domain::order::Order;
pub use self::shared::Money;
