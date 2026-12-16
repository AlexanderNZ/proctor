//! A file in no layer. A circle that passes through it is missed, by design: the import below
//! has a source in no layer, and the import of this file from `report` has a target in no layer.

use crate::report::summary::Summary;

pub struct Bridge;
