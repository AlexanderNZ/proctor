//! The harness side of a hook: the `PreToolUse` input that Claude Code and
//! Codex send, and the deny output they accept.

use std::path::PathBuf;

use serde::Serialize;
use serde_json::Value;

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
    /// Any other tool, such as Read, Edit or an MCP tool.
    Other {
        name: String,
    },
}

/// One tool call that the harness is about to run.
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
        let tool = match (tool_name, command) {
            ("Grep", _) => Tool::Grep,
            ("Glob", _) => Tool::Glob,
            ("Bash", Some(command)) => Tool::Shell {
                command: command.to_owned(),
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
