//! Precondition gates: a gate refuses a class of tool calls until the same
//! session and agent did something first (docs/design/precondition-gate.md).
//!
//! The before-hook only decides (`decide`) and the after-hook only records
//! (`record`): see docs/design/read-first-gate.md, "Two hooks: one decides,
//! one records".

use std::fmt;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::harness::{FinishedCall, Tool, ToolCall};
use crate::marker::MarkerStore;
use crate::patch::PatchedFiles;
use crate::paths::{PathSet, RepoPath};
use crate::reads;
use crate::shell;

/// The id of a gate. It names the gate's marker directory, so it holds only
/// ASCII letters, digits, `-`, `_` and inner dots.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "String")]
pub struct GateId(String);

impl GateId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for GateId {
    type Error = String;

    fn try_from(id: String) -> Result<Self, Self::Error> {
        let allowed = |ch: char| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.');
        if id.is_empty() || id.starts_with('.') || !id.chars().all(allowed) {
            return Err(format!(
                "the gate id {id:?} must be one or more of A-Z a-z 0-9 - _ . and must not start with a dot"
            ));
        }
        Ok(Self(id))
    }
}

impl fmt::Display for GateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The condition, at the git top level of the working directory, under which a
/// gate guards. A gate with no condition guards wherever there is a git top level.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    /// A path, relative to the git top level, that exists.
    PathExists(PathBuf),
}

impl Condition {
    /// A `path-exists` value is about the repository: it must be a relative
    /// path with no `..` component.
    ///
    /// # Errors
    ///
    /// Returns a message that says what is wrong with the path.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::PathExists(path) => {
                let outside = path.components().any(|component| {
                    matches!(
                        component,
                        Component::RootDir | Component::Prefix(_) | Component::ParentDir
                    )
                });
                if outside {
                    Err(format!(
                        "`path-exists` must be a relative path with no `..`: {}",
                        path.display()
                    ))
                } else {
                    Ok(())
                }
            }
        }
    }

    #[must_use]
    pub fn holds(&self, top_level: Option<&Path>) -> bool {
        match self {
            Self::PathExists(path) => top_level.is_some_and(|top| top.join(path).exists()),
        }
    }
}

/// How well a tool call fits an action class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    Yes,
    No,
    /// A shell command with an unclosed quote: it cannot be classified.
    Unknown,
}

/// A class of tool calls that a gate refuses while it is closed.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActionClass {
    /// The Grep or Glob tool, or a shell command that runs a search program.
    CodeSearch,
    /// A file-editing tool on a file of the repository that the paths cover.
    SourceEdit(PathSet),
}

const SEARCH_PROGRAMS: [&str; 5] = ["grep", "rg", "ag", "ack", "find"];

impl ActionClass {
    /// How well `call` fits this class, in the repository at `top_level`.
    #[must_use]
    pub fn matches(&self, call: &ToolCall, top_level: Option<&Path>) -> Fit {
        match self {
            Self::CodeSearch => match &call.tool {
                Tool::Grep | Tool::Glob => Fit::Yes,
                Tool::Shell { command } => match shell::segments(command) {
                    Ok(segments) => {
                        if segments.iter().any(|segment| is_search(segment)) {
                            Fit::Yes
                        } else {
                            Fit::No
                        }
                    }
                    Err(shell::UnclosedQuote) => Fit::Unknown,
                },
                Tool::Edit { .. } | Tool::Patch { .. } | Tool::Read { .. } | Tool::Other { .. } => {
                    Fit::No
                }
            },
            Self::SourceEdit(paths) => match (&call.tool, &call.cwd, top_level) {
                (Tool::Edit { path }, Some(cwd), Some(top_level))
                    if paths.covers(path, cwd, top_level) =>
                {
                    Fit::Yes
                }
                (
                    Tool::Patch {
                        files: PatchedFiles::Files(files),
                    },
                    Some(cwd),
                    Some(top_level),
                ) if files.iter().any(|file| paths.covers(file, cwd, top_level)) => Fit::Yes,
                // A patch with no readable file paths may change any file.
                (
                    Tool::Patch {
                        files: PatchedFiles::Unreadable(_),
                    },
                    _,
                    Some(_),
                ) => Fit::Yes,
                _ => Fit::No,
            },
        }
    }

    /// True when `call` fits at least one action class, or cannot be told
    /// apart from one. A broken gate whose `guards` could not be read uses this.
    /// Each class has its place here: a new class is added to this function.
    fn any_fits(call: &ToolCall) -> bool {
        Self::CodeSearch.matches(call, None) != Fit::No
            || matches!(call.tool, Tool::Edit { .. } | Tool::Patch { .. })
    }
}

fn is_search(segment: &[String]) -> bool {
    let words = shell::program_words(segment);
    match words.as_slice() {
        [program, ..] if SEARCH_PROGRAMS.contains(&program.as_str()) => true,
        [program, subcommand, ..] => program == "git" && subcommand == "grep",
        _ => false,
    }
}

/// The action that opens a gate for one session and agent.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Opener {
    /// A shell command with these words as the first words of a segment, after
    /// leading assignments, with the program as its base name.
    Command(Vec<String>),
    /// A read, in full, of each of these files of the repository.
    Read(Vec<RepoPath>),
}

/// True when `call` is a shell command with `prefix` as the first words of one
/// of its segments.
fn runs_command(prefix: &[String], call: &ToolCall) -> bool {
    match &call.tool {
        Tool::Shell { command } => shell::segments(command).is_ok_and(|segments| {
            segments
                .iter()
                .any(|segment| shell::program_words(segment).starts_with(prefix))
        }),
        Tool::Grep
        | Tool::Glob
        | Tool::Edit { .. }
        | Tool::Patch { .. }
        | Tool::Read { .. }
        | Tool::Other { .. } => false,
    }
}

/// What a gate does with a shell command that cannot be classified. It does
/// not govern configuration errors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UnparsableCommand {
    #[default]
    Deny,
    Allow,
}

impl UnparsableCommand {
    fn denies(self) -> bool {
        match self {
            Self::Deny => true,
            Self::Allow => false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Gate {
    pub id: GateId,
    pub when: Option<Condition>,
    pub guards: ActionClass,
    pub opens_on: Opener,
    pub reason: String,
    #[serde(default)]
    pub unparsable_command: UnparsableCommand,
}

/// True when a gate with this `when` applies at `top_level`: there is a git top
/// level, and the condition, if the gate has one, holds there.
fn applies_at(when: Option<&Condition>, top_level: Option<&Path>) -> bool {
    top_level.is_some() && when.is_none_or(|when| when.holds(top_level))
}

/// A gate, or a whole file, that could not be loaded. It is never silent, and
/// it never reaches beyond where the gate could apply: it denies a call only
/// when the call fits the gate's `guards`, there is a git top level and the
/// gate's `when` holds there. A part that could not be read does not limit the
/// gate: no `guards` means any action class, no `when` means the gate has no condition.
#[derive(Debug, Clone)]
pub struct BrokenGate {
    pub file: PathBuf,
    pub message: String,
    /// The `id`, if it could be read. A broken repository gate replaces the
    /// user gate with the same id.
    pub id: Option<GateId>,
    pub guards: Option<ActionClass>,
    pub when: Option<Condition>,
}

impl BrokenGate {
    fn reason(&self) -> String {
        format!(
            "proctor cannot use its configuration in {}: {}",
            self.file.display(),
            self.message
        )
    }

    fn denies(&self, call: &ToolCall, top_level: Option<&Path>) -> bool {
        let guarded = match &self.guards {
            Some(class) => class.matches(call, top_level) != Fit::No,
            None => ActionClass::any_fits(call),
        };
        guarded && applies_at(self.when.as_ref(), top_level)
    }
}

/// The gates that apply to a call, and the configuration that could not be
/// loaded.
#[derive(Debug, Clone, Default)]
pub struct Gates {
    pub gates: Vec<Gate>,
    pub broken: Vec<BrokenGate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny { reasons: Vec<String> },
}

/// What every refusal ends with. The agent can send a call in one batch with
/// the step that the call needs: the refusal then comes before the step is
/// recorded, and the same call goes through when the agent sends it again.
const RETRY_NOTE: &str = "When you have done this, send the same tool call again. A call that you sent in one batch with the step it needs is refused once: sending it again after the step has finished works.";

/// What a refusal of a gate holds when the after-hook never ran in the session:
/// with no after-hook, no gate can open.
const NOT_INSTALLED_NOTE: &str = "proctor's post-tool hook has not run in this session. If it is not installed, proctor cannot see what you did, and this call stays refused. Ask a maintainer to add `proctor hook post-tool` to the harness hooks: see \"Harness setup\" in the proctor README.";

/// How to read a file, for a harness with a Read tool.
const READ_TOOL_HOW: &str = "Read each file in full with the Read tool (no offset or limit).";

/// How to read a file, for a harness with no Read tool (Codex): a lone `cat`
/// counts (docs/design/read-first-gate.md, "What counts as reading a file").
const NO_READ_TOOL_HOW: &str = "Read each file in full, with no offset or limit. This harness has no Read tool: a plain `cat <file>` of the whole file, with no pipe and no option, counts.";

/// The text a closed gate refuses `call` with: its reason, for a gate that
/// opens on reads the files that the session and agent did not read yet, and
/// for a patch with no readable file paths the reason why proctor refuses it.
fn refusal(gate: &Gate, call: &ToolCall, markers: &MarkerStore) -> String {
    let unread = markers.unread(gate, &call.session);
    let mut text = gate.reason.clone();
    if !unread.is_empty() {
        let names: Vec<String> = unread.iter().map(|file| file.as_text()).collect();
        // An edit by `apply_patch` comes from Codex, which has no Read tool.
        let how = match call.tool {
            Tool::Patch { .. } => NO_READ_TOOL_HOW,
            _ => READ_TOOL_HOW,
        };
        text = format!("{text}\nNot read yet: {}\n{how}", names.join(", "));
    }
    if let Tool::Patch {
        files: PatchedFiles::Unreadable(why),
    } = &call.tool
    {
        text = format!(
            "{text}\nproctor could not read the file paths of this patch ({why}), so it treats the patch as an edit of a guarded file."
        );
    }
    text
}

/// Decide one tool call: deny it when a closed gate guards it. This reads the
/// markers and writes nothing.
#[must_use]
pub fn decide(
    gates: &Gates,
    call: &ToolCall,
    top_level: Option<&Path>,
    markers: &MarkerStore,
) -> Decision {
    let mut reasons = Vec::new();
    for gate in &gates.gates {
        let guarded = match gate.guards.matches(call, top_level) {
            Fit::Yes => true,
            Fit::No => false,
            Fit::Unknown => gate.unparsable_command.denies(),
        };
        // With nowhere to record the opener, a refusal would stand for ever.
        if guarded
            && applies_at(gate.when.as_ref(), top_level)
            && !markers.is_open(gate, &call.session)
            && markers.can_record(gate)
        {
            reasons.push(refusal(gate, call, markers));
        }
    }
    let gate_denies = !reasons.is_empty();
    for broken in &gates.broken {
        if broken.denies(call, top_level) {
            reasons.push(broken.reason());
        }
    }

    if reasons.is_empty() {
        return Decision::Allow;
    }
    if gate_denies && !markers.post_tool_has_run(&call.session) {
        reasons.push(NOT_INSTALLED_NOTE.to_owned());
    }
    reasons.push(RETRY_NOTE.to_owned());
    Decision::Deny { reasons }
}

/// Record one tool call that finished: leave the note that the after-hook ran
/// (also when no gate applies to the folder of the call), then open each gate
/// that the call opens. No supported harness reports an exit status, so a call
/// that the harness ran the after-hook for opens the gate that it opens, also a
/// failed Codex command. This happens whatever `when` says: an opener outside the guarded repository also
/// opens the gate. A full read of a file that a gate lists leaves a marker for
/// that file, and that is all it writes for a read gate: the gate is open
/// when no listed file is unread.
/// `top_level` is the git top level of the working directory of the call.
pub fn record(
    gates: &Gates,
    finished: &FinishedCall,
    top_level: Option<&Path>,
    markers: &mut MarkerStore,
) {
    // The note goes first and whatever gates apply here: a later refusal in
    // another folder must not say that the after-hook has not run.
    let session = &finished.call.session;
    markers.note_post_tool_ran(session);
    let read = read_file(finished, top_level);
    for gate in &gates.gates {
        match &gate.opens_on {
            Opener::Command(prefix) => {
                if runs_command(prefix, &finished.call) {
                    markers.open(gate, session);
                }
            }
            Opener::Read(files) => {
                if let Some(file) = read.as_ref().filter(|file| files.contains(file)) {
                    markers.record_read(gate, session, file);
                }
            }
        }
    }
}

/// The file of the repository that `finished` read in full.
fn read_file(finished: &FinishedCall, top_level: Option<&Path>) -> Option<RepoPath> {
    let cwd = finished.call.cwd.as_deref()?;
    let file = reads::whole_file(finished)?;
    RepoPath::within(&file, cwd, top_level?)
}
