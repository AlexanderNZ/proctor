//! Black-box tests of `proctor hook pre-tool` and `proctor hook post-tool`: run
//! the built binary, give it a hook input on stdin, read stdout, the exit code
//! and the marker files. The before-hook decides and writes nothing. The
//! after-hook records, so the tests that open a gate drive the after-hook.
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

/// What every refusal ends with: the agent retries after it did what was asked.
const RETRY_NOTE: &str = "When you have done this, send the same tool call again. A call that you sent in one batch with the step it needs is refused once: sending it again after the step has finished works.";

/// What a refusal of a gate holds when the after-hook never ran in the session.
const NOT_INSTALLED_NOTE: &str = "proctor's post-tool hook has not run in this session. If it is not installed, proctor cannot see what you did, and this call stays refused. Ask a maintainer to add `proctor hook post-tool` to the harness hooks: see \"Harness setup\" in the proctor README.";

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

    /// The before-hook command with the environment of this world.
    fn command(&self) -> Command {
        self.hook_command("pre-tool")
    }

    /// The after-hook command with the environment of this world.
    fn post_command(&self) -> Command {
        self.hook_command("post-tool")
    }

    fn hook_command(&self, hook: &str) -> Command {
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
            .args(["hook", hook]);
        command
    }

    fn run_raw(&self, stdin: &[u8]) -> Output {
        run(self.command(), stdin)
    }

    fn run(&self, payload: &Value) -> Output {
        run(self.command(), payload.to_string().as_bytes())
    }

    /// Run the after-hook on a call that finished with the Claude Code
    /// result of a shell command, and check that it printed nothing.
    fn after(&self, call: &Value) {
        self.after_with(call, &claude_response());
    }

    /// Run the after-hook on a finished call with the given `tool_response`.
    fn after_with(&self, call: &Value, response: &Value) {
        let output = self.post_run(&finished(call, response));
        assert_post_silent(&output);
    }

    fn post_run(&self, payload: &Value) -> Output {
        run(self.post_command(), payload.to_string().as_bytes())
    }
}

/// The `tool_response` of a Claude Code shell command. `PostToolUse` fires on
/// success only, so it holds no exit status.
fn claude_response() -> Value {
    json!({"stdout": "found 3 symbols", "stderr": "", "interrupted": false, "isImage": false})
}

/// The `PostToolUse` input of a call: the call's own fields and its result.
fn finished(call: &Value, response: &Value) -> Value {
    let mut payload = call.clone();
    payload["hook_event_name"] = json!("PostToolUse");
    payload["tool_response"] = response.clone();
    payload
}

/// The after-hook prints nothing on stdout and stderr, and exits 0.
fn assert_post_silent(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "the after-hook exits 0");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "the after-hook prints nothing"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

fn run(mut command: Command, stdin: &[u8]) -> Output {
    command.write_stdin(stdin).output().unwrap()
}

/// Run the after-hook command as given, on a call that finished.
fn run_after(command: Command, call: &Value) {
    let payload = finished(call, &claude_response());
    assert_post_silent(&run(command, payload.to_string().as_bytes()));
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

/// The whole reason of a deny, or `None` when the hook printed nothing. A deny
/// must be exactly one JSON object of the harness shape, and the exit code is 0.
fn raw_reason_of(output: &Output) -> Option<String> {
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

/// The reasons of the gates in a deny, or `None` when the hook printed
/// nothing. Every refusal ends with the retry note: this checks that, and
/// leaves it out, with the not-installed note.
fn reason_of(output: &Output) -> Option<String> {
    let raw = raw_reason_of(output)?;
    let retry = format!("\n\n{RETRY_NOTE}");
    assert!(
        raw.ends_with(&retry),
        "a refusal ends with the retry note: {raw}"
    );
    let without_retry = &raw[..raw.len() - retry.len()];
    let reasons = without_retry
        .strip_suffix(&format!("\n\n{NOT_INSTALLED_NOTE}"))
        .unwrap_or(without_retry);
    Some(reasons.to_owned())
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

/// A path as an agent writes it in a shell command: `/` between the folder
/// names on every OS. A shell reads `\` as an escape, so a Windows path with
/// backslashes loses them there. Git Bash, the shell of Claude Code on
/// Windows, takes `C:/dir/file`.
fn shell_path(path: &Path) -> String {
    path_text(path).replace('\\', "/")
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
        text.contains("Commands that a coding harness runs as a hook: pre-tool and post-tool"),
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
fn hook_help_describes_post_tool() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["hook", "--help"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("post-tool"), "{text}");
    assert!(
        text.contains("Record what a finished tool call did"),
        "{text}"
    );
}

#[test]
fn post_tool_help_says_what_the_hook_reads_and_prints() {
    let output = Command::cargo_bin("proctor")
        .unwrap()
        .args(["hook", "post-tool", "--help"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("PostToolUse"), "{text}");
    assert!(text.contains("Prints nothing"), "{text}");
    assert!(text.contains("Always exits 0"), "{text}");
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
            "permissionDecisionReason": format!(
                "{CODE_INDEX_REASON}\n\n{NOT_INSTALLED_NOTE}\n\n{RETRY_NOTE}"
            ),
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
    world.after(&explore_call(&repo));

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

        world.after(&bash_call(&repo, command));

        assert!(silent(&world.run(&grep_call(&repo))), "{command:?}");
    }
}

#[test]
fn an_opener_and_a_search_in_one_command_are_refused_once_and_the_retry_goes_through() {
    for command in [
        "codegraph explore \"main\" && grep -rn main .",
        "rg -l main; codegraph explore main",
        "codegraph explore \"main\" | grep hook",
    ] {
        let world = World::new();
        let repo = world.indexed_repo("example-repo");

        // The before-hook cannot know that the explore will finish.
        assert!(
            denied(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );
        assert_eq!(world.markers("code-index-first"), Vec::<String>::new());

        world.after(&bash_call(&repo, command));

        assert_eq!(world.markers("code-index-first"), [KEY_S1], "{command:?}");
        assert!(
            silent(&world.run(&bash_call(&repo, command))),
            "{command:?}"
        );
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

        world.after(&bash_call(&repo, command));

        assert!(denied(&world.run(&grep_call(&repo))), "{command:?}");
        assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
    }
}

#[test]
fn an_opener_outside_the_indexed_repo_also_opens_the_gate() {
    let world = World::new();
    let plain = world.repo("plain-repo");
    let indexed = world.indexed_repo("example-repo");
    world.after(&explore_call(&plain));
    assert!(silent(&world.run(&grep_call(&indexed))));
}

#[test]
fn an_opener_with_no_working_directory_opens_the_gate() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut opener = explore_call(&repo);
    let _ = opener.as_object_mut().unwrap().remove("cwd");
    world.after(&opener);
    assert!(silent(&world.run(&grep_call(&repo))));
}

// --- sessions and agents -----------------------------------------------------

#[test]
fn an_opener_of_one_session_does_not_open_another_session() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.after(&explore_call_of(&repo, "s-1", None));

    assert!(silent(&world.run(&grep_call_of(&repo, "s-1", None))));
    assert!(denied(&world.run(&grep_call_of(&repo, "s-2", None))));
}

#[test]
fn a_subagent_with_no_opener_is_denied_after_the_parent_opened() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.after(&explore_call_of(&repo, "s-1", None));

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
    world.after(&explore_call_of(&repo, "s-1", Some("agent-a")));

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
    world.after(&explore_call_of(&repo, "s-1", None));
    assert_eq!(world.markers("code-index-first"), [KEY_S1]);

    world.after(&explore_call_of(&repo, "s-1", Some("agent-a")));
    assert_eq!(world.markers("code-index-first"), [KEY_S1_AGENT_A, KEY_S1]);
}

// --- the after-hook records, the before-hook only decides ---------------------

/// The path and the bytes of every file under `root`, for a before-and-after
/// comparison. A directory counts too, so an empty directory is a difference.
fn tree(root: &Path) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path.clone());
                found.push((path, None));
            } else {
                let bytes = fs::read(&path).unwrap();
                found.push((path, Some(bytes)));
            }
        }
    }
    found.sort();
    found
}

#[test]
fn the_before_hook_writes_no_file_on_any_path() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    // A marker that is old enough for a write to remove it.
    let old = world.gate_dir("code-index-first").join("old-marker");
    write(&old, "");
    fs::File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60))
        .unwrap();
    let state_before = tree(&world.state());
    let repo_before = tree(&repo);

    // A deny, the call that used to open the gate, a call of no gate, a call
    // with an unclosed quote, a Read, a call of a second session and agent.
    for payload in [
        grep_call(&repo),
        bash_call(&repo, "rg main"),
        explore_call(&repo),
        bash_call(&repo, "codegraph explore \"main\" && rg main"),
        bash_call(&repo, "codegraph explore 'main"),
        bash_call(&repo, "ls"),
        call(&repo, "Read", &json!({"file_path": "a.md"}), "s-1", None),
        grep_call_of(&repo, "s-2", Some("agent-a")),
    ] {
        let _ = world.run(&payload);
    }

    assert_eq!(tree(&world.state()), state_before);
    assert_eq!(tree(&repo), repo_before);
}

#[test]
fn the_before_hook_makes_no_state_directory() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&grep_call(&repo))));
    assert!(silent(&world.run(&explore_call(&repo))));
    assert!(
        !world.state().join("proctor").exists(),
        "the before-hook made a directory"
    );
}

#[test]
fn an_explore_in_the_before_hook_does_not_open_the_gate() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(silent(&world.run(&explore_call(&repo))));
    assert!(denied(&world.run(&grep_call(&repo))));
    assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
}

#[test]
fn a_claude_code_explore_that_failed_does_not_open_the_gate() {
    // Claude Code reports no exit status. It sends a failed call to the
    // separate event `PostToolUseFailure`, with an `error` field and no
    // `tool_response` (docs/design/read-first-gate.md). Only that event keeps a
    // failed explore from opening the gate. proctor skips it, also when a
    // configuration wires it to the after-hook.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut failed = explore_call(&repo);
    failed["hook_event_name"] = json!("PostToolUseFailure");
    failed["error"] = json!("Command exited with non-zero status code 1");
    failed["is_interrupt"] = json!(false);

    assert_post_silent(&world.post_run(&failed));

    assert_eq!(world.markers("code-index-first"), Vec::<String>::new());
    assert!(denied(&world.run(&grep_call(&repo))));
}

#[test]
fn any_finished_codex_explore_opens_the_gate_also_one_that_failed() {
    // A Codex shell result holds the output text only, with no exit status
    // (docs/design/read-first-gate.md). proctor does not guess success from
    // the text, so a failed explore opens the gate in Codex.
    let responses = [
        codex_response("found 3 symbols"),
        codex_response("error: no index in this directory"),
        // The text of an object that has a status. Codex does not send it, and
        // proctor does not read a status from a Codex result.
        json!(r#"{"output":"no index","metadata":{"exit_code":2,"duration_seconds":0.1}}"#),
        json!({"output": "no index", "metadata": {"exit_code": 1, "duration_seconds": 0.1}}),
        json!("a text that is not JSON {"),
        json!(null),
    ];
    for response in responses {
        let world = World::new();
        let repo = world.indexed_repo("example-repo");

        world.after_with(
            &codex_bash(&repo, "codegraph explore \"main\"", CODEX_SESSION, None),
            &response,
        );

        assert_eq!(world.markers("code-index-first").len(), 1, "{response}");
        assert!(
            silent(&world.run(&codex_bash(&repo, "rg main", CODEX_SESSION, None))),
            "{response}"
        );
    }
}

#[test]
fn a_claude_code_explore_that_succeeded_opens_the_gate() {
    // A Claude Code `PostToolUse` fires on success only, so it holds no exit status.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");

    world.after_with(&explore_call(&repo), &claude_response());

    assert_eq!(world.markers("code-index-first").len(), 1);
    assert!(silent(&world.run(&grep_call(&repo))));
}

#[test]
fn the_after_hook_prints_nothing_and_exits_0_on_every_input() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let good = finished(&explore_call(&repo), &claude_response());
    let mut no_response = good.clone();
    let _ = no_response.as_object_mut().unwrap().remove("tool_response");
    let mut no_session = good.clone();
    let _ = no_session.as_object_mut().unwrap().remove("session_id");
    let blocker = world.path("state-is-a-file");
    fs::write(&blocker, "").unwrap();

    let mut inputs: Vec<Vec<u8>> = vec![
        b"".to_vec(),
        b"not json".to_vec(),
        b"[1, 2]".to_vec(),
        b"null".to_vec(),
        b"\xff\xfe".to_vec(),
        br#"{"session_id":"","tool_name":"Bash"}"#.to_vec(),
        br#"{"session_id":"s-1"}"#.to_vec(),
        br#"{"session_id":"s-1","tool_name":"Bash","tool_response":7}"#.to_vec(),
        no_response.to_string().into_bytes(),
        no_session.to_string().into_bytes(),
        good.to_string().into_bytes(),
    ];
    // A broken configuration file is no reason to print anything.
    world.write_user_config("[[gate\nid = ");
    inputs.push(good.to_string().into_bytes());

    for stdin in &inputs {
        assert_post_silent(&run(world.post_command(), stdin));
    }
    // A state directory that cannot be made.
    let mut command = world.post_command();
    let _ = command.env("XDG_STATE_HOME", &blocker);
    assert_post_silent(&run(command, good.to_string().as_bytes()));
}

#[test]
fn a_refusal_before_any_after_hook_says_the_post_tool_hook_is_not_installed() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");

    let raw = raw_reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert_eq!(
        raw,
        format!("{CODE_INDEX_REASON}\n\n{NOT_INSTALLED_NOTE}\n\n{RETRY_NOTE}")
    );
}

#[test]
fn a_refusal_after_the_after_hook_ran_does_not_say_it_is_not_installed() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    // Any call that finished shows the hook is installed: not only an opener.
    world.after(&bash_call(&repo, "ls"));

    let raw = raw_reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert_eq!(raw, format!("{CODE_INDEX_REASON}\n\n{RETRY_NOTE}"));
}

#[test]
fn the_note_that_the_after_hook_ran_is_of_one_session_and_covers_its_subagents() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.after(&bash_call_of(&repo, "ls", "s-1", None));

    // Another session: the hook has not run there.
    let other = raw_reason_of(&world.run(&grep_call_of(&repo, "s-2", None))).unwrap();
    assert!(other.contains(NOT_INSTALLED_NOTE), "{other}");
    // A subagent of the session: the hook is installed for the whole session.
    let agent = raw_reason_of(&world.run(&grep_call_of(&repo, "s-1", Some("agent-a")))).unwrap();
    assert_eq!(agent, format!("{CODE_INDEX_REASON}\n\n{RETRY_NOTE}"));
}

#[test]
fn an_after_hook_that_ran_only_in_an_ungated_folder_still_shows_the_hook_is_installed() {
    let world = World::bare();
    let gated = world.repo("gated-repo");
    let ungated = world.repo("ungated-repo");
    fs::create_dir_all(gated.join("src")).unwrap();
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
    // The after-hook runs in a folder with no gate. It ran in this session.
    world.after(&bash_call(&ungated, "ls"));

    let raw = raw_reason_of(&world.run(&grep_call(&gated))).unwrap();

    assert_eq!(raw, format!("Run prepare session first.\n\n{RETRY_NOTE}"));
}

#[test]
fn every_refusal_tells_the_agent_to_retry_after_it_did_what_was_asked() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.after(&bash_call(&repo, "ls"));
    // A refusal of a gate, with the not-installed note left out.
    let gate = raw_reason_of(&world.run(&grep_call(&repo))).unwrap();
    assert!(gate.ends_with(RETRY_NOTE), "{gate}");
    // A refusal of a broken gate.
    world.write_user_config("[[gate\nid = ");
    let broken = raw_reason_of(&world.run(&grep_call(&repo))).unwrap();
    assert!(broken.contains("TOML parse error"), "{broken}");
    assert!(broken.ends_with(&format!("\n\n{RETRY_NOTE}")), "{broken}");
    assert!(
        !broken.contains(NOT_INSTALLED_NOTE),
        "a broken file is no sign of a missing hook: {broken}"
    );
}

#[test]
fn two_refusals_in_one_output_have_one_retry_note() {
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
    world.after(&bash_call(&repo, "ls"));

    let raw = raw_reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert_eq!(
        raw,
        format!("{CODE_INDEX_REASON}\n\nSecond reason.\n\n{RETRY_NOTE}")
    );
}

#[test]
fn an_explore_that_finishes_after_it_was_sent_with_a_search_lets_the_retry_through() {
    // The agent sends the opener and the search in one batch: the before-hook
    // refuses the search once, the explore finishes, and the retry goes through.
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    assert!(denied(&world.run(&grep_call(&repo))));
    world.after(&explore_call(&repo));
    assert!(silent(&world.run(&grep_call(&repo))));
}

#[test]
fn an_old_note_is_removed_when_a_new_note_is_written() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let directory = world.state().join("proctor").join("post-tool-ran");
    write(&directory.join("old-note"), "");
    fs::File::options()
        .write(true)
        .open(directory.join("old-note"))
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60))
        .unwrap();

    world.after(&bash_call(&repo, "ls"));

    assert_eq!(markers_in(&directory), [KEY_S1]);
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

    world.after(&explore_call(&repo));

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
    let without_state_home = |mut command: Command| {
        let _ = command.env_remove("XDG_STATE_HOME");
        command
    };
    let run = |payload: &Value| {
        run(
            without_state_home(world.command()),
            payload.to_string().as_bytes(),
        )
    };

    assert!(denied(&run(&grep_call(&repo))));
    run_after(
        without_state_home(world.post_command()),
        &explore_call(&repo),
    );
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
    let mut command = world.post_command();
    let _ = command.env("XDG_STATE_HOME", "relative-state");
    run_after(command, &explore_call(&repo));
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
    let on_windows = |mut command: Command| {
        let _ = command
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("XDG_STATE_HOME")
            .env_remove("HOME")
            .env("APPDATA", world.path("appdata"))
            .env("LOCALAPPDATA", world.path("localappdata"));
        command
    };
    let run = |payload: &Value| run(on_windows(world.command()), payload.to_string().as_bytes());

    assert!(denied(&run(&grep_call(&repo))));
    run_after(on_windows(world.post_command()), &explore_call(&repo));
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

    world.after(&explore_call(&repo));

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

    world.after(&explore_call(&repo));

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
    let with_stub = |mut command: Command| {
        let _ = command.env("PATH", &path);
        command
    };

    assert!(denied(&run(
        with_stub(world.command()),
        grep_call(&repo).to_string().as_bytes()
    )));
    assert!(silent(&run(
        with_stub(world.command()),
        explore_call_of(&repo, "s-2", None).to_string().as_bytes()
    )));
    run_after(
        with_stub(world.post_command()),
        &explore_call_of(&repo, "s-2", None),
    );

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
    let on_blocked_state = |mut command: Command| {
        let _ = command.env("XDG_STATE_HOME", &blocker);
        command
    };
    let run_blocked = |payload: &Value| {
        run(
            on_blocked_state(world.command()),
            payload.to_string().as_bytes(),
        )
    };

    assert!(silent(&run_blocked(&grep_call(&repo))));
    run_after(on_blocked_state(world.post_command()), &explore_call(&repo));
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
        world.after(&explore_call(&repo));
        assert!(silent(&world.run(&grep_call(&repo))));
        assert_eq!(markers_in(&directory), Vec::<String>::new());
    }
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
}

/// The design bounds two calls at 2 seconds. A slow hook is slow on every try,
/// so the test passes when any of three tries meets the bound: a busy machine
/// that runs the whole suite at once can delay one try, and that is not a slow hook.
#[test]
fn two_hook_calls_take_less_than_two_seconds() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    let mut elapsed = Vec::new();
    for _ in 0..3 {
        let start = Instant::now();
        let first = world.run(&grep_call(&repo.join("src").join("deep")));
        let second = world.run(&bash_call(&repo, "ls -la"));
        let time = start.elapsed();
        elapsed.push(time);

        assert!(denied(&first));
        assert!(silent(&second));
        if time < Duration::from_secs(2) {
            return;
        }
    }
    panic!("no try took less than 2 seconds: {elapsed:?}");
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

/// The `tool_response` of a Codex shell command: the output text. Codex runs
/// the after-hook also for a command that exits non-zero.
fn codex_response(output: &str) -> Value {
    json!(output)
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

    world.after_with(
        &codex_bash(&repo, "codegraph explore \"main\"", CODEX_SESSION, None),
        &codex_response("found 3 symbols"),
    );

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
    world.after_with(
        &codex_bash(&repo, "codegraph explore \"main\"", CODEX_SESSION, None),
        &codex_response("found 3 symbols"),
    );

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

    world.after(&opencode_bash(
        &repo,
        "codegraph explore \"main\"",
        OPENCODE_SESSION,
    ));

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
    world.after(&explore_call(&repo));
    assert!(
        !world.state().join("proctor").join("gates").exists(),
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

    world.after(&bash_call(&gated, "prepare session now"));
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
    world.after(&explore_call(&replaced));
    assert_eq!(
        world.markers("code-index-first"),
        Vec::<String>::new(),
        "the user opener is gone with the user gate"
    );
    assert_eq!(
        reason_of(&world.run(&grep_call(&replaced))).as_deref(),
        Some("The repository reason.")
    );
    world.after(&bash_call(&replaced, "prepare"));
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
    world.after(&explore_call(&repo));
    assert_eq!(world.markers("code-index-first"), [KEY_S1]);
    assert_eq!(world.markers("second-gate"), Vec::<String>::new());

    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Second reason.")
    );

    world.after(&bash_call(&repo, "second-opener"));
    assert_eq!(world.markers("second-gate"), [KEY_S1]);
    assert!(silent(&world.run(&grep_call(&repo))));
}

#[test]
fn a_call_that_holds_an_opener_is_denied_by_a_closed_gate_that_guards_it() {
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

    world.after(&explore_call(&repo));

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
    assert!(
        reason.contains("the file holds `[[gate]]` tables only"),
        "{reason}"
    );
}

#[test]
fn an_unknown_top_level_key_in_the_repository_file_names_the_tables_that_file_may_hold() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    write(
        &repo.join(".proctor").join("config.toml"),
        "[[gates]]\nid = \"typo\"\n",
    );

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(
        reason.contains(
            "unknown top-level key `gates`; the file holds `[[gate]]` tables and the `[rules]`, `[check]`, `[packs]`, `[layers]` and `[thresholds]` tables"
        ),
        "{reason}"
    );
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
    world.after(&explore_call(&repo));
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
    world.after(&explore_call(&repo));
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
    world.after(&bash_call(&repo, "tool"));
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

// --- the source-edit action class ---------------------------------------------
//
// docs/design/read-first-gate.md: a gate can guard edits. These tests use the
// `command` opener, so they need no `read` opener.

/// A repository gate that guards edits of `src/**`, except `tests/**` and
/// Markdown, and opens when the agent runs `prepare session`.
const EDIT_GATE: &str = r#"[[gate]]
id = "edit-first"
guards = { source-edit = { paths = ["src/**"], except = ["src/generated/**", "**/*.md"] } }
opens-on = { command = ["prepare", "session"] }
reason = "Prepare the session before you change the source."
"#;

const EDIT_REASON: &str = "Prepare the session before you change the source.";

/// The edit tools of Claude Code, with the field that holds the path.
const EDIT_TOOLS: [(&str, &str); 4] = [
    ("Edit", "file_path"),
    ("MultiEdit", "file_path"),
    ("Write", "file_path"),
    ("NotebookEdit", "notebook_path"),
];

fn edit_call(cwd: &Path, tool: &str, field: &str, path: &str) -> Value {
    call(cwd, tool, &json!({ field: path }), "s-1", None)
}

fn edit_of(cwd: &Path, path: &str) -> Value {
    edit_call(cwd, "Edit", "file_path", path)
}

fn prepare_call(cwd: &Path) -> Value {
    bash_call(cwd, "prepare session")
}

/// A repository whose own file holds the given gate text.
fn repo_with_gate(world: &World, name: &str, gate: &str) -> PathBuf {
    let repo = world.repo(name);
    write(&repo.join(".proctor").join("config.toml"), gate);
    repo
}

fn edit_gate_denies(world: &World, call: &Value) -> bool {
    match reason_of(&world.run(call)) {
        Some(reason) => {
            assert_eq!(reason, EDIT_REASON);
            true
        }
        None => false,
    }
}

#[test]
fn each_claude_code_edit_tool_on_a_guarded_path_is_refused_until_the_gate_opens() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    let guarded = path_text(&repo.join("src").join("lib.rs")).to_owned();

    for (tool, field) in EDIT_TOOLS {
        assert!(
            edit_gate_denies(&world, &edit_call(&repo, tool, field, &guarded)),
            "{tool} is refused while the gate is closed"
        );
    }

    world.after(&prepare_call(&repo));

    for (tool, field) in EDIT_TOOLS {
        assert!(
            !edit_gate_denies(&world, &edit_call(&repo, tool, field, &guarded)),
            "{tool} is allowed once the gate is open"
        );
    }
}

#[test]
fn a_relative_edit_path_is_resolved_against_the_working_directory() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("docs")).unwrap();

    assert!(edit_gate_denies(&world, &edit_of(&repo, "src/lib.rs")));
    assert!(edit_gate_denies(
        &world,
        &edit_of(&repo.join("src"), "lib.rs")
    ));
    assert!(edit_gate_denies(
        &world,
        &edit_of(&repo.join("docs"), "../src/lib.rs")
    ));
    assert!(!edit_gate_denies(
        &world,
        &edit_of(&repo.join("docs"), "lib.rs")
    ));
}

#[test]
fn an_edit_that_matches_except_matches_no_paths_glob_or_is_outside_the_repository_goes_through() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    let other = world.repo("other-repo");

    let on = |relative: &str| edit_of(&repo, path_text(&repo.join(relative)));
    assert!(edit_gate_denies(&world, &on("src/deep/mod.rs")), "control");
    assert!(
        !edit_gate_denies(&world, &on("src/generated/api.rs")),
        "except"
    );
    assert!(
        !edit_gate_denies(&world, &on("src/NOTES.md")),
        "except `**/*.md`"
    );
    assert!(
        !edit_gate_denies(&world, &on("docs/guide.rs")),
        "no paths glob"
    );
    assert!(!edit_gate_denies(&world, &on("README.md")), "no paths glob");
    assert!(
        !edit_gate_denies(
            &world,
            &edit_of(&repo, path_text(&other.join("src").join("lib.rs")))
        ),
        "a file of another repository"
    );
    assert!(
        !edit_gate_denies(&world, &edit_of(&repo, "/etc/hosts")),
        "a file outside any repository"
    );
    assert!(
        !edit_gate_denies(&world, &edit_of(&repo, "../other-repo/src/lib.rs")),
        "a relative path that leaves the repository"
    );
}

#[test]
fn a_star_does_not_cross_a_folder_name_and_a_double_star_does() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &EDIT_GATE.replace(
            r#"paths = ["src/**"], except = ["src/generated/**", "**/*.md"]"#,
            r#"paths = ["src/*.rs", "lib/**/*.py"], except = []"#,
        ),
    );
    let on = |relative: &str| edit_of(&repo, path_text(&repo.join(relative)));

    assert!(edit_gate_denies(&world, &on("src/main.rs")));
    assert!(!edit_gate_denies(&world, &on("src/deep/main.rs")));
    assert!(edit_gate_denies(&world, &on("lib/a/b/tool.py")));
    assert!(!edit_gate_denies(&world, &on("lib/a/b/tool.rs")));
}

#[test]
fn a_gate_that_guards_edits_leaves_a_search_a_read_and_a_shell_command_alone() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    let target = path_text(&repo.join("src").join("lib.rs")).to_owned();

    for (name, call) in [
        ("Grep", grep_call(&repo)),
        ("Bash grep", bash_call(&repo, "grep main src")),
        (
            "Read",
            call(&repo, "Read", &json!({"file_path": target}), "s-1", None),
        ),
    ] {
        assert!(silent(&world.run(&call)), "{name}");
    }
}

#[test]
fn an_edit_tool_with_no_path_is_not_an_edit_of_a_guarded_path() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);

    assert!(silent(&world.run(&call(
        &repo,
        "Edit",
        &json!({}),
        "s-1",
        None
    ))));
    assert!(silent(&world.run(&call(
        &repo,
        "Edit",
        &json!({"file_path": ""}),
        "s-1",
        None
    ))));
    assert!(silent(&world.run(&call(
        &repo,
        "Edit",
        &json!({"file_path": 7}),
        "s-1",
        None
    ))));
}

#[test]
fn a_gate_that_guards_edits_opens_per_session_and_agent() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    let target = path_text(&repo.join("src").join("lib.rs")).to_owned();
    let edit_of_agent = |session: &str, agent: Option<&str>| {
        call(&repo, "Edit", &json!({"file_path": target}), session, agent)
    };

    world.after(&prepare_call(&repo));

    assert!(!edit_gate_denies(&world, &edit_of_agent("s-1", None)));
    assert!(edit_gate_denies(&world, &edit_of_agent("s-2", None)));
    assert!(edit_gate_denies(
        &world,
        &edit_of_agent("s-1", Some("agent-a"))
    ));
}

#[test]
fn a_repository_gate_with_no_when_applies_in_its_own_repository_and_never_in_another() {
    let world = World::bare();
    let gated = repo_with_gate(&world, "gated-repo", EDIT_GATE);
    let other = world.repo("other-repo");
    // The same call, with the cwd of each repository.
    let in_gated = edit_of(&gated, "src/lib.rs");
    let in_other = edit_of(&other, "src/lib.rs");

    assert!(edit_gate_denies(&world, &in_gated));
    assert!(silent(&world.run(&in_other)));
    // The edit tool of the gated repository's agent, on a file of the other repository.
    assert!(!edit_gate_denies(
        &world,
        &edit_of(&gated, path_text(&other.join("src").join("lib.rs")))
    ));
}

#[test]
fn a_gate_with_no_when_that_guards_code_search_applies_in_every_directory_of_its_repository() {
    let world = World::bare();
    let gated = repo_with_gate(
        &world,
        "gated-repo",
        "[[gate]]\nid = \"search-first\"\nguards = \"code-search\"\nopens-on = { command = [\"prepare\", \"session\"] }\nreason = \"Prepare first.\"\n",
    );
    let other = world.repo("other-repo");
    fs::create_dir_all(gated.join("deep")).unwrap();

    assert_eq!(
        reason_of(&world.run(&grep_call(&gated.join("deep")))).as_deref(),
        Some("Prepare first.")
    );
    assert!(silent(&world.run(&grep_call(&other))));
    world.after(&prepare_call(&gated));
    assert!(silent(&world.run(&grep_call(&gated))));
}

/// The text of a source-edit gate with the given `guards` value.
fn edit_gate_with(guards: &str) -> String {
    format!(
        "[[gate]]\nid = \"edit-first\"\nguards = {guards}\nopens-on = {{ command = [\"prepare\", \"session\"] }}\nreason = {EDIT_REASON:?}\n"
    )
}

#[test]
fn a_leading_dot_slash_in_paths_or_except_is_ignored() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &edit_gate_with(
            r#"{ source-edit = { paths = ["./src/**"], except = ["./src/generated/**"] } }"#,
        ),
    );

    assert!(
        edit_gate_denies(&world, &edit_of(&repo, "src/lib.rs")),
        "`./src/**` guards src/lib.rs"
    );
    assert!(
        !edit_gate_denies(&world, &edit_of(&repo, "src/generated/api.rs")),
        "`./src/generated/**` is an except glob"
    );
    assert!(
        !edit_gate_denies(&world, &edit_of(&repo, "docs/guide.rs")),
        "a file that no glob names"
    );
}

#[test]
fn matching_is_case_sensitive_on_every_file_system() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &edit_gate_with(r#"{ source-edit = { paths = ["src/**"] } }"#),
    );

    assert!(
        edit_gate_denies(&world, &edit_of(&repo, "src/lib.rs")),
        "control"
    );
    assert!(
        !edit_gate_denies(&world, &edit_of(&repo, "SRC/lib.rs")),
        "`SRC/lib.rs` is not `src/lib.rs`"
    );
}

#[test]
fn a_glob_with_a_colon_second_is_refused_and_the_reason_names_the_drive_prefix() {
    for field in [
        r#"{ source-edit = { paths = ["a:b/**"] } }"#,
        r#"{ source-edit = { paths = ["src/**"], except = ["a:b/**"] } }"#,
    ] {
        let world = World::bare();
        let repo = repo_with_gate(&world, "example-repo", &edit_gate_with(field));

        let reason = reason_of(&world.run(&edit_of(&repo, "src/lib.rs")))
            .unwrap_or_else(|| panic!("{field}: no deny"));

        assert!(reason.contains("a:b/**"), "{reason}");
        assert!(reason.contains("drive prefix"), "{reason}");
    }
}

#[test]
fn a_bad_glob_an_absolute_path_a_parent_path_or_no_paths_make_the_gate_broken_and_it_denies() {
    for (name, guards) in [
        ("bad glob", r#"{ source-edit = { paths = ["src/[a"] } }"#),
        (
            "bad except glob",
            r#"{ source-edit = { paths = ["src/**"], except = ["{a"] } }"#,
        ),
        (
            "absolute path",
            r#"{ source-edit = { paths = ["/src/**"] } }"#,
        ),
        (
            "absolute except",
            r#"{ source-edit = { paths = ["src/**"], except = ["/tmp/**"] } }"#,
        ),
        (
            "parent path",
            r#"{ source-edit = { paths = ["src/../lib/**"] } }"#,
        ),
        (
            "drive prefix",
            r#"{ source-edit = { paths = ["C:/src/**"] } }"#,
        ),
        (
            "leading backslash",
            r#"{ source-edit = { paths = ["\\src"] } }"#,
        ),
        (
            "backslash parent",
            r#"{ source-edit = { paths = ["src\\..\\lib"] } }"#,
        ),
        (
            "leading parent path",
            r#"{ source-edit = { paths = ["../src/**"] } }"#,
        ),
        ("empty list", r"{ source-edit = { paths = [] } }"),
        (
            "no paths",
            r#"{ source-edit = { except = ["src/gen/**"] } }"#,
        ),
        ("empty glob", r#"{ source-edit = { paths = [""] } }"#),
        (
            "unknown field",
            r#"{ source-edit = { paths = ["src/**"], exept = [] } }"#,
        ),
    ] {
        let world = World::bare();
        let repo = repo_with_gate(&world, "example-repo", &edit_gate_with(guards));
        let config = path_text(&repo.join(".proctor").join("config.toml")).to_owned();

        let reason = reason_of(&world.run(&edit_of(&repo, "src/lib.rs")))
            .unwrap_or_else(|| panic!("{name}: no deny"));

        assert!(reason.contains(&config), "{name}: {reason}");
        assert!(
            !reason.contains(EDIT_REASON),
            "{name}: broken, not used: {reason}"
        );
        // The gate cannot be opened: it is broken.
        world.after(&prepare_call(&repo));
        assert!(
            reason_of(&world.run(&edit_of(&repo, "src/lib.rs"))).is_some(),
            "{name}: still denied after the opener"
        );
    }
}

#[test]
fn a_broken_gate_whose_guards_cannot_be_read_matches_code_search_and_any_edit() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &edit_gate_with(r"{ source-edit = { paths = [] } }"),
    );
    let other = world.repo("other-repo");

    for (name, call) in [
        ("edit of a source file", edit_of(&repo, "src/lib.rs")),
        (
            "edit of a file no glob names",
            edit_of(&repo, "docs/guide.txt"),
        ),
        (
            "write of a notebook",
            edit_call(&repo, "NotebookEdit", "notebook_path", "n.ipynb"),
        ),
        ("grep", grep_call(&repo)),
        ("shell search", bash_call(&repo, "rg main")),
        ("unclassifiable command", bash_call(&repo, "rg 'main")),
    ] {
        assert!(reason_of(&world.run(&call)).is_some(), "{name}");
    }
    for (name, call) in [
        ("a shell command that is no search", bash_call(&repo, "ls")),
        (
            "a read",
            call(&repo, "Read", &json!({"file_path": "x"}), "s-1", None),
        ),
        (
            "an edit in another repository",
            edit_of(&other, "src/lib.rs"),
        ),
    ] {
        assert!(silent(&world.run(&call)), "{name}");
    }
}

#[test]
fn a_broken_gate_that_keeps_its_source_edit_guards_denies_only_the_edits_they_match() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &EDIT_GATE.replace(
            "opens-on = { command = [\"prepare\", \"session\"] }",
            "opens-on = { command = [] }",
        ),
    );

    assert!(reason_of(&world.run(&edit_of(&repo, "src/lib.rs"))).is_some());
    assert!(silent(&world.run(&edit_of(&repo, "docs/guide.txt"))));
    assert!(silent(&world.run(&edit_of(&repo, "src/generated/api.rs"))));
    assert!(silent(&world.run(&grep_call(&repo))));
}

#[test]
fn a_gate_that_guards_edits_and_a_gate_that_guards_search_each_guard_only_their_own_class() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    world.write_user_config(CODE_INDEX_GATE);
    fs::create_dir_all(repo.join(".codegraph")).unwrap();

    let reason = reason_of(&world.run(&edit_of(&repo, "src/lib.rs"))).unwrap();
    assert_eq!(
        reason, EDIT_REASON,
        "the search gate does not guard an edit"
    );
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some(CODE_INDEX_REASON),
        "the edit gate does not guard a search"
    );
}

#[test]
fn dot_and_parent_names_in_the_edit_path_and_the_working_directory_are_resolved() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", EDIT_GATE);
    fs::create_dir_all(repo.join("docs")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();

    assert!(edit_gate_denies(&world, &edit_of(&repo, "./src/./lib.rs")));
    let roundabout_file = repo.join("docs").join("..").join("src").join("lib.rs");
    assert!(edit_gate_denies(
        &world,
        &edit_of(&repo, path_text(&roundabout_file))
    ));
    // A working directory that holds a `..` name has the same top level.
    let roundabout = repo.join("docs").join("..");
    assert!(edit_gate_denies(
        &world,
        &edit_of(&roundabout, "src/lib.rs")
    ));
    assert!(!edit_gate_denies(
        &world,
        &edit_of(&roundabout, "docs/lib.rs")
    ));
}

#[test]
fn a_user_gate_with_no_when_applies_in_every_repository_and_not_outside_one() {
    let world = World::bare();
    world.write_user_config(
        "[[gate]]\nid = \"search-first\"\nguards = \"code-search\"\nopens-on = { command = [\"prepare\", \"session\"] }\nreason = \"Prepare first.\"\n",
    );
    let first = world.repo("first-repo");
    let second = world.repo("second-repo");
    let no_repo = world.path("repos");

    for repo in [&first, &second] {
        assert_eq!(
            reason_of(&world.run(&grep_call(repo))).as_deref(),
            Some("Prepare first.")
        );
    }
    assert!(silent(&world.run(&grep_call(&no_repo))), "no git top level");
}

// --- the read opener ----------------------------------------------------------
//
// docs/design/read-first-gate.md: a gate opens once the agent read each listed
// file in full, and the after-hook records each read from the result.
//
// The Claude Code shapes below were captured on 2026-12-10 from Claude Code
// 2.1.336, with a `PostToolUse` hook that wrote its stdin to a file, on two
// small text files:
//
// - A Read of `three.txt` ("alpha\nbeta\ngamma\n") with no `offset` and no
//   `limit` had `tool_response` =
//   `{"type":"text","file":{"filePath":"<absolute path>","content":"alpha\nbeta\ngamma\n","numLines":4,"startLine":1,"totalLines":4}}`.
//   So the result reports the total line count of the file, and it counts the
//   empty line after the last newline.
// - A Read of `five.txt` ("1\n2\n3\n4\n5\n") with `offset` 2 and `limit` 2 had
//   `"content":"2\n3","numLines":2,"startLine":2,"totalLines":6`.
// - The shell command `cat three.txt` had `tool_response` =
//   `{"stdout":"alpha\nbeta\ngamma","stderr":"","interrupted":false,"isImage":false,"noOutputExpected":false}`:
//   the stdout has no trailing newline.
// - `cat missing.txt` (exit status 1) sent no `PostToolUse` event at all.

/// A repository gate that guards edits of `src/**` and opens when the agent
/// read `AGENTS.md` and `docs/foundations.md` in full.
const READ_GATE: &str = r#"[[gate]]
id = "read-first"
guards = { source-edit = { paths = ["src/**"], except = ["tests/**", "**/*.md"] } }
opens-on = { read = ["AGENTS.md", "docs/foundations.md"] }
reason = "Read the agent instructions and the design decisions before you change the source."
"#;

const READ_REASON: &str =
    "Read the agent instructions and the design decisions before you change the source.";

/// What a refusal of the read gate says after the reason: the files that are
/// still unread, and how to read them.
fn read_refusal(unread: &str) -> String {
    format!(
        "{READ_REASON}\nNot read yet: {unread}\nRead each file in full with the Read tool (no offset or limit)."
    )
}

/// What a refusal of an edit says on a harness with no Read tool (Codex edits
/// with `apply_patch`): the same, and that a plain `cat` of the whole file counts.
fn read_refusal_without_read_tool(unread: &str) -> String {
    format!(
        "{READ_REASON}\nNot read yet: {unread}\nRead each file in full, with no offset or limit. This harness has no Read tool: a plain `cat <file>` of the whole file, with no pipe and no option, counts."
    )
}

const AGENTS_TEXT: &str = "one\ntwo\n";
const FOUNDATIONS_TEXT: &str = "first\nsecond\nthird\n";

/// A repository with the read gate and the two listed files on disk.
fn read_repo(world: &World) -> PathBuf {
    let repo = repo_with_gate(world, "example-repo", READ_GATE);
    write(&repo.join("AGENTS.md"), AGENTS_TEXT);
    write(&repo.join("docs").join("foundations.md"), FOUNDATIONS_TEXT);
    repo
}

fn read_call_of(cwd: &Path, file: &Path, session: &str, agent: Option<&str>) -> Value {
    call(
        cwd,
        "Read",
        &json!({"file_path": path_text(file)}),
        session,
        agent,
    )
}

/// The captured result of a Read: the numbers are the ones Claude Code
/// reported for a file of that content.
fn read_result(file: &Path, content: &str, lines: (u64, u64, u64)) -> Value {
    let (num_lines, start_line, total_lines) = lines;
    json!({"type": "text", "file": {
        "filePath": path_text(file), "content": content,
        "numLines": num_lines, "startLine": start_line, "totalLines": total_lines
    }})
}

/// The result of a Read of `AGENTS.md`, which holds three lines in Claude Code's count.
fn agents_whole(repo: &Path) -> Value {
    read_result(&repo.join("AGENTS.md"), AGENTS_TEXT, (3, 1, 3))
}

fn foundations_whole(repo: &Path) -> Value {
    read_result(
        &repo.join("docs").join("foundations.md"),
        FOUNDATIONS_TEXT,
        (4, 1, 4),
    )
}

fn edit_in(repo: &Path) -> Value {
    edit_of(repo, path_text(&repo.join("src").join("lib.rs")))
}

#[test]
fn reading_every_listed_file_opens_the_gate_and_reading_some_keeps_it_closed() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");

    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("AGENTS.md, docs/foundations.md"))
    );

    world.after_with(
        &read_call_of(&repo, &agents, "s-1", None),
        &agents_whole(&repo),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md")),
        "one of two files read: the refusal lists the other one only"
    );

    world.after_with(
        &read_call_of(&repo, &foundations, "s-1", None),
        &foundations_whole(&repo),
    );
    assert!(silent(&world.run(&edit_in(&repo))), "both files read");
}

#[test]
fn the_files_can_be_read_in_any_order() {
    let world = World::bare();
    let repo = read_repo(&world);
    let foundations = repo.join("docs").join("foundations.md");
    let agents = repo.join("AGENTS.md");

    world.after_with(
        &read_call_of(&repo, &foundations, "s-1", None),
        &foundations_whole(&repo),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("AGENTS.md"))
    );
    world.after_with(
        &read_call_of(&repo, &agents, "s-1", None),
        &agents_whole(&repo),
    );
    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn the_before_hook_sees_a_read_and_records_nothing() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");

    for file in [&agents, &foundations] {
        assert!(silent(&world.run(&read_call_of(&repo, file, "s-1", None))));
    }

    assert_eq!(markers_in(&world.state()), Vec::<String>::new());
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("AGENTS.md, docs/foundations.md")),
        "a Read request alone does not count"
    );
}

#[test]
fn a_read_and_a_cat_are_never_refused() {
    let world = World::bare();
    let repo = read_repo(&world);
    let source = repo.join("src").join("lib.rs");
    write(&source, "fn main() {}\n");

    assert!(
        reason_of(&world.run(&edit_in(&repo))).is_some(),
        "control: the gate is closed"
    );
    for (name, call) in [
        (
            "Read of a guarded file",
            read_call_of(&repo, &source, "s-1", None),
        ),
        (
            "Read of a listed file",
            read_call_of(&repo, &repo.join("AGENTS.md"), "s-1", None),
        ),
        ("cat of a guarded file", bash_call(&repo, "cat src/lib.rs")),
        ("cat of a listed file", bash_call(&repo, "cat AGENTS.md")),
    ] {
        assert!(silent(&world.run(&call)), "{name}");
    }
}

#[test]
fn a_read_result_with_fewer_lines_than_the_file_does_not_count() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");

    // Results that Claude Code could return for a file of 6 lines (total 6).
    // The request does not matter: none of these asked for a range.
    let cut_off = |file: &Path, lines: (u64, u64, u64)| read_result(file, "x", lines);
    for (name, result) in [
        ("limit 2 from line 2", cut_off(&agents, (2, 2, 6))),
        (
            "the first 2000 lines of 2500",
            cut_off(&agents, (2000, 1, 2500)),
        ),
        ("one line short", cut_off(&agents, (5, 1, 6))),
        ("from line 2 to the end", cut_off(&agents, (5, 2, 6))),
        (
            "a count that fits but starts at line 2",
            cut_off(&agents, (6, 2, 6)),
        ),
        ("more lines than the file has", cut_off(&agents, (7, 1, 6))),
    ] {
        world.after_with(&read_call_of(&repo, &agents, "s-1", None), &result);
        world.after_with(
            &read_call_of(&repo, &foundations, "s-1", None),
            &foundations_whole(&repo),
        );
        assert_eq!(
            reason_of(&world.run(&edit_in(&repo))),
            Some(read_refusal("AGENTS.md")),
            "{name}: AGENTS.md is still unread"
        );
        fs::remove_dir_all(world.gate_dir("read-first")).unwrap();
    }
}

#[test]
fn a_complete_result_counts_whatever_offset_and_limit_the_request_had() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");

    for (file, result, range) in [
        (
            &agents,
            agents_whole(&repo),
            json!({"offset": 1, "limit": 100}),
        ),
        (
            &foundations,
            foundations_whole(&repo),
            json!({"limit": 1000}),
        ),
    ] {
        let mut read = read_call_of(&repo, file, "s-1", None);
        read["tool_input"]["offset"] = range["offset"].clone();
        read["tool_input"]["limit"] = range["limit"].clone();
        world.after_with(&read, &result);
    }

    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn a_read_that_failed_or_returned_no_text_lines_does_not_count() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");

    for (name, response) in [
        ("an error text", json!("File does not exist.")),
        ("no file", json!({"type": "text"})),
        (
            "an image",
            json!({"type": "image", "file": {"base64": "AAAA", "type": "image/png", "originalSize": 4}}),
        ),
        (
            "a result with no total",
            json!({"type": "text", "file": {"filePath": path_text(&agents), "content": "one\ntwo\n", "numLines": 3, "startLine": 1}}),
        ),
        (
            "a result with no start",
            json!({"type": "text", "file": {"filePath": path_text(&agents), "content": "one\ntwo\n", "numLines": 3, "totalLines": 3}}),
        ),
        (
            "a result with no count",
            json!({"type": "text", "file": {"filePath": path_text(&agents), "content": "one\ntwo\n", "startLine": 1, "totalLines": 3}}),
        ),
    ] {
        world.after_with(&read_call_of(&repo, &agents, "s-1", None), &response);
        assert_eq!(
            markers_in(&world.gate_dir("read-first")),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

#[test]
fn a_read_of_another_file_or_outside_the_repository_changes_nothing() {
    let world = World::bare();
    let repo = read_repo(&world);
    let other = world.repo("other-repo");
    write(&other.join("AGENTS.md"), AGENTS_TEXT);
    write(&repo.join("docs").join("AGENTS.md"), AGENTS_TEXT);
    write(&repo.join("README.md"), "text\n");

    for file in [
        other.join("AGENTS.md"),
        repo.join("docs").join("AGENTS.md"),
        repo.join("README.md"),
    ] {
        let result = read_result(&file, AGENTS_TEXT, (3, 1, 3));
        world.after_with(&read_call_of(&repo, &file, "s-1", None), &result);
    }

    assert_eq!(
        markers_in(&world.gate_dir("read-first")),
        Vec::<String>::new()
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("AGENTS.md, docs/foundations.md"))
    );
}

#[test]
fn a_relative_read_path_is_resolved_against_the_working_directory() {
    let world = World::bare();
    let repo = read_repo(&world);
    let docs = repo.join("docs");
    let mut read = call(
        &docs,
        "Read",
        &json!({"file_path": "../AGENTS.md"}),
        "s-1",
        None,
    );
    world.after_with(&read, &agents_whole(&repo));
    read = call(
        &docs,
        "Read",
        &json!({"file_path": "foundations.md"}),
        "s-1",
        None,
    );
    world.after_with(&read, &foundations_whole(&repo));

    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn each_full_read_leaves_one_read_marker_and_a_read_gate_has_no_marker_of_its_own() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");
    let read_directory = world.gate_dir("read-first").join(format!("{KEY_S1}.read"));

    world.after_with(
        &read_call_of(&repo, &agents, "s-1", None),
        &agents_whole(&repo),
    );
    assert_eq!(
        markers_in(&world.gate_dir("read-first")),
        [format!("{KEY_S1}.read")]
    );
    // printf 'AGENTS.md' | shasum -a 256
    assert_eq!(
        markers_in(&read_directory),
        ["a54ff182c7e8acf56acfd6e4b9c3ff41e2c41a31c9b211b2deb9df75d9a478f9"]
    );

    world.after_with(
        &read_call_of(&repo, &foundations, "s-1", None),
        &foundations_whole(&repo),
    );
    // The gate is open now, and the read markers are its only record of that.
    assert_eq!(
        markers_in(&world.gate_dir("read-first")),
        [format!("{KEY_S1}.read")]
    );
    // printf 'docs/foundations.md' | shasum -a 256
    assert_eq!(
        markers_in(&read_directory),
        [
            "1bd52dcc2810fac9f48b278ed22297e5b9aaf857b82501dad0d1c9b6417a3359",
            "a54ff182c7e8acf56acfd6e4b9c3ff41e2c41a31c9b211b2deb9df75d9a478f9"
        ]
    );
}

#[test]
fn reads_count_per_session_per_agent_and_per_gate() {
    let world = World::bare();
    let repo = read_repo(&world);
    let second_gate = READ_GATE
        .replace("read-first", "second-read")
        .replace("\"docs/foundations.md\"", "\"README.md\"");
    write(
        &repo.join(".proctor").join("config.toml"),
        &format!("{READ_GATE}\n{second_gate}"),
    );
    write(&repo.join("README.md"), "text\n");
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");
    let agent_edit = |session: &str, agent: Option<&str>| {
        let mut edit = edit_in(&repo);
        edit["session_id"] = json!(session);
        if let Some(agent) = agent {
            edit["agent_id"] = json!(agent);
        }
        reason_of(&world.run(&edit))
    };

    // The main agent of session s-1 reads AGENTS.md and docs/foundations.md.
    for (file, result) in [
        (&agents, agents_whole(&repo)),
        (&foundations, foundations_whole(&repo)),
    ] {
        world.after_with(&read_call_of(&repo, file, "s-1", None), &result);
    }

    let first_gate_only = agent_edit("s-1", None).unwrap();
    assert!(
        first_gate_only.starts_with(&format!("{READ_REASON}\nNot read yet: README.md")),
        "the second gate lists README.md; the first gate is open: {first_gate_only}"
    );
    assert_eq!(
        first_gate_only.matches(READ_REASON).count(),
        1,
        "{first_gate_only}"
    );
    assert!(
        agent_edit("s-1", Some("agent-a"))
            .unwrap()
            .contains("Not read yet: AGENTS.md, docs/foundations.md"),
        "a subagent reads the files itself"
    );
    assert!(
        agent_edit("s-2", None)
            .unwrap()
            .contains("Not read yet: AGENTS.md, docs/foundations.md"),
        "another session reads the files itself"
    );

    world.after_with(
        &read_call_of(&repo, &agents, "s-1", Some("agent-a")),
        &agents_whole(&repo),
    );
    assert!(
        agent_edit("s-1", Some("agent-a"))
            .unwrap()
            .contains("Not read yet: docs/foundations.md"),
        "the subagent has its own count"
    );
    assert!(
        agent_edit("s-1", None)
            .unwrap()
            .contains("Not read yet: README.md"),
        "a read of the subagent does not change the main agent"
    );
}

/// The result of `cat <file>` in Claude Code: the output, with no trailing newline.
fn cat_result(stdout: &str) -> Value {
    json!({"stdout": stdout, "stderr": "", "interrupted": false, "isImage": false, "noOutputExpected": false})
}

#[test]
fn a_lone_cat_that_exits_0_with_the_text_of_the_file_counts() {
    let world = World::bare();
    let repo = read_repo(&world);

    // A `./` path.
    world.after_with(
        &bash_call(&repo, "cat ./AGENTS.md"),
        &cat_result("one\ntwo"),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md"))
    );
    // An absolute path, a program path and a leading assignment.
    let foundations = shell_path(&repo.join("docs").join("foundations.md"));
    world.after_with(
        &bash_call(&repo, &format!("LC_ALL=C /bin/cat {foundations}")),
        &cat_result("first\nsecond\nthird"),
    );
    assert!(silent(&world.run(&edit_in(&repo))));
}

/// Git Bash writes `C:\dir\file` as `/c/dir/file`.
#[cfg(windows)]
#[test]
fn a_cat_of_a_git_bash_drive_path_counts_on_windows() {
    let world = World::bare();
    let repo = read_repo(&world);
    let native = shell_path(&repo.join("docs").join("foundations.md"));
    let (drive, below) = native.split_once(':').unwrap();
    let git_bash = format!("/{}{below}", drive.to_ascii_lowercase());

    world.after_with(&bash_call(&repo, "cat AGENTS.md"), &cat_result("one\ntwo"));
    world.after_with(
        &bash_call(&repo, &format!("cat {git_bash}")),
        &cat_result("first\nsecond\nthird"),
    );

    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn a_cat_with_the_output_in_the_codex_shape_counts() {
    let world = World::bare();
    let repo = read_repo(&world);

    world.after_with(
        &codex_bash(&repo, "cat AGENTS.md", "s-1", None),
        &codex_response("one\ntwo\n"),
    );

    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md"))
    );
}

#[test]
fn a_cat_that_failed_or_printed_less_than_the_file_does_not_count() {
    let world = World::bare();
    let repo = read_repo(&world);

    for (name, command, response) in [
        (
            "an error message in the output of a failed cat",
            "cat AGENTS.md",
            cat_result("cat: AGENTS.md: No such file or directory"),
        ),
        ("shortened output", "cat AGENTS.md", cat_result("one")),
        ("different output", "cat AGENTS.md", cat_result("one\nTWO")),
        (
            "longer output",
            "cat AGENTS.md",
            cat_result("one\ntwo\nthree"),
        ),
        ("no output", "cat AGENTS.md", cat_result("")),
        ("no output field", "cat AGENTS.md", json!({"stderr": ""})),
        (
            "a pipe to head",
            "cat AGENTS.md | head -n 1",
            cat_result("one"),
        ),
        (
            "a pipe to head, full output",
            "cat AGENTS.md | head",
            cat_result("one\ntwo"),
        ),
        ("head", "head AGENTS.md", cat_result("one\ntwo")),
        (
            "a second command",
            "cat AGENTS.md; true",
            cat_result("one\ntwo"),
        ),
        (
            "a second file",
            "cat AGENTS.md README.md",
            cat_result("one\ntwo"),
        ),
        ("an option", "cat -n AGENTS.md", cat_result("one\ntwo")),
        ("no file", "cat", cat_result("one\ntwo")),
        (
            "a file that is missing",
            "cat missing.md",
            cat_result("one\ntwo"),
        ),
        (
            "an unclosed quote",
            "cat 'AGENTS.md",
            cat_result("one\ntwo"),
        ),
        ("another program", "echo AGENTS.md", cat_result("one\ntwo")),
        // A POSIX shell reads `\` as an escape: this names `docsfoundations.md`,
        // as a Windows path with backslashes does in a command. A command has
        // `/` in its paths.
        (
            "a path with a backslash",
            r"cat docs\foundations.md",
            cat_result("first\nsecond\nthird"),
        ),
    ] {
        world.after_with(&bash_call(&repo, command), &response);
        assert_eq!(
            markers_in(&world.gate_dir("read-first")),
            Vec::<String>::new(),
            "{name}"
        );
    }
}

#[test]
fn an_old_read_marker_is_removed_when_a_new_one_is_written() {
    let world = World::bare();
    let repo = read_repo(&world);
    let gate_dir = world.gate_dir("read-first");
    let old_directory = gate_dir.join("old-session.read");
    fs::create_dir_all(&old_directory).unwrap();
    let old = old_directory.join("old-marker");
    let recent = old_directory.join("recent-marker");
    let only_old_directory = gate_dir.join("other-session.read");
    fs::create_dir_all(&only_old_directory).unwrap();
    let only_old = only_old_directory.join("old-marker");
    fs::write(&old, "").unwrap();
    fs::write(&recent, "").unwrap();
    fs::write(&only_old, "").unwrap();
    for marker in [&old, &only_old] {
        fs::File::options()
            .write(true)
            .open(marker)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(8 * 24 * 60 * 60))
            .unwrap();
    }

    world.after_with(
        &read_call_of(&repo, &repo.join("AGENTS.md"), "s-1", None),
        &agents_whole(&repo),
    );

    assert_eq!(markers_in(&old_directory), ["recent-marker"]);
    assert!(!only_old_directory.exists(), "a directory left empty goes");
    assert_eq!(
        markers_in(&gate_dir.join(format!("{KEY_S1}.read"))).len(),
        1,
        "the new marker stays"
    );
}

#[test]
fn a_list_that_is_empty_absolute_or_leaves_the_repository_makes_the_gate_broken() {
    for (name, list) in [
        ("an empty list", r"[]"),
        ("an empty path", r#"["AGENTS.md", ""]"#),
        ("an absolute path", r#"["/etc/hosts"]"#),
        ("a drive path", r#"["C:/notes.md"]"#),
        ("a parent path", r#"["docs/../../notes.md"]"#),
        ("a path of only dots", r#"["."]"#),
    ] {
        let world = World::bare();
        let gate = READ_GATE.replace(r#"["AGENTS.md", "docs/foundations.md"]"#, list);
        let repo = repo_with_gate(&world, "example-repo", &gate);
        let config = path_text(&repo.join(".proctor").join("config.toml")).to_owned();

        let reason =
            reason_of(&world.run(&edit_in(&repo))).unwrap_or_else(|| panic!("{name}: no deny"));

        assert!(reason.contains(&config), "{name}: {reason}");
        assert!(
            !reason.contains(READ_REASON),
            "{name}: broken, not used: {reason}"
        );
    }
}

#[test]
fn a_listed_path_with_dot_folders_names_the_same_file() {
    let world = World::bare();
    let gate = READ_GATE.replace(
        r#"["AGENTS.md", "docs/foundations.md"]"#,
        r#"["./AGENTS.md", "docs/./foundations.md"]"#,
    );
    let repo = repo_with_gate(&world, "example-repo", &gate);
    write(&repo.join("AGENTS.md"), AGENTS_TEXT);
    write(&repo.join("docs").join("foundations.md"), FOUNDATIONS_TEXT);

    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("AGENTS.md, docs/foundations.md"))
    );
    world.after_with(
        &read_call_of(&repo, &repo.join("AGENTS.md"), "s-1", None),
        &agents_whole(&repo),
    );
    world.after_with(
        &read_call_of(
            &repo,
            &repo.join("docs").join("foundations.md"),
            "s-1",
            None,
        ),
        &foundations_whole(&repo),
    );

    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn a_cat_counts_when_its_text_has_windows_line_ends_or_the_result_is_a_json_text() {
    let world = World::bare();
    let repo = read_repo(&world);
    write(&repo.join("AGENTS.md"), "one\r\ntwo\r\n");

    world.after_with(
        &bash_call(&repo, "cat AGENTS.md"),
        &cat_result("one\r\ntwo"),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md")),
        "the trailing line end of the file is not part of the compare"
    );

    world.after_with(
        &codex_bash(&repo, "cat docs/foundations.md", "s-1", None),
        &json!(r#"{"output":"first\nsecond\nthird\n","metadata":{"exit_code":0,"duration_seconds":0.1}}"#),
    );
    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn a_file_added_to_the_read_list_closes_a_gate_that_was_open() {
    let world = World::bare();
    let repo = read_repo(&world);
    let agents = repo.join("AGENTS.md");
    let foundations = repo.join("docs").join("foundations.md");
    world.after_with(
        &read_call_of(&repo, &agents, "s-1", None),
        &agents_whole(&repo),
    );
    world.after_with(
        &read_call_of(&repo, &foundations, "s-1", None),
        &foundations_whole(&repo),
    );
    assert!(silent(&world.run(&edit_in(&repo))), "both files read");

    write(
        &repo.join(".proctor").join("config.toml"),
        &READ_GATE.replace(
            r#""docs/foundations.md"]"#,
            r#""docs/foundations.md", "CONTEXT.md"]"#,
        ),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("CONTEXT.md")),
        "the new file is unread, so the gate is closed again"
    );
}

// --- Codex inputs for the read-first gate ----------------------------------------
//
// docs/design/read-first-gate.md, tests 6 and 15. The Codex shapes below come
// from the Codex source, read on 2026-12-11 at commit
// 3192d64f37e6c82192a26289a971af934ac2e0e7 of github.com/openai/codex, in
// `codex-rs/`:
//
// - File edits go through the tool `apply_patch`. Its hook events have
//   `tool_name` = "apply_patch" (`Write` and `Edit` are matcher aliases only:
//   the input never holds them) and `tool_input` = `{"command": "<patch text>"}`
//   (`core/src/tools/handlers/apply_patch.rs`, `pre_tool_use_payload` and
//   `post_tool_use_payload`). A shell command that runs `apply_patch` is
//   intercepted, and it also sends an `apply_patch` event with the same input
//   (`intercept_apply_patch`, same file).
// - The patch text has `*** Begin Patch` and `*** End Patch` lines, an optional
//   `*** Environment ID: <id>` line, and hunks that start with
//   `*** Add File: <path>`, `*** Delete File: <path>` or `*** Update File: <path>`,
//   the last one with an optional `*** Move to: <path>` line after it
//   (`apply-patch/src/parser.rs`, the grammar at the top). A relative path is
//   relative to the working directory of the tool, which is the `cwd` of the
//   hook input (`hooks/src/events/common.rs`, `command_input_cwd`). The parser
//   also accepts a patch inside a `<<'EOF'` heredoc.
// - A shell command is the tool `exec_command`, which hooks see as
//   `tool_name` = "Bash" and `tool_input` = `{"command": "<command line>"}`
//   (`core/src/tools/handlers/unified_exec/exec_command.rs`). Its `PostToolUse`
//   `tool_response` is the JSON string of the output text of the command, and
//   nothing else: no exit status and no object (`core/src/tools/context.rs`,
//   `post_tool_use_response` of `ExecCommandToolOutput`). The event also fires
//   for a command that failed, so proctor compares the output with the file
//   on disk, which a failed `cat` cannot match.
// - The hook input also holds `turn_id`, `transcript_path`, `model`,
//   `permission_mode` and `tool_use_id`, and for a subagent `agent_id` and
//   `agent_type` (`hooks/src/events/pre_tool_use.rs`, `command_input`).

/// The `PreToolUse` input of a Codex `apply_patch` call. A `None` patch leaves
/// the `command` field out.
fn codex_patch_call(cwd: &Path, patch: Option<&str>, session: &str) -> Value {
    let tool_input = match patch {
        Some(text) => json!({ "command": text }),
        None => json!({}),
    };
    json!({
        "session_id": session,
        "turn_id": "019a8c2e-5d77-7a01-8e2b-6c3f9a0b1d24",
        "transcript_path": null,
        "cwd": path_text(cwd),
        "hook_event_name": "PreToolUse",
        "model": "example-model",
        "permission_mode": "default",
        "tool_name": "apply_patch",
        "tool_input": tool_input,
        "tool_use_id": "call_9Hq4wPz2Td",
    })
}

/// A patch with the given hunk lines between the begin and end lines.
fn patch_of(hunks: &[&str]) -> String {
    format!("*** Begin Patch\n{}\n*** End Patch\n", hunks.join("\n"))
}

fn add_hunk(path: &str) -> String {
    format!("*** Add File: {path}\n+one\n+two")
}

fn update_hunk(path: &str) -> String {
    format!("*** Update File: {path}\n@@ fn main() {{\n-    old();\n+    new();")
}

fn delete_hunk(path: &str) -> String {
    format!("*** Delete File: {path}")
}

fn move_hunk(from: &str, to: &str) -> String {
    format!("*** Update File: {from}\n*** Move to: {to}\n@@\n-old\n+new")
}

fn patch_edit(repo: &Path, hunks: &[&str]) -> Value {
    codex_patch_call(repo, Some(&patch_of(hunks)), "s-1")
}

/// The refusal of a patch whose file paths proctor cannot read: the refusal of
/// the gate, then the reason.
fn unreadable_patch_reason(world: &World, call: &Value) -> String {
    let reason = reason_of(&world.run(call)).unwrap();
    let prefix = format!(
        "{}\n",
        read_refusal_without_read_tool("AGENTS.md, docs/foundations.md")
    );
    assert!(
        reason.starts_with(&prefix),
        "the refusal starts with the refusal of the gate: {reason}"
    );
    reason[prefix.len()..].to_owned()
}

#[test]
fn a_codex_patch_that_adds_updates_or_deletes_a_guarded_file_is_refused_until_the_gate_opens() {
    let world = World::bare();
    let repo = read_repo(&world);
    let refusal = read_refusal_without_read_tool("AGENTS.md, docs/foundations.md");

    for (name, hunk) in [
        ("add", add_hunk("src/new.rs")),
        ("update", update_hunk("src/lib.rs")),
        ("delete", delete_hunk("src/old.rs")),
    ] {
        assert_eq!(
            reason_of(&world.run(&patch_edit(&repo, &[&hunk]))),
            Some(refusal.clone()),
            "{name} of a guarded file"
        );
    }

    for (file, response) in [
        (repo.join("AGENTS.md"), agents_whole(&repo)),
        (
            repo.join("docs").join("foundations.md"),
            foundations_whole(&repo),
        ),
    ] {
        world.after_with(&read_call_of(&repo, &file, "s-1", None), &response);
    }
    for hunk in [
        add_hunk("src/new.rs"),
        update_hunk("src/lib.rs"),
        delete_hunk("src/old.rs"),
    ] {
        assert!(
            silent(&world.run(&patch_edit(&repo, &[&hunk]))),
            "the gate is open"
        );
    }
}

#[test]
fn a_codex_patch_that_touches_only_unguarded_files_goes_through_and_one_guarded_file_refuses_it() {
    let world = World::bare();
    let repo = read_repo(&world);
    let other = world.repo("other-repo");
    let outside = path_text(&other.join("src").join("lib.rs")).to_owned();

    for (name, hunks) in [
        ("a Markdown file", vec![update_hunk("src/guide.md")]),
        ("a file outside the globs", vec![add_hunk("scripts/run.sh")]),
        ("a file of another repository", vec![update_hunk(&outside)]),
        (
            "an excepted file and a file outside the globs",
            vec![update_hunk("tests/cli.rs"), delete_hunk("README.md")],
        ),
    ] {
        let hunks: Vec<&str> = hunks.iter().map(String::as_str).collect();
        assert!(silent(&world.run(&patch_edit(&repo, &hunks))), "{name}");
    }

    let mixed = [update_hunk("README.md"), add_hunk("src/new.rs")];
    let mixed: Vec<&str> = mixed.iter().map(String::as_str).collect();
    assert!(
        reason_of(&world.run(&patch_edit(&repo, &mixed))).is_some(),
        "one guarded file in the patch"
    );
}

#[test]
fn a_codex_patch_that_moves_a_file_is_an_edit_of_both_paths() {
    let world = World::bare();
    let repo = read_repo(&world);

    for (name, from, to) in [
        ("into the guarded folder", "docs/draft.txt", "src/draft.rs"),
        (
            "out of the guarded folder",
            "src/draft.rs",
            "docs/draft.txt",
        ),
    ] {
        assert!(
            reason_of(&world.run(&patch_edit(&repo, &[&move_hunk(from, to)]))).is_some(),
            "a move {name}"
        );
    }
    assert!(
        silent(&world.run(&patch_edit(
            &repo,
            &[&move_hunk("docs/draft.txt", "docs/final.txt")]
        ))),
        "a move between unguarded files"
    );
}

#[test]
fn a_codex_patch_path_is_resolved_against_the_working_directory() {
    let world = World::bare();
    let repo = read_repo(&world);
    fs::create_dir_all(repo.join("src")).unwrap();
    fs::create_dir_all(repo.join("docs")).unwrap();
    let absolute = path_text(&repo.join("src").join("lib.rs")).to_owned();

    for (name, cwd, path, refused) in [
        (
            "a relative path under src",
            repo.join("src"),
            "lib.rs",
            true,
        ),
        (
            "a parent path into src",
            repo.join("docs"),
            "../src/lib.rs",
            true,
        ),
        (
            "the same name under docs",
            repo.join("docs"),
            "lib.rs",
            false,
        ),
        (
            "an absolute path",
            repo.join("docs"),
            absolute.as_str(),
            true,
        ),
    ] {
        let call = codex_patch_call(&cwd, Some(&patch_of(&[&update_hunk(path)])), "s-1");
        assert_eq!(reason_of(&world.run(&call)).is_some(), refused, "{name}");
    }
}

#[test]
fn a_codex_patch_in_a_heredoc_or_with_an_environment_line_is_read_like_any_other() {
    let world = World::bare();
    let repo = read_repo(&world);
    let plain = patch_of(&[&update_hunk("src/lib.rs")]);
    let heredoc = format!("<<'EOF'\n{plain}EOF\n");
    let with_environment = plain.replacen(
        "*** Begin Patch\n",
        "*** Begin Patch\n*** Environment ID: remote\n",
        1,
    );
    let unguarded_with_environment = patch_of(&[&update_hunk("README.md")]).replacen(
        "*** Begin Patch\n",
        "*** Begin Patch\n*** Environment ID: remote\n",
        1,
    );

    for (name, text) in [
        ("a heredoc", &heredoc),
        ("an environment line", &with_environment),
    ] {
        let call = codex_patch_call(&repo, Some(text), "s-1");
        assert_eq!(
            reason_of(&world.run(&call)),
            Some(read_refusal_without_read_tool(
                "AGENTS.md, docs/foundations.md"
            )),
            "{name}"
        );
    }
    let call = codex_patch_call(&repo, Some(&unguarded_with_environment), "s-1");
    assert!(
        silent(&world.run(&call)),
        "the environment id is not a file path"
    );
}

#[test]
fn a_codex_patch_whose_file_paths_cannot_be_read_is_refused_and_the_reason_says_why() {
    let world = World::bare();
    let repo = read_repo(&world);

    let no_text = unreadable_patch_reason(&world, &codex_patch_call(&repo, None, "s-1"));
    assert!(no_text.contains("no patch text"), "{no_text}");

    let no_hunk = unreadable_patch_reason(
        &world,
        &codex_patch_call(&repo, Some("*** Begin Patch\n*** End Patch\n"), "s-1"),
    );
    assert!(no_hunk.contains("no `*** Add File:`"), "{no_hunk}");

    let not_a_patch = unreadable_patch_reason(
        &world,
        &codex_patch_call(&repo, Some("replace the main function"), "s-1"),
    );
    assert!(not_a_patch.contains("no `*** Add File:`"), "{not_a_patch}");

    let empty_path = unreadable_patch_reason(
        &world,
        &codex_patch_call(&repo, Some(&patch_of(&["*** Delete File: "])), "s-1"),
    );
    assert!(
        empty_path.contains("`*** Delete File:` line names no path"),
        "{empty_path}"
    );

    let empty_move = unreadable_patch_reason(
        &world,
        &codex_patch_call(
            &repo,
            Some(&patch_of(&[
                "*** Update File: README.md\n*** Move to:  \n@@\n-a\n+b",
            ])),
            "s-1",
        ),
    );
    assert!(
        empty_move.contains("`*** Move to:` line names no path"),
        "{empty_move}"
    );

    // A patch with a readable unguarded path and an unreadable one is refused.
    let mixed = unreadable_patch_reason(
        &world,
        &codex_patch_call(
            &repo,
            Some(&patch_of(&["*** Delete File: README.md", "*** Add File:"])),
            "s-1",
        ),
    );
    assert!(mixed.contains("names no path"), "{mixed}");
}

#[test]
fn a_codex_patch_whose_file_paths_cannot_be_read_goes_through_once_the_gate_is_open() {
    let world = World::bare();
    let repo = read_repo(&world);
    for (file, response) in [
        (repo.join("AGENTS.md"), agents_whole(&repo)),
        (
            repo.join("docs").join("foundations.md"),
            foundations_whole(&repo),
        ),
    ] {
        world.after_with(&read_call_of(&repo, &file, "s-1", None), &response);
    }

    assert!(silent(&world.run(&codex_patch_call(&repo, None, "s-1"))));
}

#[test]
fn a_codex_patch_is_not_a_read_and_the_after_hook_stays_silent_on_it() {
    let world = World::bare();
    let repo = read_repo(&world);

    // The result of `apply_patch` is a text, as the Codex source builds it.
    world.after_with(
        &patch_edit(&repo, &[&update_hunk("AGENTS.md")]),
        &json!("Success. Updated the following files:\nM AGENTS.md\n"),
    );

    assert_eq!(
        reason_of(&world.run(&patch_edit(&repo, &[&add_hunk("src/new.rs")]))),
        Some(read_refusal_without_read_tool(
            "AGENTS.md, docs/foundations.md"
        ))
    );
}

#[test]
fn a_codex_patch_in_another_session_or_agent_is_refused_by_that_session_s_own_gate() {
    let world = World::bare();
    let repo = read_repo(&world);
    for (file, response) in [
        (repo.join("AGENTS.md"), agents_whole(&repo)),
        (
            repo.join("docs").join("foundations.md"),
            foundations_whole(&repo),
        ),
    ] {
        world.after_with(&read_call_of(&repo, &file, "s-1", None), &response);
    }
    let patch = patch_of(&[&add_hunk("src/new.rs")]);

    assert!(silent(&world.run(&codex_patch_call(
        &repo,
        Some(&patch),
        "s-1"
    ))));
    assert!(
        reason_of(&world.run(&codex_patch_call(&repo, Some(&patch), "s-2"))).is_some(),
        "another session has not read"
    );
}

#[test]
fn a_broken_gate_refuses_a_codex_patch_where_it_refuses_an_edit() {
    let world = World::bare();
    let repo = repo_with_gate(
        &world,
        "example-repo",
        &edit_gate_with(r"{ source-edit = { paths = [] } }"),
    );
    let other = world.repo("other-repo");

    assert!(reason_of(&world.run(&patch_edit(&repo, &[&update_hunk("README.md")]))).is_some());
    assert!(silent(
        &world.run(&patch_edit(&other, &[&update_hunk("README.md")]))
    ));
}

#[test]
fn a_gate_that_guards_code_search_leaves_a_codex_patch_alone() {
    let world = World::bare();
    let repo = repo_with_gate(&world, "example-repo", &edit_gate_with(r#""code-search""#));

    assert!(silent(
        &world.run(&patch_edit(&repo, &[&update_hunk("src/lib.rs")]))
    ));
    assert!(silent(&world.run(&codex_patch_call(&repo, None, "s-1"))));
}

#[test]
fn a_codex_cat_with_the_output_as_plain_text_counts() {
    let world = World::bare();
    let repo = read_repo(&world);

    // The shape of the Codex source: the `tool_response` is the output text.
    world.after_with(
        &codex_bash(&repo, "cat AGENTS.md", "s-1", None),
        &json!("one\ntwo\n"),
    );
    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md"))
    );

    world.after_with(
        &codex_bash(&repo, "cat docs/foundations.md", "s-1", None),
        &json!("first\nsecond\nthird\n"),
    );
    assert!(silent(&world.run(&edit_in(&repo))));
}

#[test]
fn a_codex_cat_of_a_file_that_holds_json_counts_as_the_text_it_printed() {
    let world = World::bare();
    let repo = read_repo(&world);
    let json_text = "{\"output\":\"x\",\"stdout\":\"y\"}\n";
    write(&repo.join("AGENTS.md"), json_text);

    world.after_with(
        &codex_bash(&repo, "cat AGENTS.md", "s-1", None),
        &json!(json_text),
    );

    assert_eq!(
        reason_of(&world.run(&edit_in(&repo))),
        Some(read_refusal("docs/foundations.md"))
    );
}

#[test]
fn a_codex_cat_that_printed_an_error_or_less_than_the_file_does_not_count() {
    let world = World::bare();
    let repo = read_repo(&world);

    for (name, command, output) in [
        (
            "a failed cat",
            "cat AGENTS.md",
            "cat: AGENTS.md: Permission denied\n",
        ),
        ("shortened output", "cat AGENTS.md", "one\n"),
        ("no output", "cat AGENTS.md", ""),
        ("a pipe", "cat AGENTS.md | head", "one\ntwo\n"),
        ("head", "head AGENTS.md", "one\ntwo\n"),
    ] {
        world.after_with(&codex_bash(&repo, command, "s-1", None), &json!(output));
        assert_eq!(
            reason_of(&world.run(&edit_in(&repo))),
            Some(read_refusal("AGENTS.md, docs/foundations.md")),
            "{name}"
        );
    }
}

#[test]
fn the_rules_and_check_tables_in_the_repository_file_do_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let mut config = String::from(
        "[rules]\nno-swallowed-error = \"required\"\n\n[check]\nexclude = [\"fixtures/**\"]\n\n",
    );
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    // The gate holds, and no deny names the `rules` or `check` key.
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn the_packs_table_in_the_repository_file_does_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let mut config = String::from("[packs]\ncore = { level = \"required\", reviewed = 1 }\n\n");
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    // The gate holds, and no deny names the `packs` key.
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn a_layers_table_in_the_repository_file_does_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let mut config = String::from(
        "[layers.domain]\npaths = [\"src/domain/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"domain\"]\n\n",
    );
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    // The gate holds, and no deny names the `layers` key.
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn a_broken_layer_map_in_the_repository_file_does_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    // A layer named `any`, and a layer with an absolute glob, no `may-import` and an unknown
    // key: each is an error for `proctor check`, and none is one for a gate.
    let mut config = String::from(
        "[layers.any]\npaths = [\"src/**\"]\nmay-import = []\n\n[layers.web]\npaths = [\"/src/web/**\"]\nbanned-packages = [\"example\"]\n\n",
    );
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn a_layer_with_a_role_in_the_repository_file_does_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let mut config = String::from(
        "[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = \"domain\"\n\n[layers.web]\npaths = [\"src/web/**\"]\nmay-import = [\"model\"]\n\n",
    );
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    // The gate holds, and no deny names the `role` key.
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn a_bad_role_of_a_layer_in_the_repository_file_does_not_break_its_gates() {
    // A role that proctor does not know, and a role that is not text: each is an error for
    // `proctor check`, and none is one for a gate.
    for role in ["\"domian\"", "1"] {
        let world = World::bare();
        let repo = world.repo("gated-repo");
        fs::create_dir_all(repo.join("src")).unwrap();
        let mut config = format!(
            "[layers.model]\npaths = [\"src/model/**\"]\nmay-import = []\nrole = {role}\n\n"
        );
        config.push_str(&gate_toml(
            "read-glossary-first",
            "src",
            &["prepare", "session"],
            "Run prepare session first.",
            "deny",
        ));
        write(&repo.join(".proctor").join("config.toml"), &config);

        assert_eq!(
            reason_of(&world.run(&grep_call(&repo))).as_deref(),
            Some("Run prepare session first."),
            "role = {role}"
        );
    }
}

#[test]
fn a_thresholds_table_in_the_repository_file_does_not_break_its_gates() {
    let world = World::bare();
    let repo = world.repo("gated-repo");
    fs::create_dir_all(repo.join("src")).unwrap();
    let mut config = String::from("[thresholds]\nno-long-parameter-list = 5\n\n");
    config.push_str(&gate_toml(
        "read-glossary-first",
        "src",
        &["prepare", "session"],
        "Run prepare session first.",
        "deny",
    ));
    write(&repo.join(".proctor").join("config.toml"), &config);

    // The gate holds, and no deny names the `thresholds` key.
    assert_eq!(
        reason_of(&world.run(&grep_call(&repo))).as_deref(),
        Some("Run prepare session first.")
    );
}

#[test]
fn a_bad_thresholds_table_in_the_repository_file_does_not_break_its_gates() {
    // A table that is not a table, a key that names no rule, a key that names a rule with no
    // threshold, and a value out of its range: each is an error for `proctor check`, and none is
    // one for a gate.
    for thresholds in [
        "thresholds = 5\n\n",
        "[thresholds]\nno-such-rule = 5\n\n",
        "[thresholds]\nno-catch-all = 5\n\n",
        "[thresholds]\nno-long-parameter-list = 99\n\n",
        "[thresholds]\nno-long-parameter-list = \"7\"\n\n",
    ] {
        let world = World::bare();
        let repo = world.repo("gated-repo");
        fs::create_dir_all(repo.join("src")).unwrap();
        let mut config = String::from(thresholds);
        config.push_str(&gate_toml(
            "read-glossary-first",
            "src",
            &["prepare", "session"],
            "Run prepare session first.",
            "deny",
        ));
        write(&repo.join(".proctor").join("config.toml"), &config);

        assert_eq!(
            reason_of(&world.run(&grep_call(&repo))).as_deref(),
            Some("Run prepare session first."),
            "{thresholds}"
        );
    }
}

#[test]
fn a_thresholds_table_in_the_user_file_denies_because_only_a_repository_sets_a_threshold() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&format!(
        "[thresholds]\nno-long-parameter-list = 5\n\n{CODE_INDEX_GATE}"
    ));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(reason.contains("thresholds"), "{reason}");
    assert!(
        reason.contains("the file holds `[[gate]]` tables only"),
        "{reason}"
    );
}

#[test]
fn a_packs_table_in_the_user_file_denies_because_only_a_repository_switches_a_pack_on() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&format!(
        "[packs]\ncore = {{ level = \"required\", reviewed = 1 }}\n\n{CODE_INDEX_GATE}"
    ));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(reason.contains("packs"), "{reason}");
}

#[test]
fn a_rules_table_in_the_user_file_still_denies_because_only_a_repository_turns_rules_on() {
    let world = World::new();
    let repo = world.indexed_repo("example-repo");
    world.write_user_config(&format!(
        "[rules]\nno-swallowed-error = \"required\"\n\n{CODE_INDEX_GATE}"
    ));

    let reason = reason_of(&world.run(&grep_call(&repo))).unwrap();

    assert!(reason.contains("rules"), "{reason}");
}
