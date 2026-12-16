//! A file of the layer `report`.

// A one-way arrow, from `report` to `util`: `util` imports nothing back, so there is no circle.
use crate::util::money::Money;
// A file in no layer: no arrow, and `bridge` imports this layer back, which makes none either.
use crate::bridge::Bridge;

pub struct Summary;
