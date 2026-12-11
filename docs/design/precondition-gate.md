# Design: the precondition gate

Status: **accepted** 2026-12-10, with the `toml` dependency. Revised 2026-12-10 after the first blind review: the maintainer ruled how a broken configuration behaves (rule 2), and `on-error` became `unparsable-command`. The first implementation ticket builds exactly this; a change to the design is a change to this document first.

## The problem

Some rules are about order, not content: "explore the code index before you search the code", "read the domain glossary before you edit the source". A rule in a prompt is advice that an agent may skip. A precondition gate makes the order a fact: the harness refuses a class of tool calls until the same session and agent has done the required thing first.

The first configuration is a code-index gate: in a repository that a code-graph tool (for example CodeGraph) indexes, a code search with `grep`, `rg`, `find`, the Grep tool or the Glob tool is refused until the agent runs `codegraph explore`. A reference implementation of exactly this gate exists as a Python hook with 39 tests. This design generalises it, and its tests become proctor's acceptance tests (§ Acceptance tests).

The second configuration (a later ticket) is a read-first gate: an edit to source files is refused until the agent has read the repository's required documents in full.

## The contract

**Entry point:** `proctor hook pre-tool`. The harness runs it before each tool call.

- **Input:** one JSON object on stdin, in the Claude Code `PreToolUse` shape. Codex sends the same keys. OpenCode needs a small plugin that builds this shape (a later ticket). The fields read are `session_id`, `agent_id` (absent for a main session), `cwd`, `tool_name` and `tool_input` (`command` for the shell tool).
- **Output:** nothing, or exactly one JSON object:

  ```json
  {"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"<the gate's reason>"}}
  ```

- **Exit code:** always 0. A harness reads a deny from stdout, not from the exit code.
- **No side effect except markers.** The hook never runs a command, never reads the network, and never writes outside its state directory.

## Harness wiring

The harness keeps its own hook mechanism; proctor is the command it runs. A Claude Code `settings.json` entry:

```json
{ "hooks": { "PreToolUse": [ { "hooks": [ { "type": "command", "command": "proctor hook pre-tool", "timeout": 5 } ] } ] } }
```

- **No matcher.** proctor's configuration, not the harness, decides which tools matter. A matcher in the harness would be a second list that drifts from the gates: a new gate that needs `Read` or `Edit` would never see those calls. A call that no gate concerns costs one process start and prints nothing.
- **Codex** takes the same entry in its `hooks.json`: it sends the same input keys and accepts the same deny.
- **OpenCode** needs a plugin that turns `tool.execute.before` into this input, runs the command, and throws on a deny (a later ticket ships it).
- **Claude Code users** will install the entries from proctor's Claude Code plugin (a later ticket), not by hand.
- **A missing binary fails open:** the harness reports a non-blocking hook error and runs the tool. A gate that must hold sets `onFailure: "block"` on its hook entry where the harness supports it; pre-commit and CI stay the authority everywhere.
- Later hooks (`proctor hook post-edit` on `PostToolUse`, `proctor hook stop` on `Stop`) are further entries for the same binary.

## The model

A gate has four parts:

| Part | Meaning | First values |
|---|---|---|
| `when` | the condition, at the git top level of `cwd`, under which the gate guards | `path-exists = ".codegraph"` |
| `guards` | the class of tool calls the gate refuses while closed | `code-search` |
| `opens-on` | the action that opens the gate for this session and agent | `command = ["codegraph", "explore"]` |
| `reason` | the text the agent reads in the deny | free text, written for an agent |

Two more fields: `id` (unique; it names the gate's marker directory and appears in logs; ASCII letters, digits, `-`, `_` and `.`, not starting with `.`) and `unparsable-command` (`deny` or `allow`, default `deny`: what the gate does with a shell command that cannot be classified). `unparsable-command` does not govern configuration errors; rule 2 does.

**Action classes** are built in and harness-neutral. Each is a fixed rule, so its tests define it:

- `code-search`: the Grep or Glob tool; or a shell command with a segment whose program is `grep`, `rg`, `ag`, `ack` or `find`, or whose first two words are `git grep`.
- Later: `source-edit` (Edit, Write, MultiEdit or a patch on a path that matches globs) and the opener `read` (a Read of each listed file, in full).

**Shell segments.** A shell command is divided into simple commands at `;`, `&`, `|`, `(`, `)`, a backtick and a newline, outside quotes. Single quotes, double quotes and backslash escapes follow POSIX. Leading `NAME=value` assignments are skipped, and the program is the base name of the first word (`/usr/bin/grep` is `grep`). A command with an unclosed quote cannot be classified; the gate's `unparsable-command` decides.

**State.** A marker file means "this gate is open for this session and agent". The path is `<state>/proctor/gates/<gate id>/<sha256 of session_id, a zero byte, agent_id>`, where `<state>` is `$XDG_STATE_HOME`, else `$HOME/.local/state`, else (Windows) `%LOCALAPPDATA%`. A marker older than 7 days is removed when a new marker of the same gate is written. Each subagent has its own `agent_id`, so each subagent must open the gate itself.

**Rules of the decision**, in order:

1. Input that is not a JSON object, or has no `session_id` or no `tool_name`: print nothing.
2. Load the gates (§ Configuration). A configuration error never disables a gate silently, and never reaches beyond where the gate could apply. A file that cannot be parsed, or a gate entry that cannot be read, becomes a **broken gate**. A broken gate denies a call, with a reason that names the file and the error, only when all of these hold:
   - the call matches the gate's `guards`, if that part was read, or else any built-in action class;
   - the call has a git top level (so a call outside any repository, or with no `cwd`, gets nothing);
   - the gate's `when` holds at that top level, if that part was read.

   Otherwise a broken gate prints nothing. `unparsable-command` does not apply to configuration errors. A broken gate never blocks a Read or an Edit, so the agent can read and fix the file.
3. For each gate whose opener matches the call, the after-hook (`proctor hook post-tool`) writes its marker when the call has finished, and prints nothing (`docs/design/read-first-gate.md`, "Two hooks: one decides, one records"). This happens whatever `when` says (an opener outside the guarded repository also opens the gate). A call that opens a gate is never denied by that gate. A call that failed does not open the gate in Claude Code, which runs the after-hook for a success only (it sends a failed call to `PostToolUseFailure`, which proctor skips). No supported harness reports an exit status to proctor. **Codex reports no exit status**: its shell result is the output text only, and proctor does not guess success from that text. So in Codex any finished `codegraph explore` opens the code-index gate, also one that failed (maintainer ruling, 2026-12-11). The before-hook writes nothing.
4. For each gate whose `when` holds and whose `guards` match the call: if its marker is missing, deny with its `reason`. When two gates deny, the reasons are joined.
5. If the marker directory cannot be created or written, the gate does not deny: with nowhere to write the marker, a deny would refuse every search of the session for ever. The check reads the kind and the mode of the nearest existing directory only. It does not detect a directory that another user owns with a mode such as 0755, or a full disk or an access list: the standard library has no `access(2)`, and a new dependency is not worth this case. In those cases each refusal stands for the whole session.

## Configuration

Two optional TOML files, both read on each call:

- **User:** `$XDG_CONFIG_HOME/proctor/config.toml`, else `$HOME/.config/proctor/config.toml`, else (Windows) `%APPDATA%\proctor\config.toml`. For gates a person wants in every repository, such as the code-index gate.
- **Repository:** `<git top level>/.proctor/config.toml`. For gates of one repository, such as the read-first gate.

Gates from both files apply. A repository gate with the same `id` as a user gate replaces it, also when the repository gate is broken. A `path-exists` value must be a relative path with no `..` component; an absolute path or a `..` component is a configuration error, because the condition is about the repository. The git top level is the nearest directory at or above `cwd` that holds a `.git` entry (a directory or a worktree's `.git` file); no git process runs.

The code-index gate, as a user would write it:

```toml
[[gate]]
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
```

`unparsable-command = "allow"` keeps the reference behaviour: this gate guards a convenience, so an unparseable shell command must not block the agent. A gate that guards a rule people rely on keeps the default, `deny`.

## Program design

File layout of the change:

```diff
 src
 ├── lib.rs                # + pub mod declarations
 ├── cli.rs                # ~ adds `hook pre-tool`
+├── hook.rs               # stdin JSON → decision → stdout JSON; the only I/O boundary of the hook
+├── harness.rs            # the PreToolUse input and the deny output types (serde)
+├── shell.rs              # segments(command) and program words
+├── gate.rs               # Gate, ActionClass, Opener, Decision; decide()
+├── config.rs             # finding and parsing the two config files
+└── marker.rs             # the marker store on disk
 tests
+├── hook_pre_tool.rs      # black-box: the acceptance tests below
```

Call tree of one hook call:

```
main
  cli::run
    hook::pre_tool(stdin, environment) -> Option<String>
      harness::ToolCall::parse(stdin)            -> Option<ToolCall>
      config::top_level(cwd)                     -> Option<PathBuf>
      config::load(user_file, repository_file)   -> Gates (each with its load error, if any)
      gate::decide(&gates, &call, top_level, &mut markers) -> Decision
        Opener::matches(&call)  → markers.open(gate, session)
        ActionClass::matches(&call) && Condition::holds(top_level) && !markers.is_open(gate, session)
      harness::deny_output(reasons)              -> String
```

The main types (names are binding; field details are the specialist's):

```rust
pub struct ToolCall { pub session: SessionKey, pub cwd: Option<PathBuf>, pub tool: Tool }
pub struct SessionKey { session_id: String, agent_id: String }   // agent_id "" for a main session
pub enum Tool { Grep, Glob, Shell { command: String }, Other { name: String } }

pub struct Gate { pub id: GateId, pub when: Condition, pub guards: ActionClass,
                  pub opens_on: Opener, pub reason: String, pub unparsable_command: UnparsableCommand }
pub enum Condition { PathExists(PathBuf) }
pub enum ActionClass { CodeSearch }
pub enum Opener { Command(Vec<String>) }
pub enum UnparsableCommand { Deny, Allow }
pub enum Decision { Allow, Deny { reasons: Vec<String> } }
pub struct Gates { /* the gates that loaded, and the broken gates (rule 2) */ }

pub fn decide(gates: &Gates, call: &ToolCall, top_level: Option<&Path>, markers: &mut MarkerStore) -> Decision;
pub fn segments(command: &str) -> Result<Vec<Vec<String>>, UnclosedQuote>;
```

- No trait for the marker store: there is one implementation, and the tests drive the real binary with a temporary state directory.
- `Tool`, `ActionClass` and `Opener` are closed enums matched exhaustively, so a new action class is a compile error at every place that must handle it. A list of all action classes, if one is needed, is derived from an exhaustive match, not written by hand.
- A method's name tells what it does: a query does not write. The marker store's check for "can a marker be written here" is a separate, explicitly named step, not part of a method named like a read.
- `hook::pre_tool` is the only function that reads stdin or the environment. Every function below it takes values, so each can be tested on its own if a black-box test cannot reach a case.

## Acceptance tests

Black-box tests in `tests/hook_pre_tool.rs` run the built binary with `XDG_CONFIG_HOME`, `XDG_STATE_HOME` and `HOME` pointed at temporary directories, a user config holding the code-index gate above, and temporary git repositories made by creating a `.git` directory (no git process).

**Carried over from the reference implementation, unchanged in behaviour (35 cases):**

| Group | Cases |
|---|---|
| What is a code search | Grep and Glob denied; each of 13 shell forms denied (`grep -rn main .`, `rg main`, `ag main`, `ack main`, `find . -name '*.py'`, `git grep main`, `cd src && rg main`, `git status; grep -n main README.md`, `ls src \| grep main`, `echo $(rg -l main)`, `LC_ALL=C grep -r main .`, `/usr/bin/grep -r main .`, a newline before `rg main`); 7 shell forms allowed (`ls -la`, `echo grep main`, `git log --grep main`, `cat src/main.py`, `npm test`, `xgrep main`, `git status && git diff`); Read, Edit and an MCP tool named `grep` allowed |
| Where it applies | a subdirectory of an indexed repository is denied; a repository without `.codegraph/` is allowed; no git repository is allowed; a `.codegraph/` below the top level does not count; a repository nested in an indexed one has its own top level; a linked worktree (a `.git` file) of an indexed repository is denied |
| Opening | two searches before an opener are both denied; a deny writes no marker; a search after an opener is allowed; each of 4 opener forms opens (`codegraph explore "main"`, with a file argument, after `cd src &&`, from an absolute store path); an opener and a search in one command are refused once, and the retry after the opener finished goes through (3 forms; changed by `docs/design/read-first-gate.md`); `codegraph --version`, `codegraph status` and `echo codegraph explore main` do not open; an opener outside the indexed repository opens the gate; a search outside does not |
| Sessions and agents | one session's opener does not open another session; a subagent with no opener is denied after its parent opened; a subagent's opener opens only that subagent |
| Robustness | the hook never runs `codegraph` (a stub on `PATH` records no call); empty, non-JSON, a JSON array and a JSON object with no `session_id` all print nothing; a missing `cwd` prints nothing; an unwritable or uncreatable state directory gives no deny; markers older than 7 days are removed on the next write; two calls take under 2 seconds |
| Other harnesses | the Codex input (thread UUID session, `transcript_path: null`, `agent_type`) is denied, opened per session, and per subagent; the input the OpenCode plugin builds (no `agent_id`, `description` in `tool_input`) is denied and opened per session |

**Changed by this design (4 cases):**

| Reference test | Change |
|---|---|
| the deny's exact JSON shape and reason text | the shape is unchanged; the reason is the gate's configured `reason` |
| the marker is under `codegraph-explored` in the XDG state directory | the marker is under `proctor/gates/<gate id>/` |
| with no `XDG_STATE_HOME`, the marker is under `~/.local/state` | unchanged, with the new subdirectory |
| a shell command that does not parse prints nothing | now decided by `unparsable-command`: nothing with `allow` (the code-index gate), a deny with `deny` |

**New cases:**

1. No user and no repository configuration: every call prints nothing.
2. A repository gate in `.proctor/config.toml` applies only in that repository.
3. A repository gate with the same `id` as a user gate replaces it.
4. Two gates that both deny: one JSON object whose reason holds both reasons.
5. Opening one gate does not open another gate of the same session.
6. A configuration file that is not valid TOML: in a git repository, a code search gets a deny that names the file and the parse error; a Read or an Edit gets nothing; outside any git repository, or with no `cwd`, a code search gets nothing.
7. A gate with an unknown action class or an unknown field (for example `reasn`), also with `unparsable-command = "allow"`: the same visible deny under the same limits as case 6. When the broken gate's `when` was read and does not hold (a repository without `.codegraph/`), nothing.
8. `unparsable-command = "allow"` with an unclosed quote: nothing; `unparsable-command = "deny"` with the same command: a deny.
9. Windows: the suite passes on the Windows CI runner, with paths built by `std::path`.
10. A broken repository gate with the same `id` as a user gate replaces it: the user gate's reason does not appear.
11. A `path-exists` value that is absolute, or holds a `..` component, makes the gate broken (rule 2).


## Dependencies

One new dependency: **`toml`**, to parse the configuration files (std has no TOML parser; TOML is the configuration format of Cargo and of most Rust tools). Approved 2026-12-10 and added to `Cargo.toml` by the coordinator.

## Out of scope for this ticket

The read-first gate (`source-edit`, the `read` opener), the OpenCode plugin and the Claude Code plugin, `proctor init`, report-only logging, and any wiring in a consumer's own configuration.
