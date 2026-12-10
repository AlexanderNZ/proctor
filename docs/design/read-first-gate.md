# Design: the read-first gate

Status: **proposed**, waiting for maintainer approval.

An agent should read the rules of a codebase before it changes the code. Today that's a polite request in a prompt. This design makes it a fact.

## The problem

Coding agents are very good at writing code that works and very bad at writing code that fits. They name things in ways that contradict the domain glossary. They put a business rule in the wrong layer. They solve a problem the architecture document already solved, differently.

The documents that would have stopped them usually sit in the repository the whole time: an `AGENTS.md`, a glossary, a set of design decisions. In one of my projects, an agent proposed three designs in a row for the same billing change, and each was wrong for the same reason. It hadn't read the domain model sitting two folders away.

You can tell an agent to read those files first. It'll often agree, and then go ahead and edit the code anyway. Advice is a suggestion. A gate is a rule.

## Before and after

**Before.** An agent opens a session, reads the ticket and goes straight for `src/`. Your `AGENTS.md` and your design docs are words in a prompt that the agent may or may not take seriously.

**After.** The agent tries to edit a file under `src/`. proctor refuses the edit and tells it, in plain words, which documents it hasn't read yet:

```
Read the agent instructions and the design decisions before you change the source.
Not read yet: AGENTS.md, docs/foundations.md
Read each file in full with the Read tool (no offset or limit).
```

The agent reads those two files with its normal Read tool. proctor notices each full read. Once both are read, the next edit goes through, and so does every edit after it in that session.

Nothing else changes. The agent can still read, search and run commands. Only edits to the guarded paths wait.

## How it works: gates, guards and openers

This builds on the gate we already have (`docs/design/precondition-gate.md`). A **gate** is a rule in proctor's configuration with two halves:

- **what it guards**: the kind of tool call it refuses while it's closed;
- **what opens it**: the thing the agent has to do first.

The first gate we built guards *code search* and opens when the agent runs `codegraph explore`. This design adds one new thing to guard and one new way to open.

| | Existing (code-index gate) | New (read-first gate) |
|---|---|---|
| Guards | `code-search`: Grep, Glob, or a shell `grep`/`rg`/`find` | `source-edit`: an edit to a file whose path matches globs you choose |
| Opens on | `command`: the agent runs a named command (`codegraph explore`) | `read`: the agent reads each named file, all the way through |

**Is the read opener a tool? No.** It isn't something the agent calls. It's a line in proctor's configuration that says "this gate opens once these files have been read". The agent uses the Read tool it already has, and proctor, which sees every tool call through the harness hook, keeps count.

## The configuration

A repository turns the gate on in its own `.proctor/config.toml`:

```toml
[[gate]]
id = "read-first"
guards = { source-edit = { paths = ["src/**"], except = ["tests/**", "**/*.md"] } }
opens-on = { read = ["AGENTS.md", "docs/foundations.md"] }
reason = "Read the agent instructions and the design decisions before you change the source."
```

- `paths` and `except` are globs relative to the root of the repository. `*` matches within one folder name, and `**` matches across folders.
- `when`, the condition from the precondition gate, becomes optional. A repository gate with no `when` applies everywhere in that repository.
- A path that is absolute, holds a `..`, or is empty is a configuration error. The gate becomes "broken" and denies visibly, under the rule we already agreed (precondition gate, rule 2). A typo should never quietly switch a gate off.

## What counts as an edit

An edit is one of the harness's file-editing tools, on a file inside the repository that matches `paths` and doesn't match `except`.

| Harness | Edit tools | Where the path is |
|---|---|---|
| Claude Code | `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | `file_path` (`notebook_path` for notebooks) |
| OpenCode | its edit, write and patch tools, as the plugin passes them | to confirm from the OpenCode source |
| Codex | its file-edit tool, if its hook shows one | to confirm from the Codex source |

The ticket confirms the OpenCode and Codex names from their source code, not from memory, and the tests record where they came from.

There's one hole, and it's worth naming. An agent can change a file through the shell (`sed -i`, `echo > file`, a script), and the hook can't see which files a shell command writes. This gate doesn't close that gap. The end-of-turn check and the pre-commit check do, in later designs. Until they land, the docs say so plainly.

## What counts as reading a file

The point is to read the whole document, not to skim the first screen, so the rules are strict:

- **The Read tool with no `offset` and no `limit`** counts. So does a Read whose range starts at the top and covers every line. proctor counts the file's lines to check.
- **A shell `cat` of the file, on its own,** counts, for harnesses that have no Read tool. `cat AGENTS.md | head` doesn't.
- A partial read, or a read of some other file, changes nothing.

proctor remembers each full read for that session and agent, so the agent can read the files in any order. When the last one is read, the gate opens. A subagent has its own count: it reads the files itself, just as it runs its own `codegraph explore` today.

A Read is never refused. An agent can always read its way out of the gate.

## The program design

```diff
 src
 ├── harness.rs   # ~ new tool kinds: Read { path, range } and Edit { path }, from the table above
 ├── gate.rs      # ~ ActionClass::SourceEdit(PathSet), Opener::Read(Vec<RepoPath>), `when` optional
+├── paths.rs     # RepoPath (a checked, repository-relative path) and PathSet (include and except globs)
 ├── marker.rs    # ~ remembers each full read, then opens the gate on the last one
 └── config.rs    # ~ the table form of `guards`, the `read` list, the optional `when`
```

```rust
pub enum Tool { Grep, Glob, Shell { command: String }, Read { path: PathBuf, range: ReadRange }, Edit { path: PathBuf }, Other { name: String } }
pub enum ReadRange { Whole, Lines { offset: u64, limit: Option<u64> } }
pub enum ActionClass { CodeSearch, SourceEdit(PathSet) }
pub enum Opener { Command(Vec<String>), Read(Vec<RepoPath>) }
```

- `ActionClass` now carries data, so it is no longer `Copy`. A broken gate whose `guards` couldn't be read matches every class, which now means code search and any edit.
- Each full read leaves a small marker in proctor's state folder, beside the gate's own marker: `<state>/proctor/gates/<gate id>/<session>.read/<hash of the path>`. These are pruned after 7 days like the rest.

## How we'll know it works

Black-box tests, run against the built binary, like the precondition gate's:

1. Edit, Write, MultiEdit and NotebookEdit on a guarded path are refused before the reads, and allowed after.
2. An edit that matches `except`, matches no `paths` glob, or sits outside the repository goes through.
3. Reading every listed file opens the gate. Reading only some keeps it closed, and the refusal lists exactly the files still unread.
4. A Read with an `offset` above 1, or a `limit` short of the file's length, doesn't count. A Read whose `limit` covers the whole file does.
5. `cat AGENTS.md` counts. `cat AGENTS.md | head` and `head AGENTS.md` don't.
6. Reads count per session and agent, and per gate.
7. A Read and a `cat` are never refused.
8. A gate with no `when` applies in its own repository, and never in another one.
9. A bad glob, an absolute path, a `..` path or an empty list makes the gate broken, and it denies visibly.
10. The OpenCode and Codex edit inputs, in the shapes confirmed from their source, count as edits.
11. The 95 existing tests stay green.

## The one new dependency

**`globset`**, from the author of ripgrep (MIT or Unlicense), to match the path globs. Rust's standard library has no glob matcher, and a hand-rolled one would be a second, weaker copy of something that's been tested for years. Every dependency is permanent, so this one is your call.

## Not in this design

Gating shell writes. A read spread across several partial reads. Noticing that a required document changed after it was read. Each is real, and none blocks the first version.
