//! `proctor hook pre-tool` and `proctor hook post-tool`: hook input on stdin.
//! The before-hook decides and prints at most one JSON object on stdout. The
//! after-hook records and prints nothing. This is the only place that reads
//! stdin or the environment.

use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::config::{self, Environment};
use crate::gate::{self, Decision, Gates};
use crate::harness::{self, FinishedCall, ToolCall};
use crate::marker::MarkerStore;

/// Run the precondition gate for one tool call that is about to run. Returns
/// the text to print on stdout, or `None` when the hook prints nothing. It
/// writes no file.
#[must_use]
pub fn pre_tool() -> Option<String> {
    respond(&read_stdin(), &process_environment())
}

/// Record one tool call that finished. It prints nothing, whatever the input.
pub fn post_tool() {
    record(&read_stdin(), &process_environment());
}

fn read_stdin() -> Vec<u8> {
    let mut stdin = Vec::new();
    // A stdin that cannot be read gives an input the hook cannot use.
    let _ = std::io::stdin().read_to_end(&mut stdin);
    stdin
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

/// The gates that apply to a call from `cwd`, and the git top level of `cwd`.
fn load_gates(cwd: Option<&Path>, environment: &Environment) -> (Gates, Option<PathBuf>) {
    let top_level = cwd.and_then(config::top_level);
    let user_file = environment.user_config_file();
    let repository_file = top_level.as_deref().map(config::repository_file);
    let gates = config::load(user_file.as_deref(), repository_file.as_deref());
    (gates, top_level)
}

fn respond(stdin: &[u8], environment: &Environment) -> Option<String> {
    let call = ToolCall::parse(stdin)?;
    let (gates, top_level) = load_gates(call.cwd.as_deref(), environment);
    let markers = MarkerStore::new(environment.state_dir());
    match gate::decide(&gates, &call, top_level.as_deref(), &markers) {
        Decision::Allow => None,
        Decision::Deny { reasons } => Some(harness::deny_output(&reasons)),
    }
}

fn record(stdin: &[u8], environment: &Environment) {
    let Some(finished) = FinishedCall::parse(stdin) else {
        return;
    };
    let (gates, top_level) = load_gates(finished.call.cwd.as_deref(), environment);
    let mut markers = MarkerStore::new(environment.state_dir());
    gate::record(&gates, &finished, top_level.as_deref(), &mut markers);
}
