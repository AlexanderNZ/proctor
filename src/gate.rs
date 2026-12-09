//! Precondition gates: a gate refuses a class of tool calls until the same
//! session and agent did something first (docs/design/precondition-gate.md).

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::harness::{Tool, ToolCall};
use crate::marker::MarkerStore;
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
/// gate guards.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Condition {
    /// A path, relative to the git top level, that exists.
    PathExists(PathBuf),
}

impl Condition {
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActionClass {
    /// The Grep or Glob tool, or a shell command that runs a search program.
    CodeSearch,
}

/// Every action class. A broken gate guards all of them, because its own
/// `guards` field cannot be read.
const ALL_ACTION_CLASSES: [ActionClass; 1] = [ActionClass::CodeSearch];

const SEARCH_PROGRAMS: [&str; 5] = ["grep", "rg", "ag", "ack", "find"];

impl ActionClass {
    #[must_use]
    pub fn matches(self, call: &ToolCall) -> Fit {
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
                Tool::Other { .. } => Fit::No,
            },
        }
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
}

impl Opener {
    #[must_use]
    pub fn matches(&self, call: &ToolCall) -> bool {
        match self {
            Self::Command(prefix) => match &call.tool {
                Tool::Shell { command } => shell::segments(command).is_ok_and(|segments| {
                    segments
                        .iter()
                        .any(|segment| shell::program_words(segment).starts_with(prefix))
                }),
                Tool::Grep | Tool::Glob | Tool::Other { .. } => false,
            },
        }
    }
}

/// What a gate does when its configuration is broken or a shell command cannot
/// be classified.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OnError {
    #[default]
    Deny,
    Allow,
}

impl OnError {
    fn denies(self) -> bool {
        match self {
            Self::Deny => true,
            Self::Allow => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Gate {
    pub id: GateId,
    pub when: Condition,
    pub guards: ActionClass,
    pub opens_on: Opener,
    pub reason: String,
    #[serde(default)]
    pub on_error: OnError,
}

/// A gate, or a whole file, that could not be loaded. It is always visible:
/// it denies every call that an action class guards, whatever `on-error` says,
/// so a typo cannot silently disable a gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrokenGate {
    pub file: PathBuf,
    pub message: String,
}

impl BrokenGate {
    fn reason(&self) -> String {
        format!(
            "proctor cannot use its configuration in {}: {}",
            self.file.display(),
            self.message
        )
    }
}

/// The gates that apply to a call, and the configuration that could not be
/// loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Gates {
    pub gates: Vec<Gate>,
    pub broken: Vec<BrokenGate>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    Deny { reasons: Vec<String> },
}

/// Decide one tool call: open the gates the call opens, then deny when a
/// closed gate guards the call.
pub fn decide(
    gates: &Gates,
    call: &ToolCall,
    top_level: Option<&Path>,
    markers: &mut MarkerStore,
) -> Decision {
    // A call that opens a gate is never denied by that gate. The marker comes
    // before the command runs, so a refused or failed opener also opens it.
    let opened: Vec<bool> = gates
        .gates
        .iter()
        .map(|gate| {
            let opens = gate.opens_on.matches(call);
            if opens {
                markers.open(gate, &call.session);
            }
            opens
        })
        .collect();

    let mut reasons = Vec::new();
    for (gate, opened_here) in gates.gates.iter().zip(opened) {
        let guarded = match gate.guards.matches(call) {
            Fit::Yes => true,
            Fit::No => false,
            Fit::Unknown => gate.on_error.denies(),
        };
        if !opened_here
            && guarded
            && gate.when.holds(top_level)
            && !markers.is_open(gate, &call.session)
        {
            reasons.push(gate.reason.clone());
        }
    }
    for broken in &gates.broken {
        let guarded = ALL_ACTION_CLASSES
            .iter()
            .any(|class| class.matches(call) != Fit::No);
        if guarded {
            reasons.push(broken.reason());
        }
    }

    if reasons.is_empty() {
        Decision::Allow
    } else {
        Decision::Deny { reasons }
    }
}
