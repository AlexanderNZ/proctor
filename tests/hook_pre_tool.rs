//! Black-box tests of `proctor hook pre-tool`: run the built binary, give it a
//! hook input on stdin, read stdout, the exit code and the marker files.
//!
//! Each test has its own temporary directories for the user configuration, the
//! state and the home directory, and its own repositories. A repository is a
//! directory with a `.git` entry made by the test: no git process runs, so the
//! suite runs on every OS.
//!
//! The cases come from docs/design/precondition-gate.md, § Acceptance tests.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: allow-unwrap-in-tests covers #[test] functions only"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::{Duration, Instant, SystemTime};

use assert_cmd::Command;
use assert_fs::TempDir;
use serde_json::{Value, json};

/// The code-index gate, as a user writes it in the user configuration file.
const CODE_INDEX_GATE: &str = r#"[[gate]]
id = "code-index-first"
when = { path-exists = ".codegraph" }
guards = "code-search"
opens-on = { command = ["codegraph", "explore"] }
unparsable-command = "allow"
reason = """
This repository is indexed by CodeGraph. Run `codegraph explore "<symbols or question>"` first \
to find code and follow call paths. After one codegraph explore in this session or agent, \
Grep, Glob, grep, rg and find run as usual. Use them for literal strings, for example a \
config key or a policy name."""
"#;

const CODE_INDEX_REASON: &str = "This repository is indexed by CodeGraph. Run `codegraph explore \"<symbols or question>\"` first to find code and follow call paths. After one codegraph explore in this session or agent, Grep, Glob, grep, rg and find run as usual. Use them for literal strings, for example a config key or a policy name.";

/// `printf 's-1\0' | shasum -a 256`: the marker name of session `s-1`, no agent.
const KEY_S1: &str = "7c88e79c97c51ae6e7f8c5bd31d5491f1d687eb5a4db07e617961010c86abdea";
/// `printf 's-1\0agent-a' | shasum -a 256`.
const KEY_S1_AGENT_A: &str = "2dadaa4c4dafac87b44952eaad1fad9e308f34c847861f61f605d85683910613";

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A gate with its own id, opener and reason, for the tests of several gates.
fn gate_toml(
    id: &str,
    when: &str,
    opener: &[&str],
    reason: &str,
    unparsable_command: &str,
) -> String {
    let opener: Vec<String> = opener.iter().map(|word| format!("{word:?}")).collect();
    format!(
        "[[gate]]\nid = {id:?}\nwhen = {{ path-exists = {when:?} }}\nguards = \"code-search\"\nopens-on = {{ command = [{}] }}\nunparsable-command = {unparsable_command:?}\nreason = {reason:?}\n",
        opener.join(", ")
    )
}

/// The directories of one test, and the way to run the hook in them.
struct World {
    root: TempDir,
}

impl World {
    /// A world with no configuration at all.
    fn bare() -> Self {
        let root = TempDir::new().unwrap();
        for directory in ["config", "state", "home", "repos"] {
            fs::create_dir_all(root.path().join(directory)).unwrap();
        }
        Self { root }
    }

    /// A world whose user configuration holds the code-index gate.
    fn new() -> Self {
        let world = Self::bare();
        world.write_user_config(CODE_INDEX_GATE);
        world
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.path().join(relative)
    }

    fn user_config_file(&self) -> PathBuf {
        self.path("config").join("proctor").join("config.toml")
    }

    fn write_user_config(&self, text: &str) {
        write(&self.user_config_file(), text);
    }

    fn state(&self) -> PathBuf {
        self.path("state")
    }

    fn gate_dir(&self, id: &str) -> PathBuf {
        self.state().join("proctor").join("gates").join(id)
    }

    /// The marker files of one gate.
    fn markers(&self, id: &str) -> Vec<String> {
        markers_in(&self.gate_dir(id))
    }

    /// A git repository: a directory with a `.git` directory.
    fn repo(&self, name: &str) -> PathBuf {
        let repo = self.path("repos").join(name);
        fs::create_dir_all(repo.join(".git")).unwrap();
        repo
    }

    /// A git repository that `CodeGraph` indexes, with a deep subdirectory.
    fn indexed_repo(&self, name: &str) -> PathBuf {
        let repo = self.repo(name);
        fs::create_dir_all(repo.join(".codegraph")).unwrap();
        fs::create_dir_all(repo.join("src").join("deep")).unwrap();
        repo
    }

    /// The hook command with the environment of this world.
    fn command(&self) -> Command {
        let mut command = Command::cargo_bin("proctor").unwrap();
        for name in [
            "XDG_CONFIG_HOME",
            "XDG_STATE_HOME",
            "HOME",
            "APPDATA",
            "LOCALAPPDATA",
        ] {
            let _ = command.env_remove(name);
        }
        let _ = command
            .env("XDG_CONFIG_HOME", self.path("config"))
            .env("XDG_STATE_HOME", self.state())
            .env("HOME", self.path("home"))
            .args(["hook", "pre-tool"]);
        command
    }

    fn run_raw(&self, stdin: &[u8]) -> Output {
        run(self.command(), stdin)
    }

    fn run(&self, payload: &Value) -> Output {
        run(self.command(), payload.to_string().as_bytes())
    }
}

fn run(mut command: Command, stdin: &[u8]) -> Output {
    command.write_stdin(stdin).output().unwrap()
}

fn markers_in(directory: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(directory) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

/// The reason of a deny, or `None` when the hook printed nothing. A deny must
/// be exactly one JSON object of the harness shape, and the exit code is 0.
fn reason_of(output: &Output) -> Option<String> {
    assert_eq!(output.status.code(), Some(0), "the hook exits 0");
    if output.stdout.is_empty() {
        return None;
    }
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json.as_object().unwrap().len(), 1, "{json}");
    let inner = json["hookSpecificOutput"].as_object().unwrap();
    assert_eq!(inner.len(), 3, "{json}");
    assert_eq!(inner["hookEventName"], "PreToolUse");
    assert_eq!(inner["permissionDecision"], "deny");
    Some(
        inner["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .to_owned(),
    )
}

/// True when the hook denied with the reason of the code-index gate.
fn denied(output: &Output) -> bool {
    match reason_of(output) {
        Some(reason) => {
            assert_eq!(reason, CODE_INDEX_REASON);
            true
        }
        None => false,
    }
}

/// True when the hook printed nothing and exited 0.
fn silent(output: &Output) -> bool {
    reason_of(output).is_none()
}

fn path_text(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn call(
    cwd: &Path,
    tool_name: &str,
    tool_input: &Value,
    session: &str,
    agent: Option<&str>,
) -> Value {
    let mut payload = json!({
        "session_id": session,
        "transcript_path": "/dev/null",
        "cwd": path_text(cwd),
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": tool_name,
        "tool_input": tool_input,
    });
    if let Some(agent) = agent {
        payload["agent_id"] = json!(agent);
        payload["agent_type"] = json!("Explore");
    }
    payload
}

fn grep_call(cwd: &Path) -> Value {
    call(
        cwd,
        "Grep",
        &json!({"pattern": "main", "path": path_text(cwd)}),
        "s-1",
        None,
    )
}

fn grep_call_of(cwd: &Path, session: &str, agent: Option<&str>) -> Value {
    call(cwd, "Grep", &json!({"pattern": "main"}), session, agent)
}

fn bash_call(cwd: &Path, command: &str) -> Value {
    bash_call_of(cwd, command, "s-1", None)
}

fn bash_call_of(cwd: &Path, command: &str, session: &str, agent: Option<&str>) -> Value {
    call(
        cwd,
        "Bash",
        &json!({"command": command, "description": "search"}),
        session,
        agent,
    )
}

fn explore_call(cwd: &Path) -> Value {
    bash_call(cwd, "codegraph explore \"main\"")
}

fn explore_call_of(cwd: &Path, session: &str, agent: Option<&str>) -> Value {
    bash_call_of(cwd, "codegraph explore \"main\"", session, agent)
}

// --- the command line --------------------------------------------------------

#[test]
fn help_lists_the_hook_command() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .arg("--help")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("hook"), "{text}");
    assert!(
        text.contains("Commands that a coding harness runs as a hook: pre-tool"),
        "{text}"
    );
}

#[test]
fn hook_help_describes_pre_tool() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["hook", "--help"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("pre-tool"), "{text}");
    assert!(
        text.contains("Refuse a tool call until the agent did what a gate requires first"),
        "{text}"
    );
}

#[test]
fn pre_tool_help_says_what_the_hook_reads_and_prints() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["hook", "pre-tool", "--help"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("PreToolUse"), "{text}");
    assert!(text.contains("Always exits 0"), "{text}");
}

// --- what is a code search ---------------------------------------------------

#[test]
fn grep_and_glob_in_an_indexed_repo_with_no_explore_are_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for (tool, input) in [
        ("Grep", json!({"pattern": "def main"})),
        ("Glob", json!({"pattern": "**/*.py"})),
    ] {
        assert!(
            denied(&world.run(&call(&repo, tool, &input, "s-1", None))),
            "{tool}"
        );
    }
}

#[test]
fn a_shell_search_command_in_an_indexed_repo_with_no_explore_is_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for command in [
        "grep -rn main .",
        "rg main",
        "ag main",
        "ack main",
        "find . -name '*.py'",
        "git grep main",
        "cd src && rg main",
        "git status; grep -n main README.md",
        "ls src | grep main",
        "echo $(rg -l main)",
        "LC_ALL=C grep -r main .",
        "/usr/bin/grep -r main .",
        "git status\nrg main",
    ] {
        assert!(
            denied(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );
    }
}

#[test]
fn a_shell_command_that_is_no_search_gets_nothing_with_no_explore() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for command in [
        "ls -la",
        "echo grep main",
        "git log --grep main",
        "cat src/main.py",
        "npm test",
        "xgrep main",
        "git status && git diff",
    ] {
        assert!(
            silent(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );
    }
}

#[test]
fn a_tool_that_is_no_search_gets_nothing_with_no_explore() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for (tool, input) in [
        ("Read", json!({"file_path": "README.md"})),
        (
            "Edit",
            json!({"file_path": "a.py", "old_string": "a", "new_string": "b"}),
        ),
        ("mcp__other__grep", json!({"pattern": "main"})),
        // Only the shell tool is parsed as a command line.
        ("mcp__other__run", json!({"command": "rg main"})),
    ] {
        assert!(
            silent(&world.run(&call(&repo, tool, &input, "s-1", None))),
            "{tool}"
        );
    }
}

// --- where it applies --------------------------------------------------------

#[test]
fn a_search_in_a_subdirectory_of_an_indexed_repo_is_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(
        &world.run(&grep_call(&repo.join("src").join("deep")))
    ));
}

#[test]
fn a_search_in_a_repo_with_no_codegraph_directory_gets_nothing() {
    let world = World::new();
    let repo = world.repo("plain-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    assert!(silent(&world.run(&grep_call(&repo.join("src")))));
    assert!(silent(&world.run(&bash_call(&repo, "rg main"))));
}

#[test]
fn a_search_in_no_git_repo_gets_nothing() {
    let world = World::new();
    let outside = world.path("repos").join("not-a-repo");
    fs::create_dir_all(outside.join(".codegraph")).unwrap();
    assert!(silent(&world.run(&grep_call(&outside))));
}

#[test]
fn a_codegraph_directory_below_the_top_level_does_not_count() {
    let world = World::new();
    let repo = world.repo("plain-repo");
    fs::create_dir_all(repo.join("src").join(".codegraph")).unwrap();
    assert!(silent(&world.run(&grep_call(&repo.join("src")))));
}

#[test]
fn a_repo_nested_in_an_indexed_repo_has_its_own_top_level() {
    let world = World::new();
    let outer = world.indexed_repo("example-repo");
    let nested = outer.join("vendor").join("lib");
    fs::create_dir_all(nested.join(".git")).unwrap();
    assert!(silent(&world.run(&grep_call(&nested))));
}

#[test]
fn a_search_in_a_linked_worktree_of_an_indexed_repo_is_denied() {
    let world = World::new();
    let worktree = world.path("repos").join("linked-worktree");
    fs::create_dir_all(worktree.join(".codegraph")).unwrap();
    // A linked worktree has a `.git` file that points at the main repository.
    write(
        &worktree.join(".git"),
        "gitdir: /elsewhere/example-repo/.git/worktrees/linked-worktree\n",
    );
    assert!(denied(&world.run(&grep_call(&worktree))));
}

#[test]
fn a_search_outside_an_indexed_repo_does_not_open_the_gate() {
    let world = World::new();
    let plain = world.repo("plain-repo");
    let indexed = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&grep_call(&plain))));
    assert!(denied(&world.run(&grep_call(&indexed))));
}

// --- opening -----------------------------------------------------------------

#[test]
fn the_deny_has_the_exact_json_shape_and_the_configured_reason() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let output = world.run(&grep_call(&repo));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, b"");
    let expected = json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": CODE_INDEX_REASON,
        }
    });
    assert_eq!(
        serde_json::from_slice::<Value>(&output.stdout).unwrap(),
        expected
    );
}

#[test]
fn two_searches_with_no_explore_are_both_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&grep_call(&repo))));
    assert!(denied(&world.run(&bash_call(&repo, "rg main"))));
    assert!(denied(&world.run(&grep_call(&repo))));
}

#[test]
fn a_deny_writes_no_marker() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&grep_call(&repo))));
    assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
}

#[test]
fn a_search_after_an_explore_gets_nothing() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&grep_call(&repo))));

    assert!(silent(&world.run(&explore_call(&repo))));

    assert!(silent(&world.run(&grep_call(&repo))));
    assert!(silent(&world.run(&call(
        &repo,
        "Glob",
        &json!({"pattern": "**/*.py"}),
        "s-1",
        None
    ))));
    assert!(silent(&world.run(&bash_call(&repo, "rg main"))));
}

#[test]
fn each_form_of_the_opener_opens_the_gate() {
    for command in [
        "codegraph explore \"main\"",
        "codegraph explore main hook.py",
        "cd src && codegraph explore \"main\"",
        "/nix/store/abc-codegraph-1.6.2/bin/codegraph explore \"main\"",
    ] {
        let world = World::new();
        let repo = world.indexed_repo("example-repo");
        assert!(denied(&world.run(&grep_call(&repo))), "{command:?}");

        assert!(
            silent(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );

        assert!(silent(&world.run(&grep_call(&repo))), "{command:?}");
    }
}

#[test]
fn an_opener_and_a_search_in_one_command_get_nothing_and_write_one_marker() {
    for command in [
        "codegraph explore \"main\" && grep -rn main .",
        "rg -l main; codegraph explore main",
        "codegraph explore \"main\" | grep hook",
    ] {
        let world = World::new();
        let repo = world.indexed_repo("example-repo");

        assert!(
            silent(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );

        assert_eq!(world.markers("code-index-first"), [KEY_S1], "{command:?}");
        assert!(silent(&world.run(&grep_call(&repo))), "{command:?}");
    }
}

#[test]
fn a_codegraph_command_that_is_no_opener_does_not_open_the_gate() {
    for command in [
        "codegraph --version",
        "codegraph status",
        "echo codegraph explore main",
    ] {
        let world = World::new();
        let repo = world.indexed_repo("example-repo");

        assert!(
            silent(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );

        assert!(denied(&world.run(&grep_call(&repo))), "{command:?}");
        assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
    }
}

#[test]
fn an_opener_outside_the_indexed_repo_also_opens_the_gate() {
    let world = World::new();
    let plain = world.repo("plain-repo");
    let indexed = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call(&plain))));
    assert!(silent(&world.run(&grep_call(&indexed))));
}

#[test]
fn an_opener_with_no_working_directory_opens_the_gate() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut opener = explore_call(&repo);
    let _ = opener.as_object_mut().unwrap().remove("cwd");
    assert!(silent(&world.run(&opener)));
    assert!(silent(&world.run(&grep_call(&repo))));
}

// --- sessions and agents -----------------------------------------------------

#[test]
fn an_opener_of_one_session_does_not_open_another_session() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call_of(&repo, "s-1", None))));

    assert!(silent(&world.run(&grep_call_of(&repo, "s-1", None))));
    assert!(denied(&world.run(&grep_call_of(&repo, "s-2", None))));
}

#[test]
fn a_subagent_with_no_opener_is_denied_after_the_parent_opened() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call_of(&repo, "s-1", None))));

    assert!(silent(&world.run(&grep_call_of(&repo, "s-1", None))));
    assert!(denied(&world.run(&grep_call_of(
        &repo,
        "s-1",
        Some("agent-a")
    ))));
    assert!(denied(&world.run(&bash_call_of(
        &repo,
        "rg main",
        "s-1",
        Some("agent-a")
    ))));
}

#[test]
fn an_opener_of_a_subagent_opens_only_that_subagent() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call_of(
        &repo,
        "s-1",
        Some("agent-a")
    ))));

    assert!(silent(&world.run(&grep_call_of(
        &repo,
        "s-1",
        Some("agent-a")
    ))));
    assert!(denied(&world.run(&grep_call_of(
        &repo,
        "s-1",
        Some("agent-b")
    ))));
    assert!(denied(&world.run(&grep_call_of(&repo, "s-1", None))));
}

#[test]
fn the_marker_is_named_by_the_sha256_of_session_zero_byte_agent() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call_of(&repo, "s-1", None))));
    assert_eq!(world.markers("code-index-first"), [KEY_S1]);

    assert!(silent(&world.run(&explore_call_of(
        &repo,
        "s-1",
        Some("agent-a")
    ))));
    assert_eq!(world.markers("code-index-first"), [KEY_S1_AGENT_A, KEY_S1]);
}

// --- state: where the markers are --------------------------------------------

#[test]
fn the_marker_is_under_proctor_gates_in_the_state_directory_and_not_in_the_repo() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let list = |root: &Path| -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(&directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path.clone());
                }
                found.push(path);
            }
        }
        found.sort();
        found
    };
    let before = list(&repo);

    assert!(silent(&world.run(&explore_call(&repo))));

    assert_eq!(list(&repo), before);
    assert!(
        world
            .state()
            .join("proctor")
            .join("gates")
            .join("code-index-first")
            .join(KEY_S1)
            .is_file()
    );
}

#[test]
fn with_no_xdg_state_home_the_marker_is_under_home_local_state() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let run = |payload: &Value| {
        let mut command = world.command();
        let _ = command.env_remove("XDG_STATE_HOME");
        run(command, payload.to_string().as_bytes())
    };

    assert!(denied(&run(&grep_call(&repo))));
    assert!(silent(&run(&explore_call(&repo))));
    assert!(silent(&run(&grep_call(&repo))));

    let marker_dir = world
        .path("home")
        .join(".local")
        .join("state")
        .join("proctor")
        .join("gates")
        .join("code-index-first");
    assert_eq!(markers_in(&marker_dir), [KEY_S1]);
    assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
}

#[test]
fn a_relative_xdg_state_home_is_ignored() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut command = world.command();
    let _ = command.env("XDG_STATE_HOME", "relative-state");
    assert!(silent(&run(
        command,
        explore_call(&repo).to_string().as_bytes()
    )));
    let marker_dir = world
        .path("home")
        .join(".local")
        .join("state")
        .join("proctor")
        .join("gates")
        .join("code-index-first");
    assert_eq!(markers_in(&marker_dir), [KEY_S1]);
}

#[test]
fn with_no_xdg_variable_and_no_home_the_windows_directories_are_used() {
    let world = World::bare();
    let repo = world.indexed_repo("example-repo");
    write(
        &world.path("appdata").join("proctor").join("config.toml"),
        CODE_INDEX_GATE,
    );
    let run = |payload: &Value| {
        let mut command = world.command();
        let _ = command
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_STATE_HOME")
            .env_remove("HOME")
            .env("APPDATA", world.path("appdata"))
            .env("LOCALAPPDATA", world.path("localappdata"));
        run(command, payload.to_string().as_bytes())
    };

    assert!(denied(&run(&grep_call(&repo))));
    assert!(silent(&run(&explore_call(&repo))));
    assert!(silent(&run(&grep_call(&repo))));

    let marker_dir = world
        .path("localappdata")
        .join("proctor")
        .join("gates")
        .join("code-index-first");
    assert_eq!(markers_in(&marker_dir), [KEY_S1]);
}

#[test]
fn with_no_xdg_config_home_the_user_file_is_under_home_config() {
    let world = World::bare();
    let repo = world.indexed_repo("example-repo");
    write(
        &world
            .path("home")
            .join(".config")
            .join("proctor")
            .join("config.toml"),
        CODE_INDEX_GATE,
    );
    let mut command = world.command();
    let _ = command.env_remove("XDG_CONFIG_HOME");
    assert!(denied(&run(
        command,
        grep_call(&repo).to_string().as_bytes()
    )));
}

#[test]
fn a_new_marker_removes_the_markers_older_than_seven_days() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let directory = world.gate_dir("code-index-first");
    fs::create_dir_all(&directory).unwrap();
    let old = directory.join("old-marker");
    let recent = directory.join("recent-marker");
    let almost_old = directory.join("six-days-marker");
    for marker in [&old, &recent, &almost_old] {
        fs::write(marker, "").unwrap();
    }
    let age = |marker: &Path, days: u64| {
        let modified = SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60);
        fs::File::options()
            .write(true)
            .open(marker)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    };
    age(&old, 8);
    age(&almost_old, 6);

    assert!(silent(&world.run(&explore_call(&repo))));

    assert_eq!(
        markers_in(&directory),
        [
            KEY_S1.to_owned(),
            "recent-marker".to_owned(),
            "six-days-marker".to_owned()
        ]
    );
}

#[test]
fn old_markers_of_another_gate_stay() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let other = world.gate_dir("other-gate");
    fs::create_dir_all(&other).unwrap();
    let old = other.join("old-marker");
    fs::write(&old, "").unwrap();
    fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60))
        .unwrap();

    assert!(silent(&world.run(&explore_call(&repo))));

    assert_eq!(markers_in(&other), ["old-marker"]);
}

// --- robustness --------------------------------------------------------------

#[cfg(unix)]
#[test]
fn the_hook_never_runs_codegraph() {
    use std::ffi::OsString;
    use std::os::unix::fs::PermissionsExt;

    // The stub records each call in a log. A shell script runs on Unix only.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let stub_dir = world.path("stub-bin");
    let log = world.path("codegraph-calls.log");
    let stub = stub_dir.join("codegraph");
    write(
        &stub,
        &format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display()),
    );
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    let mut paths = vec![stub_dir];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let path: OsString = std::env::join_paths(paths).unwrap();
    let run_with_stub = |payload: &Value| {
        let mut command = world.command();
        let _ = command.env("PATH", &path);
        run(command, payload.to_string().as_bytes())
    };

    assert!(denied(&run_with_stub(&grep_call(&repo))));
    assert!(silent(&run_with_stub(&explore_call_of(&repo, "s-2", None))));

    assert!(!log.exists(), "the hook ran the stub codegraph");
}

#[test]
fn input_the_hook_cannot_use_prints_nothing_and_exits_0() {
    let world = World::new();
    for stdin in [
        &b""[..],
        b"not json",
        b"[1, 2]",
        br#"{"tool_name":"Grep","tool_input":{"pattern":"x"}}"#,
        br#"{"session_id":"","tool_name":"Grep"}"#,
        br#"{"session_id":"s-1"}"#,
        b"\xff\xfe",
    ] {
        assert!(
            silent(&world.run_raw(stdin)),
            "{}",
            String::from_utf8_lossy(stdin)
        );
    }
}

#[test]
fn a_missing_session_id_prints_nothing_even_in_an_indexed_repo() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut payload = grep_call(&repo);
    let _ = payload.as_object_mut().unwrap().remove("session_id");
    assert!(silent(&world.run(&payload)));
}

#[test]
fn a_missing_cwd_prints_nothing() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    // A directory that does not exist.
    assert!(silent(
        &world.run(&grep_call(&world.path("repos").join("gone")))
    ));
    // No cwd key at all.
    let mut payload = grep_call(&repo);
    let _ = payload.as_object_mut().unwrap().remove("cwd");
    assert!(silent(&world.run(&payload)));
    // A relative cwd, even when it names a directory of the hook's own working directory.
    let mut payload = grep_call(&repo);
    payload["cwd"] = json!("example-repo");
    let mut command = world.command();
    let _ = command.current_dir(world.path("repos"));
    assert!(silent(&run(command, payload.to_string().as_bytes())));
}

#[test]
fn a_config_path_that_cannot_be_read_denies() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    // A directory where the file should be: reading it fails, and it is not "not found".
    fs::remove_file(world.user_config_file()).unwrap();
    fs::create_dir_all(world.user_config_file()).unwrap();

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(path_text(&world.user_config_file())),
        "{reason}"
    );
    assert!(reason.contains("cannot read the file"), "{reason}");
}

#[test]
fn a_shell_command_that_does_not_parse_prints_nothing_with_unparsable_command_allow() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&bash_call(&repo, "grep 'main"))));
    assert!(silent(&world.run(&bash_call(&repo, "grep \"main"))));
}

#[test]
fn a_state_directory_that_cannot_be_made_gives_no_deny() {
    // With no place for the marker, an opener cannot open the gate, so a deny
    // would refuse each search of the session for ever.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let blocker = world.path("state-is-a-file");
    fs::write(&blocker, "").unwrap();
    let run_blocked = |payload: &Value| {
        let mut command = world.command();
        let _ = command.env("XDG_STATE_HOME", &blocker);
        run(command, payload.to_string().as_bytes())
    };

    assert!(silent(&run_blocked(&grep_call(&repo))));
    assert!(silent(&run_blocked(&explore_call(&repo))));
    assert!(silent(&run_blocked(&grep_call(&repo))));
}

#[test]
fn with_no_state_directory_at_all_there_is_no_deny() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut command = world.command();
    let _ = command
        .env_remove("XDG_STATE_HOME")
        .env_remove("HOME")
        .env_remove("LOCALAPPDATA")
        // The user file stays reachable through XDG_CONFIG_HOME.
        .env("XDG_CONFIG_HOME", world.path("config"));
    assert!(silent(&run(
        command,
        grep_call(&repo).to_string().as_bytes()
    )));
}

#[cfg(unix)]
#[test]
fn a_marker_directory_that_is_not_writable_gives_no_deny() {
    use std::os::unix::fs::PermissionsExt;

    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let directory = world.gate_dir("code-index-first");
    fs::create_dir_all(&directory).unwrap();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o500)).unwrap();
    // A user that ignores file modes (root) can write here anyway: skip.
    let writable = fs::write(directory.join(".mode-check"), "").is_ok();
    if writable {
        fs::remove_file(directory.join(".mode-check")).unwrap();
        eprintln!("skipped: the user can write to a directory with mode 0500");
    } else {
        assert!(silent(&world.run(&explore_call(&repo))));
        assert!(silent(&world.run(&grep_call(&repo))));
        assert_eq!(markers_in(&directory), Vec::<String>::new());
    }
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
}

#[test]
fn two_hook_calls_take_less_than_two_seconds() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let start = Instant::now();
    let first = world.run(&grep_call(&repo.join("src").join("deep")));
    let second = world.run(&bash_call(&repo, "ls -la"));
    let elapsed = start.elapsed();

    assert!(denied(&first));
    assert!(silent(&second));
    assert!(elapsed < Duration::from_secs(2), "{elapsed:?}");
}

// --- other harnesses ---------------------------------------------------------

const CODEX_SESSION: &str = "019a8c2e-4b1d-7f30-9c55-2f0e6d1a7b42";
const OPENCODE_SESSION: &str = "ses_5c2e1f0a7ffeQm3XbR8kT2aZvL";

fn codex_bash(cwd: &Path, command: &str, session: &str, agent: Option<&str>) -> Value {
    let mut payload = json!({
        "session_id": session,
        "turn_id": "019a8c2e-5d77-7a01-8e2b-6c3f9a0b1d24",
        "transcript_path": null,
        "cwd": path_text(cwd),
        "hook_event_name": "PreToolUse",
        "model": "example-model",
        "permission_mode": "default",
        "tool_name": "Bash",
        "tool_input": {"command": command},
        "tool_use_id": "call_6Yb2xQe1Lr",
    });
    if let Some(agent) = agent {
        payload["agent_id"] = json!(agent);
        payload["agent_type"] = json!("worker");
    }
    payload
}

fn opencode_call(cwd: &Path, tool_name: &str, tool_input: &Value, session: &str) -> Value {
    json!({
        "session_id": session,
        "cwd": path_text(cwd),
        "hook_event_name": "PreToolUse",
        "tool_name": tool_name,
        "tool_input": tool_input,
    })
}

fn opencode_bash(cwd: &Path, command: &str, session: &str) -> Value {
    opencode_call(
        cwd,
        "Bash",
        &json!({"command": command, "description": "Search the code"}),
        session,
    )
}

#[test]
fn a_codex_shell_search_in_an_indexed_repo_with_no_explore_is_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for command in ["rg main", "grep -rn main .", "find . -name '*.py'"] {
        assert!(
            denied(&world.run(&codex_bash(&repo, command, CODEX_SESSION, None))),
            "{command:?}"
        );
    }
}

#[test]
fn a_codex_explore_opens_the_gate_of_that_codex_session_only() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&codex_bash(
        &repo,
        "rg main",
        CODEX_SESSION,
        None
    ))));

    assert!(silent(&world.run(&codex_bash(
        &repo,
        "codegraph explore \"main\"",
        CODEX_SESSION,
        None
    ))));

    assert!(silent(&world.run(&codex_bash(
        &repo,
        "rg main",
        CODEX_SESSION,
        None
    ))));
    assert!(denied(&world.run(&codex_bash(
        &repo,
        "rg main",
        "019a8c2f-0000-7000-8000-000000000001",
        None
    ))));
}

#[test]
fn a_codex_subagent_with_no_explore_is_denied_after_the_parent_explored() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&codex_bash(
        &repo,
        "codegraph explore \"main\"",
        CODEX_SESSION,
        None
    ))));

    assert!(silent(&world.run(&codex_bash(
        &repo,
        "rg main",
        CODEX_SESSION,
        None
    ))));
    assert!(denied(&world.run(&codex_bash(
        &repo,
        "rg main",
        CODEX_SESSION,
        Some("019a8c30-1111-7000-8000-00000000000a")
    ))));
}

#[test]
fn a_codex_shell_command_that_is_no_search_gets_nothing() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&codex_bash(
        &repo,
        "git status",
        CODEX_SESSION,
        None
    ))));
}

#[test]
fn an_opencode_search_in_an_indexed_repo_with_no_explore_is_denied() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for (tool, input) in [
        (
            "Bash",
            json!({"command": "rg main", "description": "Search the code"}),
        ),
        (
            "Bash",
            json!({"command": "grep -rn main .", "description": "Search", "workdir": "src", "timeout": 120_000}),
        ),
        (
            "Grep",
            json!({"pattern": "def main", "path": "src", "include": "*.py"}),
        ),
        ("Glob", json!({"pattern": "**/*.py"})),
    ] {
        assert!(
            denied(&world.run(&opencode_call(&repo, tool, &input, OPENCODE_SESSION))),
            "{tool} {input}"
        );
    }
}

#[test]
fn an_opencode_explore_opens_the_gate_of_that_opencode_session_only() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let grep = |session: &str| opencode_call(&repo, "Grep", &json!({"pattern": "main"}), session);
    assert!(denied(&world.run(&grep(OPENCODE_SESSION))));

    assert!(silent(&world.run(&opencode_bash(
        &repo,
        "codegraph explore \"main\"",
        OPENCODE_SESSION
    ))));

    assert!(silent(&world.run(&grep(OPENCODE_SESSION))));
    assert!(silent(&world.run(&opencode_bash(
        &repo,
        "rg main",
        OPENCODE_SESSION
    ))));
    assert!(denied(&world.run(&opencode_bash(
        &repo,
        "rg main",
        "ses_5c2e1f0a8ffeChildSession01"
    ))));
}

// --- configuration -----------------------------------------------------------

#[test]
fn with_no_configuration_every_call_prints_nothing() {
    let world = World::bare();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&grep_call(&repo))));
    assert!(silent(&world.run(&bash_call(&repo, "rg main"))));
    assert!(silent(&world.run(&explore_call(&repo))));
    assert!(
        !world.state().join("proctor").exists(),
        "no gate, no marker"
    );
}

#[test]
fn a_repository_gate_applies_only_in_that_repository() {
    let world = World::bare();
    let gated = world.repo("gated-repo");
    let other = world.repo("other-repo");
    for repo in [&gated, &other] {
        fs::create_dir_all(repo.join("src")).unwrap();
    }
    write(
        &gated.join(".proctor").join("config.toml"),
        &gate_toml(
            "read-glossary-first",
            "src",
            &["prepare", "session"],
            "Run prepare session first.",
            "deny",
        ),
    );

    assert_eq!(
        reason_of(&world.run(&grep_call(&gated))).as_deref(),
        Some("Run prepare session first.")
    );
    // Any directory below the top level uses the top level's file.
    assert_eq!(
        reason_of(&world.run(&grep_call(&gated.join("src")))).as_deref(),
        Some("Run prepare session first.")
    );
    assert_eq!(reason_of(&world.run(&grep_call(&other))), None);

    assert_eq!(
        reason_of(&world.run(&bash_call(&gated, "prepare session now"))),
        None
    );
    assert_eq!(reason_of(&world.run(&grep_call(&gated))), None);
    assert_eq!(
        world.markers("read-glossary-first"),
        [KEY_S1],
        "the marker is under the repository gate's id"
    );
}

#[test]
fn a_repository_nested_in_a_gated_repository_does_not_use_the_outer_file() {
    let world = World::bare();
    let outer = world.repo("gated-repo");
    fs::create_dir_all(outer.join("src")).unwrap();
    write(
        &outer.join(".proctor").join("config.toml"),
        &gate_toml("outer-gate", "src", &["prepare"], "Outer reason.", "deny"),
    );
    let nested = outer.join("vendor").join("lib");
    fs::create_dir_all(nested.join(".git")).unwrap();
    fs::create_dir_all(nested.join("src")).unwrap();

    assert_eq!(reason_of(&world.run(&grep_call(&nested))), None);
    assert_eq!(
        reason_of(&world.run(&grep_call(&outer))).as_deref(),
        Some("Outer reason.")
    );
}

#[test]
fn a_repository_gate_with_the_id_of_a_user_gate_replaces_it() {
    let world = World::new();
    let replaced = world.indexed_repo("replaced-repo");
    let plain = world.indexed_repo("plain-repo");
    write(
        &replaced.join(".proctor").join("config.toml"),
        &gate_toml(
            "code-index-first",
            ".codegraph",
            &["prepare"],
            "The repository reason.",
            "deny",
        ),
    );

    // The repository gate: its reason, and its opener.
    assert_eq!(
        reason_of(&world.run(&grep_call(&replaced))).as_deref(),
        Some("The repository reason.")
    );
    assert_eq!(
        reason_of(&world.run(&explore_call(&replaced))),
        None,
        "the user opener is gone with the user gate"
    );
    assert_eq!(
        reason_of(&world.run(&grep_call(&replaced))).as_deref(),
        Some("The repository reason.")
    );
    assert_eq!(
        reason_of(&world.run(&bash_call(&replaced, "prepare"))),
        None
    );
    assert_eq!(reason_of(&world.run(&grep_call(&replaced))), None);

    // Another repository keeps the user gate. The marker of the replaced gate
    // is the marker of that id, so this call is of another session.
    assert!(denied(&world.run(&grep_call_of(&plain, "s-2", None))));
}

#[test]
fn two_gates_that_both_deny_give_one_object_with_both_reasons() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut config = CODE_INDEX_GATE.to_owned();
    config.push('\n');
    config.push_str(&gate_toml(
        "second-gate",
        ".codegraph",
        &["second-opener"],
        "Second reason.",
        "deny",
    ));
    world.write_user_config(&config);

    let output = world.run(&grep_call(&repo));

    assert_eq!(
        reason_of(&output),
        Some(format!("{CODE_INDEX_REASON}\n\nSecond reason."))
    );
    // One JSON object, and nothing after it.
    let mut stream = serde_json::Deserializer::from_slice(&output.stdout).into_iter::<Value>();
    assert!(stream.next().unwrap().is_ok());
    assert!(stream.next().is_none());
}

#[test]
fn opening_one_gate_does_not_open_another_gate_of_the_same_session() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut config = CODE_INDEX_GATE.to_owned();
    config.push('\n');
    config.push_str(&gate_toml(
        "second-gate",
        ".codegraph",
        &["second-opener"],
        "Second reason.",
        "deny",
    ));
    world.write_user_config(&config);

    // The opener holds no search, so the second gate does not guard it.
    assert!(reason_of(&world.run(&explore_call(&repo))).is_none());
    assert_eq!(world.markers("code-index-first"), [KEY_S1]);
    assert_eq!(world.markers("second-gate"), Vec::<String>::new());

    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Second reason.")
    );

    assert!(reason_of(&world.run(&bash_call(&repo, "second-opener"))).is_none());
    assert_eq!(world.markers("second-gate"), [KEY_S1]);
    assert!(silent(&world.run(&grep_call(&repo))));
}

#[test]
fn a_call_that_opens_one_gate_is_still_denied_by_another_gate_that_guards_it() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut config = CODE_INDEX_GATE.to_owned();
    config.push('\n');
    config.push_str(&gate_toml(
        "second-gate",
        ".codegraph",
        &["second-opener"],
        "Second reason.",
        "deny",
    ));
    world.write_user_config(&config);

    let output = world.run(&bash_call(&repo, "codegraph explore main && rg main"));

    assert_eq!(reason_of(&output).as_deref(), Some("Second reason."));
    assert_eq!(world.markers("code-index-first"), [KEY_S1]);
}

#[test]
fn a_user_file_that_is_not_toml_denies_and_names_the_file_and_the_error() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config("[[gate\nid = ");

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(path_text(&world.user_config_file())),
        "{reason}"
    );
    assert!(reason.contains("TOML parse error"), "{reason}");
    assert_eq!(
        reason_of(&world.run(&bash_call(&repo, "rg main"))),
        Some(reason)
    );
    // A call that no action class concerns is not refused: the file can be read and fixed.
    assert!(silent(&world.run(&call(
        &repo,
        "Read",
        &json!({"file_path": "a.md"}),
        "s-1",
        None
    ))));
    assert!(silent(&world.run(&bash_call(&repo, "cat config.toml"))));
}

#[test]
fn a_broken_file_gives_nothing_outside_a_git_repository_and_with_no_cwd() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config("[[gate\nid = ");
    let outside = world.path("repos").join("not-a-repo");
    fs::create_dir_all(&outside).unwrap();

    assert!(silent(&world.run(&grep_call(&outside))));
    assert!(silent(&world.run(&bash_call(&outside, "rg main"))));
    let mut payload = grep_call(&repo);
    let _ = payload.as_object_mut().unwrap().remove("cwd");
    assert!(silent(&world.run(&payload)));
    // In a repository, the same file is visible at once.
    assert!(reason_of(&world.run(&grep_call(&repo))).is_some());
}

#[test]
fn a_repository_file_that_is_not_toml_denies_only_in_that_repository() {
    let world = World::new();
    let broken = world.indexed_repo("broken-repo");
    let healthy = world.indexed_repo("healthy-repo");
    let file = broken.join(".proctor").join("config.toml");
    write(&file, "not = [valid");

    let reason = reason_of(&world.run(&grep_call(&broken))).unwrap();

    assert!(reason.contains(path_text(&file)), "{reason}");
    assert!(reason.contains("TOML parse error"), "{reason}");
    assert!(denied(&world.run(&grep_call(&healthy))));
}

#[test]
fn a_gate_with_an_unknown_action_class_denies_and_names_the_file_and_the_error() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&CODE_INDEX_GATE.replace("code-search", "code-serach"));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(path_text(&world.user_config_file())),
        "{reason}"
    );
    assert!(reason.contains("code-index-first"), "{reason}");
    assert!(reason.contains("code-serach"), "{reason}");
}

#[test]
fn a_gate_with_an_unknown_field_denies_also_with_unparsable_command_allow() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    // The code-index gate sets `unparsable-command = "allow"`: that does not hide the typo.
    world.write_user_config(&CODE_INDEX_GATE.replace("reason =", "reasn ="));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(path_text(&world.user_config_file())),
        "{reason}"
    );
    assert!(reason.contains("reasn"), "{reason}");
}

#[test]
fn a_broken_gate_whose_when_was_read_and_does_not_hold_gives_nothing() {
    let world = World::new();
    let plain = world.repo("plain-repo");
    for (name, config) in [
        (
            "unknown field",
            CODE_INDEX_GATE.replace("reason =", "reasn ="),
        ),
        (
            "unknown action class",
            CODE_INDEX_GATE.replace("code-search", "code-serach"),
        ),
    ] {
        world.write_user_config(&config);
        assert!(silent(&world.run(&grep_call(&plain))), "{name}");
        assert!(silent(&world.run(&bash_call(&plain, "rg main"))), "{name}");
        let indexed = world.indexed_repo(&format!("indexed-{}", name.replace(' ', "-")));
        assert!(
            reason_of(&world.run(&grep_call(&indexed))).is_some(),
            "{name}: the gate still denies where its `when` holds"
        );
    }
}

#[test]
fn a_broken_gate_with_an_unclassifiable_command_denies_where_it_could_apply() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&CODE_INDEX_GATE.replace("reason =", "reasn ="));
    assert!(reason_of(&world.run(&bash_call(&repo, "rg 'main"))).is_some());
}

#[test]
fn an_unknown_top_level_key_denies_so_a_typo_cannot_disable_a_gate() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&CODE_INDEX_GATE.replace("[[gate]]", "[[gates]]"));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(path_text(&world.user_config_file())),
        "{reason}"
    );
    assert!(reason.contains("gates"), "{reason}");
}

#[test]
fn a_broken_gate_denies_even_with_unparsable_command_allow_and_a_good_gate_still_works() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut config = gate_toml(
        "broken-gate",
        ".codegraph",
        &["prepare"],
        "Never used.",
        "allow",
    )
    .replace("code-search", "no-such-class");
    config.push('\n');
    config.push_str(CODE_INDEX_GATE);
    world.write_user_config(&config);

    // The good gate is closed: its reason comes first, then the broken gate's.
    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();
    assert!(reason.starts_with(CODE_INDEX_REASON), "{reason}");
    assert!(reason.contains("broken-gate"), "{reason}");
    assert!(reason.contains("no-such-class"), "{reason}");

    // The good gate opens; the broken gate keeps its deny until it is fixed.
    assert!(reason_of(&world.run(&explore_call(&repo))).is_none());
    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();
    assert!(reason.contains("broken-gate"), "{reason}");
    assert!(!reason.contains(CODE_INDEX_REASON), "{reason}");
}

#[test]
fn a_gate_with_no_opener_word_or_an_unsafe_or_repeated_id_denies() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let strict = CODE_INDEX_GATE.replace(
        "unparsable-command = \"allow\"",
        "unparsable-command = \"deny\"",
    );
    for (name, config) in [
        (
            "empty opener",
            strict.replace("[\"codegraph\", \"explore\"]", "[]"),
        ),
        (
            "path in the id",
            strict.replace("code-index-first", "../escape"),
        ),
        ("empty id", strict.replace("code-index-first", "")),
        (
            "id with a leading dot",
            strict.replace("code-index-first", ".hidden"),
        ),
        ("repeated id", format!("{strict}\n{strict}")),
        ("gate is not a table array", "gate = 3\n".to_owned()),
    ] {
        world.write_user_config(&config);
        let output = world.run(&grep_call(&repo));
        let reason = reason_of(&output);
        if name == "repeated id" {
            // The first gate works; the second is refused as a repeat.
            let reason = reason.unwrap();
            assert!(
                reason.contains("the gate id `code-index-first` is used twice"),
                "{name}: {reason}"
            );
            assert!(
                reason.contains(path_text(&world.user_config_file())),
                "{name}"
            );
        } else {
            let reason = reason.unwrap_or_else(|| panic!("{name}: no deny"));
            assert!(
                reason.contains(path_text(&world.user_config_file())),
                "{name}: {reason}"
            );
        }
    }
    assert!(!world.state().join("..").join("escape").exists());
}

#[test]
fn an_unclosed_quote_is_decided_by_unparsable_command() {
    // Allow: nothing (the code-index gate).
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&bash_call(&repo, "rg 'main"))));

    // Deny: a deny with the gate's reason.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&CODE_INDEX_GATE.replace(
        "unparsable-command = \"allow\"",
        "unparsable-command = \"deny\"",
    ));
    assert!(denied(&world.run(&bash_call(&repo, "rg 'main"))));
    // The default is deny.
    world.write_user_config(&CODE_INDEX_GATE.replace("unparsable-command = \"allow\"\n", ""));
    assert!(denied(&world.run(&bash_call(&repo, "rg 'main"))));

    // A repository where the gate does not apply is not touched.
    let plain = world.repo("plain-repo");
    assert!(silent(&world.run(&bash_call(&plain, "rg 'main"))));

    // An open gate lets the unclosed command through.
    assert!(silent(&world.run(&explore_call(&repo))));
    assert!(silent(&world.run(&bash_call(&repo, "rg 'main"))));
}

#[test]
fn an_unclosed_quote_does_not_open_a_gate() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(
        &world.run(&bash_call(&repo, "codegraph explore 'main"))
    ));
    assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
    assert!(denied(&world.run(&grep_call(&repo))));
}

#[test]
fn a_gate_with_a_one_word_opener_and_its_own_path_works() {
    let world = World::bare();
    let repo = world.repo("example-repo");
    fs::create_dir_all(repo.join("docs")).unwrap();
    world.write_user_config(&gate_toml(
        "docs-first",
        "docs",
        &["tool"],
        "Run tool first.",
        "deny",
    ));

    assert_eq!(
        reason_of(&world.run(&bash_call(&repo, "grep x"))).as_deref(),
        Some("Run tool first.")
    );
    assert!(reason_of(&world.run(&bash_call(&repo, "tool"))).is_none());
    assert!(reason_of(&world.run(&bash_call(&repo, "grep x"))).is_none());
}

#[test]
fn a_broken_repository_gate_replaces_the_user_gate_with_its_id() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let file = repo.join(".proctor").join("config.toml");
    write(
        &file,
        &CODE_INDEX_GATE
            .replace("reason =", "reasn =")
            .replace("Run `codegraph", "Run `other-tool"),
    );

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(reason.contains(path_text(&file)), "{reason}");
    assert!(reason.contains("reasn"), "{reason}");
    assert!(
        !reason.contains(CODE_INDEX_REASON),
        "the user gate is replaced: {reason}"
    );
    assert!(
        !reason.contains("codegraph explore"),
        "the user gate's reason does not appear: {reason}"
    );
}

#[test]
fn a_path_exists_value_that_is_absolute_or_has_a_parent_component_makes_the_gate_broken() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    for (name, path) in [
        ("absolute", "/"),
        ("parent", "../example-repo/.codegraph"),
        ("inner parent", "src/../.codegraph"),
    ] {
        world.write_user_config(&CODE_INDEX_GATE.replace(
            "path-exists = \".codegraph\"",
            &format!("path-exists = {path:?}"),
        ));

        let reason =
            reason_of(&world.run(&grep_call(&repo))).unwrap_or_else(|| panic!("{name}: no deny"));

        assert!(reason.contains("path-exists"), "{name}: {reason}");
        assert!(
            reason.contains(path_text(&world.user_config_file())),
            "{name}: {reason}"
        );
        assert!(
            !reason.contains(CODE_INDEX_REASON),
            "{name}: the gate is broken, not used: {reason}"
        );
    }
}
