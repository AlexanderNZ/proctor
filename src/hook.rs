//! `proctor hook pre-tool`: hook input on stdin, at most one JSON object on
//! stdout. This is the only place that reads stdin or the environment.

use std::ffi::OsString;
use std::io::Read;
use std::path::PathBuf;

use crate::config::{self, Environment};
use crate::gate::{self, Decision};
use crate::harness::{self, ToolCall};
use crate::marker::MarkerStore;

/// Run the precondition gate for one tool call. Returns the text to print on
/// stdout, or `None` when the hook prints nothing.
#[must_use]
pub fn pre_tool() -> Option<String> {
    let mut stdin = Vec::new();
    // A stdin that cannot be read gives an input the hook cannot use.
    let _ = std::io::stdin().read_to_end(&mut stdin);
    respond(&stdin, &process_environment())
}

fn process_environment() -> Environment {
    let directory = |name: &str| -> Option<PathBuf> {
        std::env::var_os(name)
            .filter(|value: &OsString| !value.is_empty())
            .map(PathBuf::from)
    };
    Environment {
        xdg_config_home: directory("XDG_CONFIG_HOME"),
        xdg_state_home: directory("XDG_STATE_HOME"),
        home: directory("HOME"),
        appdata: directory("APPDATA"),
        localappdata: directory("LOCALAPPDATA"),
    }
}

fn respond(stdin: &[u8], environment: &Environment) -> Option<String> {
    let call = ToolCall::parse(stdin)?;
    let top_level = call.cwd.as_deref().and_then(config::top_level);
    let user_file = environment.user_config_file();
    let repository_file = top_level.as_deref().map(config::repository_file);
    let gates = config::load(user_file.as_deref(), repository_file.as_deref());
    let mut markers = MarkerStore::new(environment.state_dir());
    match gate::decide(&gates, &call, top_level.as_deref(), &mut markers) {
        Decision::Allow => None,
        Decision::Deny { reasons } => Some(harness::deny_output(&reasons)),
    }
}
