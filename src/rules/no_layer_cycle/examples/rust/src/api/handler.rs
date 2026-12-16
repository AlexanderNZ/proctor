//! A file of the layer `api`.

// A library, a file of the same layer and a file in no layer: none of them makes an arrow.
use crate::Error;
use crate::api::Router;
use std::fmt;

// The circle `api`, `service`, `store`. Each arrow is flagged once, at its first import.
use crate::service::run::Job; // proctor: expect

pub struct Reply;

#[cfg(test)]
mod tests {
    // `super::` inside `mod tests` is this file.
    use super::*;
}
