//! The first file of the crate. It is in no layer, so proctor reads none of its imports.

mod api;
mod audit;
mod billing;
mod bridge;
mod ledger;
mod pricing;
mod report;
mod service;
mod store;
mod util;

pub struct Error;

use crate::api::handler::Reply;
