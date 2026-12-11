//! Which finished tool call read a whole file (docs/design/read-first-gate.md,
//! "What counts as reading a file"). The answer comes from the result of the
//! call, never from the request.

use std::fs;
use std::path::{Path, PathBuf};

use crate::harness::{FinishedCall, Tool};
use crate::shell;

/// The file that `finished` read in full, as an absolute path, or `None`.
///
/// - A Read counts when its result holds every line of the file. The harness
///   reports the line count of the file, so a result cut short by `offset`,
///   `limit` or the size limit of the tool does not count.
/// - A shell command that is a lone `cat <file>` counts when its output is the
///   text of the file on disk. A command with a pipe, an option, a second
///   file or a second command does not count, and neither does output that
///   the harness shortened. No supported harness reports an exit status, and
///   Codex (with a plain text result) can send a failed command here. The
///   comparison of the output with the file on disk then rejects it, because
///   an error message is not the text of the file.
///
/// A call with no working directory reads no file: its paths have no base.
#[must_use]
pub fn whole_file(finished: &FinishedCall) -> Option<PathBuf> {
    let cwd = finished.call.cwd.as_deref()?;
    match &finished.call.tool {
        Tool::Read { path } => finished
            .read
            .is_some_and(|read| read.is_whole())
            .then(|| cwd.join(path)),
        Tool::Shell { command } => {
            let file = // On Windows, read the word as Git Bash would: that is the shell
            // Claude Code uses there.
            shell_path(cwd, &cat_target(command)?, cfg!(windows));
            let on_disk = fs::read_to_string(&file).ok()?;
            finished
                .output_texts
                .iter()
                .any(|output| same_text(output, &on_disk))
                .then_some(file)
        }
        Tool::Grep | Tool::Glob | Tool::Edit { .. } | Tool::Patch { .. } | Tool::Other { .. } => {
            None
        }
    }
}

/// The file of a command that is `cat <file>` and nothing else.
fn cat_target(command: &str) -> Option<String> {
    let segments = shell::segments(command).ok()?;
    let [segment] = segments.as_slice() else {
        return None;
    };
    match shell::program_words(segment).as_slice() {
        [program, file] if program == "cat" => Some(file.clone()),
        _ => None,
    }
}

/// The file that a shell word names. A relative word is relative to `cwd`.
///
/// proctor assumes that on Windows the shell is Git Bash, the shell of Claude
/// Code there, so with `windows` set a word is read as Git Bash reads it. An
/// agent can write a drive as `/c/` there (`/c/repo/docs/foundations.md`).
/// Rust reads that as a path on the current drive, so this turns it into
/// `C:/repo/docs/foundations.md` first. A word with a drive and `/`
/// (`C:/repo/a.md`) is a Windows path already. With `windows` unset, `/c/...`
/// is an ordinary path. A shell that is not Git Bash (PowerShell, cmd) is not
/// supported (docs/design/read-first-gate.md, "What counts as reading a
/// file").
fn shell_path(cwd: &Path, word: &str, windows: bool) -> PathBuf {
    match git_bash_drive_path(word) {
        Some(native) if windows => PathBuf::from(native),
        Some(_) | None => cwd.join(word),
    }
}

/// `/c/dir/file` as `C:/dir/file`, or `None` for any other word. The word
/// must start with `/`, one ASCII letter, and then `/` or the end.
fn git_bash_drive_path(word: &str) -> Option<String> {
    let rest = word.strip_prefix('/')?;
    let mut chars = rest.chars();
    let drive = chars.next().filter(char::is_ascii_alphabetic)?;
    let below = chars.as_str();
    if !(below.is_empty() || below.starts_with('/')) {
        return None;
    }
    let below = if below.is_empty() { "/" } else { below };
    Some(format!("{}:{below}", drive.to_ascii_uppercase()))
}

/// The harness cuts the trailing newlines off the output of a command, so the
/// two texts are equal when they have the same text before them.
fn same_text(output: &str, file: &str) -> bool {
    let trimmed = |text: &str| text.trim_end_matches(['\n', '\r']).to_owned();
    trimmed(output) == trimmed(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_git_bash_drive_path_names_the_drive_and_the_folders_below_it() {
        for (word, native) in [
            ("/c/repo/docs/foundations.md", "C:/repo/docs/foundations.md"),
            ("/d/a.md", "D:/a.md"),
            ("/C/repo/a.md", "C:/repo/a.md"),
            ("/c/", "C:/"),
            ("/c", "C:/"),
        ] {
            assert_eq!(git_bash_drive_path(word).as_deref(), Some(native), "{word}");
        }
    }

    #[test]
    fn a_git_bash_drive_path_is_a_drive_path_only_on_windows() {
        let cwd = Path::new("/repo/dir");

        assert_eq!(
            shell_path(cwd, "/c/repo/a.md", true),
            PathBuf::from("C:/repo/a.md")
        );
        assert_eq!(
            shell_path(cwd, "/c/repo/a.md", false),
            PathBuf::from("/c/repo/a.md")
        );
        for windows in [true, false] {
            assert_eq!(
                shell_path(cwd, "docs/a.md", windows),
                PathBuf::from("/repo/dir/docs/a.md")
            );
            assert_eq!(
                shell_path(cwd, "/tmp/a.md", windows),
                PathBuf::from("/tmp/a.md")
            );
        }
    }

    #[test]
    fn a_word_that_is_not_a_git_bash_drive_path_is_left_alone() {
        for word in [
            "docs/foundations.md",
            "c/repo/a.md",
            "//c/repo/a.md",
            "/cc/a.md",
            "/tmp/a.md",
            "/1/a.md",
            "C:/repo/a.md",
            "",
            "/",
        ] {
            assert_eq!(git_bash_drive_path(word), None, "{word:?}");
        }
    }
}
