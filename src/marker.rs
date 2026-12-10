//! The marker store: a marker file means "this gate is open for this session
//! and agent". Markers are in the state directory, never in a repository.
//!
//! The path of a marker is `<state>/proctor/gates/<gate id>/<key>`, where the
//! key is the SHA-256 of the session id, a zero byte and the agent id.

use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::gate::Gate;
use crate::harness::SessionKey;

/// A marker older than this is removed when a new marker of the same gate is
/// written, so the state directory does not grow without limit.
const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// The markers on disk. `None` as the state directory means that no state
/// directory can be named: nothing is written, and no gate denies.
#[derive(Debug, Clone)]
pub struct MarkerStore {
    state_dir: Option<PathBuf>,
}

impl MarkerStore {
    #[must_use]
    pub fn new(state_dir: Option<PathBuf>) -> Self {
        Self { state_dir }
    }

    fn gate_dir(&self, gate: &Gate) -> Option<PathBuf> {
        let state = self.state_dir.as_ref()?;
        Some(state.join("proctor").join("gates").join(gate.id.as_str()))
    }

    /// Write the marker of `session` for `gate`. A marker that exists stays as
    /// it is. A failure to write is ignored: the call must go on.
    pub fn open(&mut self, gate: &Gate, session: &SessionKey) {
        let Some(directory) = self.gate_dir(gate) else {
            return;
        };
        if create_dir(&directory).is_err() {
            return;
        }
        let marker = directory.join(key(session));
        // An error means the marker exists already, or the directory is not writable.
        if fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&marker)
            .is_ok()
        {
            prune(&directory, &marker);
        }
    }

    /// True when the marker of `session` for `gate` exists. This only reads.
    #[must_use]
    pub fn is_open(&self, gate: &Gate, session: &SessionKey) -> bool {
        self.gate_dir(gate)
            .is_some_and(|directory| directory.join(key(session)).exists())
    }

    /// True when a marker can be written for `gate`. This may write: it makes
    /// the marker directory and creates, then removes, a probe file in it.
    ///
    /// The hook denies only when an opener can open the gate: with nowhere to
    /// write the marker, a deny would refuse each search of the session for
    /// ever.
    #[must_use]
    pub fn can_write_marker(&self, gate: &Gate) -> bool {
        self.gate_dir(gate)
            .is_some_and(|directory| is_writable(&directory))
    }
}

/// The file name of the marker of one session and agent.
fn key(session: &SessionKey) -> String {
    let mut hasher = Sha256::new();
    hasher.update(session.session_id().as_bytes());
    hasher.update([0u8]);
    hasher.update(session.agent_id().as_bytes());
    hasher
        .finalize()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

fn create_dir(directory: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    let _ = builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        let _ = builder.mode(0o700);
    }
    builder.create(directory)
}

/// Make the directory if it is missing, then try to create a file in it.
fn is_writable(directory: &Path) -> bool {
    if create_dir(directory).is_err() {
        return false;
    }
    let probe = directory.join(format!(".probe-{}", std::process::id()));
    let created = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .is_ok();
    if created {
        let _ = fs::remove_file(&probe);
    }
    created
}

/// Remove the markers older than seven days, except `keep`.
fn prune(directory: &Path, keep: &Path) {
    let Some(limit) = SystemTime::now().checked_sub(MAX_AGE) else {
        return;
    };
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| modified < limit);
        if path != keep && old {
            // Another hook process may have removed it first.
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_is_the_sha256_of_session_zero_byte_agent() {
        // printf 's-1\0' | shasum -a 256
        assert_eq!(
            key(&SessionKey::new("s-1", "")),
            "7c88e79c97c51ae6e7f8c5bd31d5491f1d687eb5a4db07e617961010c86abdea"
        );
        // printf 's-1\0agent-a' | shasum -a 256
        assert_eq!(
            key(&SessionKey::new("s-1", "agent-a")),
            "2dadaa4c4dafac87b44952eaad1fad9e308f34c847861f61f605d85683910613"
        );
    }
}
