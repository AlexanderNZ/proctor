//! The files that a Codex `apply_patch` call changes. The patch text holds
//! them in hunk header lines. The grammar is at the top of
//! `codex-rs/apply-patch/src/parser.rs` in the Codex source (see the notes
//! above the Codex tests in `tests/hook_pre_tool.rs`).

use std::path::PathBuf;

/// The header lines that name a file of a patch.
const FILE_MARKERS: [&str; 4] = [
    "*** Add File:",
    "*** Delete File:",
    "*** Update File:",
    "*** Move to:",
];

/// Why a patch with no hunk gives no file.
const NO_HUNK: &str =
    "the patch holds no `*** Add File:`, `*** Update File:` or `*** Delete File:` line";

/// What `files` could read from the input of an `apply_patch` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchedFiles {
    /// Each file that the patch adds, updates, deletes or moves to: the path
    /// of each header line, in order, as the patch gives it.
    Files(Vec<PathBuf>),
    /// The file paths could not be read, and why. A patch like this changes
    /// files that no gate can name.
    Unreadable(String),
}

/// The files of a patch. A `None` text is a call whose input has no patch text.
#[must_use]
pub fn files(text: Option<&str>) -> PatchedFiles {
    let Some(text) = text else {
        return PatchedFiles::Unreadable("the tool input holds no patch text".to_owned());
    };
    let mut files = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((marker, rest)) = FILE_MARKERS
            .iter()
            .find_map(|marker| Some((*marker, line.strip_prefix(marker)?)))
        else {
            continue;
        };
        let path = rest.trim();
        if path.is_empty() {
            return PatchedFiles::Unreadable(format!("a `{marker}` line names no path"));
        }
        files.push(PathBuf::from(path));
    }
    if files.is_empty() {
        return PatchedFiles::Unreadable(NO_HUNK.to_owned());
    }
    PatchedFiles::Files(files)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paths_of_every_hunk_and_move_are_read_in_order() {
        let text = "*** Begin Patch\n*** Add File: a.rs\n+x\n*** Delete File: b.rs\n*** Update File: c.rs\n*** Move to: d.rs\n@@\n-y\n+z\n*** End Patch\n";
        assert_eq!(
            files(Some(text)),
            PatchedFiles::Files(["a.rs", "b.rs", "c.rs", "d.rs"].map(PathBuf::from).to_vec())
        );
    }

    #[test]
    fn spaces_around_a_header_and_its_path_are_not_part_of_the_path() {
        let text = "  *** Update File:   src/a.rs  \t\n\t*** Delete File: b.rs\r\n";
        assert_eq!(
            files(Some(text)),
            PatchedFiles::Files(["src/a.rs", "b.rs"].map(PathBuf::from).to_vec())
        );
    }

    #[test]
    fn a_patch_with_no_header_has_no_files() {
        assert!(matches!(
            files(Some("*** Begin Patch\n*** End Patch\n")),
            PatchedFiles::Unreadable(_)
        ));
    }
}
