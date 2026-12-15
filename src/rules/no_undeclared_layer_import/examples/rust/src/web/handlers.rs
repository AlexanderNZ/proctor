// The layer `web` may import `domain`, `root` and `shared`.
use crate::domain::order::Order;
use super::Session;
// `super::super` is the crate root, and `bridge` is in no layer.
use super::super::bridge::Bridge; // proctor: expect

pub struct Handler;
