//! proctor: programming rules as deterministic checks for code that coding
//! agents and people write.
//!
//! The library holds all behaviour, so tests and the binary share one code path.
//! It is not a published API.

pub mod alias;
pub mod allow;
pub mod boundary;
pub mod check;
pub mod cli;
pub mod config;
pub mod draft;
pub mod explain;
pub mod finding;
pub mod gate;
pub mod harness;
pub mod hash;
pub mod hook;
pub mod java_imports;
pub mod java_projects;
pub mod language;
pub mod layers;
pub mod log;
pub mod marker;
pub mod output;
pub mod package_imports;
pub mod packs;
pub mod patch;
pub mod paths;
pub mod pattern;
pub mod reads;
pub mod rules;
pub mod rust_imports;
pub mod shell;
pub mod thresholds;
pub mod tsconfig;
pub mod typescript_imports;
pub mod words;
