//! Which finished tool call read a whole file (docs/design/read-first-gate.md,
//! "What counts as reading a file"). The answer comes from the result of the
//! call, never from the request.

use std::fs;
use std::path::PathBuf;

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
///   the harness shortened. The caller drops a command that the harness
///   reports with a non-zero exit status. A harness that reports no exit
///   status (Codex, with a plain text result) can send a failed command
///   here. The comparison of the output with the file on disk then rejects
///   it, because an error message is not the text of the file.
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
            let file = cwd.join(cat_target(command)?);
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

/// The harness cuts the trailing newlines off the output of a command, so the
/// two texts are equal when they have the same text before them.
fn same_text(output: &str, file: &str) -> bool {
    let trimmed = |text: &str| text.trim_end_matches(['\n', '\r']).to_owned();
    trimmed(output) == trimmed(file)
}
