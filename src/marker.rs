//! The marker store. Markers are in the state directory, never in a repository.
//!
//! A gate that opens on a command has one marker per session and agent. The
//! marker means "this gate is open for this session and agent". Its path is
//! `<state>/proctor/gates/<gate id>/<key>`, where the key is the SHA-256 of
//! the session id, a zero byte and the agent id.
//!
//! A gate that opens on reads has no marker of its own. It has one read marker
//! for each file that the session and agent read in full, in
//! `<state>/proctor/gates/<gate id>/<key>.read/<SHA-256 of the file path>`.
//! The gate is open when no listed file lacks a read marker.
//!
//! A second kind of file, a note, means "the after-hook ran in this session".
//! Its path is `<state>/proctor/post-tool-ran/<key>`, where the key is the same
//! hash with an empty agent id: the hook is installed for the whole session.
//!
//! Only the after-hook writes. Each method that writes takes `&mut self`, and
//! the before-hook holds a shared reference.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::gate::{Gate, Opener};
use crate::harness::SessionKey;
use crate::hash::sha256_hex;
use crate::paths::RepoPath;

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

    /// The directory of the read markers of one session and agent.
    fn read_dir(&self, gate: &Gate, session: &SessionKey) -> Option<PathBuf> {
        Some(self.gate_dir(gate)?.join(format!("{}.read", key(session))))
    }

    fn note_dir(&self) -> Option<PathBuf> {
        let state = self.state_dir.as_ref()?;
        Some(state.join("proctor").join("post-tool-ran"))
    }

    /// Write the marker of `session` for a gate that opens on a command. A
    /// marker that exists stays as it is. A failure to write is ignored: the
    /// call must go on.
    pub fn open(&mut self, gate: &Gate, session: &SessionKey) {
        if let Some(directory) = self.gate_dir(gate) {
            create_file(&directory, &directory, &key(session));
        }
    }

    /// Write the marker that `session` read `file` in full, for `gate`. A marker
    /// that exists stays as it is. A failure to write is ignored.
    pub fn record_read(&mut self, gate: &Gate, session: &SessionKey, file: &RepoPath) {
        if let (Some(directory), Some(gate_dir)) =
            (self.read_dir(gate, session), self.gate_dir(gate))
        {
            create_file(&directory, &gate_dir, &read_marker_name(file));
        }
    }

    /// Write the note that the after-hook ran in the session of `session`. A
    /// note that exists stays as it is. A failure to write is ignored.
    pub fn note_post_tool_ran(&mut self, session: &SessionKey) {
        if let Some(directory) = self.note_dir() {
            create_file(&directory, &directory, &key(&session.without_agent()));
        }
    }

    /// True when the after-hook ran in the session of `session`. This only reads.
    #[must_use]
    pub fn post_tool_has_run(&self, session: &SessionKey) -> bool {
        self.note_dir()
            .is_some_and(|directory| directory.join(key(&session.without_agent())).exists())
    }

    /// True when `gate` is open for `session`. A gate that opens on a command is
    /// open when its marker exists. A gate that opens on reads is open when no
    /// listed file is unread, so a file added to the list closes it again. This
    /// only reads.
    #[must_use]
    pub fn is_open(&self, gate: &Gate, session: &SessionKey) -> bool {
        match &gate.opens_on {
            Opener::Read(_) => self.unread(gate, session).is_empty(),
            Opener::Command(_) => self
                .gate_dir(gate)
                .is_some_and(|directory| directory.join(key(session)).exists()),
        }
    }

    /// The files that `gate` opens on, and that `session` did not read in full
    /// yet. A gate that opens on something else has none. This only reads.
    #[must_use]
    pub fn unread<'a>(&self, gate: &'a Gate, session: &SessionKey) -> Vec<&'a RepoPath> {
        let Opener::Read(files) = &gate.opens_on else {
            return Vec::new();
        };
        let directory = self.read_dir(gate, session);
        files
            .iter()
            .filter(|file| {
                !directory
                    .as_ref()
                    .is_some_and(|directory| directory.join(read_marker_name(file)).exists())
            })
            .collect()
    }

    /// True when a marker for `gate` can probably be written. This only reads:
    /// the nearest part of the marker directory that exists must be a
    /// directory that is not read-only. It is a check of the kind and the
    /// mode of the directory, so a full disk or an access list can still make
    /// a write fail. A directory that another user owns, with a mode such as
    /// 0755, is not read-only by this test, but the hook cannot write there.
    /// This is not detected: the standard library has no `access(2)`, and a
    /// new dependency is not worth this case. Each refusal then stands for the
    /// whole session.
    ///
    /// The before-hook refuses only when the after-hook can open the gate:
    /// with nowhere to write the marker, a refusal would stand for ever.
    #[must_use]
    pub fn can_record(&self, gate: &Gate) -> bool {
        self.gate_dir(gate).is_some_and(|directory| {
            directory
                .ancestors()
                .find_map(|part| fs::metadata(part).ok())
                .is_some_and(|metadata| metadata.is_dir() && !metadata.permissions().readonly())
        })
    }
}

/// The file name of the marker of one session and agent.
fn key(session: &SessionKey) -> String {
    sha256_hex(&[
        session.session_id().as_bytes(),
        &[0u8],
        session.agent_id().as_bytes(),
    ])
}

/// The file name of the read marker of one file: the SHA-256 of its path.
fn read_marker_name(file: &RepoPath) -> String {
    sha256_hex(&[file.as_text().as_bytes()])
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

/// Make `directory` if it is missing, and create the empty file `name` in it.
/// A file that exists stays as it is. A new file removes the files older than
/// seven days from `prune_root`, which is `directory` or a directory above it.
/// An error is ignored: the hook must go on.
fn create_file(directory: &Path, prune_root: &Path, name: &str) {
    if create_dir(directory).is_err() {
        return;
    }
    let path = directory.join(name);
    // An error means the file exists already, or the directory is not writable.
    if fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .is_ok()
    {
        prune(prune_root, &path);
    }
}

/// Remove the markers older than seven days, except `keep`, in `directory` and
/// in the directories below it. A directory that this leaves empty is removed.
fn prune(directory: &Path, keep: &Path) {
    let Some(limit) = SystemTime::now().checked_sub(MAX_AGE) else {
        return;
    };
    prune_before(directory, keep, limit);
}

/// A file counts as old when its change time is before `limit`.
fn prune_before(directory: &Path, keep: &Path, limit: SystemTime) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            prune_before(&path, keep, limit);
            // It fails when the directory still holds a marker, such as `keep`.
            let _ = fs::remove_dir(&path);
        } else if path != keep && metadata.modified().is_ok_and(|modified| modified < limit) {
            // Another hook process may have removed it first.
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A unit test: the age limit is a moment in time, and the built binary cannot reach the boundary.
    #[test]
    fn a_marker_exactly_as_old_as_the_limit_is_kept_and_an_older_one_is_removed() {
        let temp = assert_fs::TempDir::new().unwrap();
        let directory = temp.path();
        let limit = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        let at_limit = directory.join("at-limit");
        let older = directory.join("older");
        for (path, modified) in [(&at_limit, limit), (&older, limit - Duration::from_secs(1))] {
            let file = fs::File::create(path).unwrap();
            file.set_modified(modified).unwrap();
        }
        let keep = directory.join("keep");

        prune_before(directory, &keep, limit);

        assert_eq!((at_limit.exists(), older.exists()), (true, false));
    }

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
