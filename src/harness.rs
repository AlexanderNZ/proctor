//! The harness side of a hook: the `PreToolUse` and `PostToolUse` input that
//! Claude Code and Codex send, and the deny output they accept.

use std::path::PathBuf;

use serde::Serialize;
use serde_json::{Map, Value};

use crate::patch::{self, PatchedFiles};

/// The identity of one agent in one session. A main session has an empty
/// `agent_id`; each subagent has its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKey {
    session_id: String,
    agent_id: String,
}

impl SessionKey {
    #[must_use]
    pub fn new(session_id: impl Into<String>, agent_id: impl Into<String>) -> Self {
        Self {
            session_id: session_id.into(),
            agent_id: agent_id.into(),
        }
    }

    /// The key of the main session that this agent belongs to.
    #[must_use]
    pub fn without_agent(&self) -> Self {
        Self::new(self.session_id.clone(), "")
    }

    #[must_use]
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    #[must_use]
    pub fn agent_id(&self) -> &str {
        &self.agent_id
    }
}

/// The tool of a call, as far as the gates tell tools apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tool {
    Grep,
    Glob,
    /// The shell tool, with the command line it runs.
    Shell {
        command: String,
    },
    /// A tool that edits one file: `Edit`, `MultiEdit`, `Write` or `NotebookEdit`.
    Edit {
        /// The path the call gives: absolute, or relative to the working directory.
        path: PathBuf,
    },
    /// The Codex tool `apply_patch`, which edits the files that its patch names.
    Patch {
        /// The files of the patch, or why they could not be read.
        files: PatchedFiles,
    },
    /// The Read tool, on one file. The value keeps only the path, not the
    /// `offset` and `limit` of the request: what the read returned is in the
    /// result of the finished call.
    Read {
        /// The path the call gives: absolute, or relative to the working directory.
        path: PathBuf,
    },
    /// Any other tool, such as an MCP tool.
    Other {
        name: String,
    },
}

/// One tool call, as the harness reports it before or after it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub session: SessionKey,
    pub cwd: Option<PathBuf>,
    pub tool: Tool,
}

impl ToolCall {
    /// Read a hook input. Returns `None` when the input is not a JSON object,
    /// or has no `session_id` or no `tool_name`: the hook then does nothing.
    #[must_use]
    pub fn parse(stdin: &[u8]) -> Option<Self> {
        let Value::Object(input) = serde_json::from_slice(stdin).ok()? else {
            return None;
        };
        Self::from_object(&input)
    }

    fn from_object(input: &Map<String, Value>) -> Option<Self> {
        let session_id = input
            .get("session_id")?
            .as_str()
            .filter(|id| !id.is_empty())?;
        let tool_name = input.get("tool_name")?.as_str()?;
        let agent_id = input
            .get("agent_id")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let cwd = input
            .get("cwd")
            .and_then(Value::as_str)
            .filter(|cwd| !cwd.is_empty())
            .map(PathBuf::from);
        let command = input
            .get("tool_input")
            .and_then(|tool_input| tool_input.get("command"))
            .and_then(Value::as_str);
        let tool_input_text = |field: &str| {
            input
                .get("tool_input")
                .and_then(|tool_input| tool_input.get(field))
                .and_then(Value::as_str)
                .filter(|path| !path.is_empty())
        };
        let tool = match (tool_name, command) {
            ("Grep", _) => Tool::Grep,
            ("Glob", _) => Tool::Glob,
            ("Bash", Some(command)) => Tool::Shell {
                command: command.to_owned(),
            },
            ("Edit" | "MultiEdit" | "Write", _) => {
                edit_or_other(tool_name, tool_input_text("file_path"))
            }
            ("apply_patch", _) => Tool::Patch {
                files: patch::files(command),
            },
            ("NotebookEdit", _) => edit_or_other(tool_name, tool_input_text("notebook_path")),
            ("Read", _) => match tool_input_text("file_path") {
                Some(path) => Tool::Read {
                    path: PathBuf::from(path),
                },
                None => Tool::Other {
                    name: tool_name.to_owned(),
                },
            },
            _ => Tool::Other {
                name: tool_name.to_owned(),
            },
        };
        Some(Self {
            session: SessionKey::new(session_id, agent_id),
            cwd,
            tool,
        })
    }
}

/// An edit of `path`. An edit tool with no usable path edits no file that a
/// gate can name, so it is another tool.
fn edit_or_other(tool_name: &str, path: Option<&str>) -> Tool {
    match path {
        Some(path) => Tool::Edit {
            path: PathBuf::from(path),
        },
        None => Tool::Other {
            name: tool_name.to_owned(),
        },
    }
}

/// One tool call that finished, as the `PostToolUse` input reports it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinishedCall {
    pub call: ToolCall,
    /// The exit status of a shell command, when the harness reports one.
    /// Claude Code runs `PostToolUse` for a call that succeeded only, and
    /// reports no status. Codex also runs it for a command that exited with a
    /// non-zero status.
    pub exit_code: Option<i64>,
    /// What a Read returned, when the result holds it.
    pub read: Option<ReadResult>,
    /// The texts that the result may hold as the output of a shell command:
    /// none when the result holds no output. Codex sends the output as the
    /// JSON string of the text. An older Codex shape is a JSON text of an
    /// object that holds the output, so such a text counts twice.
    pub output_texts: Vec<String>,
}

/// The line counts that Claude Code reports for a Read, in
/// `tool_response.file`. `total_lines` is the number of lines of the file, and
/// `num_lines` the number of lines the result holds, from `start_line`. The
/// last newline of a file counts as the start of one more, empty line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadResult {
    pub start_line: u64,
    pub num_lines: u64,
    pub total_lines: u64,
}

impl ReadResult {
    /// True when the result holds every line of the file, from the first one.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        self.start_line == 1 && self.num_lines == self.total_lines
    }
}

impl FinishedCall {
    /// Read a `PostToolUse` input. Returns `None` when `ToolCall::parse` does.
    #[must_use]
    pub fn parse(stdin: &[u8]) -> Option<Self> {
        let Value::Object(input) = serde_json::from_slice(stdin).ok()? else {
            return None;
        };
        let call = ToolCall::from_object(&input)?;
        let response = input.get("tool_response");
        let exit_code = response.and_then(exit_code_of);
        let read = response.and_then(read_result_of);
        let output_texts = response.map(output_texts_of).unwrap_or_default();
        Some(Self {
            call,
            exit_code,
            read,
            output_texts,
        })
    }

    /// False when the harness reported a non-zero exit status.
    #[must_use]
    pub fn succeeded(&self) -> bool {
        self.exit_code.is_none_or(|code| code == 0)
    }
}

/// The line counts in the `file` of a Read result. A result with no such
/// counts (an image, a PDF, a notebook) gives none.
fn read_result_of(response: &Value) -> Option<ReadResult> {
    let file = response.get("file")?;
    let count = |field: &str| file.get(field)?.as_u64();
    Some(ReadResult {
        start_line: count("startLine")?,
        num_lines: count("numLines")?,
        total_lines: count("totalLines")?,
    })
}

/// The texts that a `tool_response` may hold as the output of a shell command:
/// the `stdout` field of an object (Claude Code), or its `output` field (an
/// older Codex shape). A string is the output itself (the current Codex shape),
/// and a string that holds such an object as JSON is also that object.
fn output_texts_of(response: &Value) -> Vec<String> {
    match response {
        Value::Object(fields) => fields
            .get("stdout")
            .or_else(|| fields.get("output"))
            .and_then(Value::as_str)
            .map(str::to_owned)
            .into_iter()
            .collect(),
        Value::String(text) => {
            let mut texts = vec![text.clone()];
            if let Ok(object @ Value::Object(_)) = serde_json::from_str::<Value>(text) {
                texts.extend(output_texts_of(&object));
            }
            texts
        }
        _ => Vec::new(),
    }
}

/// The exit status in a `tool_response`: the `exit_code` field of an object,
/// or the field `metadata.exit_code` of it. A text that holds such an object
/// as JSON counts as the object. Any other response has no status.
fn exit_code_of(response: &Value) -> Option<i64> {
    match response {
        Value::Object(fields) => fields
            .get("exit_code")
            .or_else(|| fields.get("metadata")?.get("exit_code"))?
            .as_i64(),
        Value::String(text) => match serde_json::from_str::<Value>(text).ok()? {
            object @ Value::Object(_) => exit_code_of(&object),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Serialize)]
struct DenyOutput<'a> {
    #[serde(rename = "hookSpecificOutput")]
    hook_specific_output: HookSpecificOutput<'a>,
}

#[derive(Serialize)]
struct HookSpecificOutput<'a> {
    #[serde(rename = "hookEventName")]
    hook_event_name: &'static str,
    #[serde(rename = "permissionDecision")]
    permission_decision: &'static str,
    #[serde(rename = "permissionDecisionReason")]
    permission_decision_reason: &'a str,
}

/// The one JSON object that refuses a tool call. The reasons are joined with a
/// blank line between them.
#[must_use]
pub fn deny_output(reasons: &[String]) -> String {
    let reason = reasons.join("\n\n");
    let output = DenyOutput {
        hook_specific_output: HookSpecificOutput {
            hook_event_name: "PreToolUse",
            permission_decision: "deny",
            permission_decision_reason: &reason,
        },
    };
    // A struct of strings always serialises.
    serde_json::to_string(&output).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deny_output_has_the_harness_shape() {
        assert_eq!(
            deny_output(&["first".to_owned(), "second".to_owned()]),
            r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"first\n\nsecond"}}"#
        );
    }

    #[test]
    fn a_shell_call_has_its_command() {
        let call = ToolCall::parse(
            br#"{"session_id":"s","agent_id":"a","cwd":"/x","tool_name":"Bash","tool_input":{"command":"ls"}}"#,
        )
        .unwrap();
        assert_eq!(call.session, SessionKey::new("s", "a"));
        assert_eq!(call.cwd, Some(PathBuf::from("/x")));
        assert_eq!(
            call.tool,
            Tool::Shell {
                command: "ls".to_owned()
            }
        );
    }

    #[test]
    fn a_shell_call_with_no_command_is_another_tool() {
        let call =
            ToolCall::parse(br#"{"session_id":"s","tool_name":"Bash","tool_input":{}}"#).unwrap();
        assert_eq!(
            call.tool,
            Tool::Other {
                name: "Bash".to_owned()
            }
        );
        assert_eq!(call.session, SessionKey::new("s", ""));
        assert_eq!(call.cwd, None);
    }

    #[test]
    fn input_the_hook_cannot_use_gives_no_call() {
        for input in [
            &b""[..],
            b"not json",
            b"[1, 2]",
            br#"{"tool_name":"Grep"}"#,
            br#"{"session_id":"","tool_name":"Grep"}"#,
            br#"{"session_id":7,"tool_name":"Grep"}"#,
            br#"{"session_id":"s"}"#,
            br#"{"session_id":"s","tool_name":3}"#,
        ] {
            assert_eq!(
                ToolCall::parse(input),
                None,
                "{}",
                String::from_utf8_lossy(input)
            );
        }
    }
}
