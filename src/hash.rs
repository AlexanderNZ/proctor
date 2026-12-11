//! The SHA-256 hex digest that the marker names, the findings log and the
//! fingerprints use.

use std::fmt::Write;

use sha2::{Digest, Sha256};

/// The SHA-256 of the parts one after the other, as lower-case hex.
#[must_use]
pub fn sha256_hex(parts: &[&[u8]]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}
