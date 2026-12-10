# Design: the read-first gate

Status: **proposed**, waiting for maintainer approval.

Extends `docs/design/precondition-gate.md`. Every rule there still holds; this document adds one action class, one opener and the tool kinds they need.

## The problem

An agent that edits code before it reads the repository's domain model and design decisions writes code that works but does not fit: names that disagree with the glossary, rules in the wrong layer. "Read `CONTEXT.md` first" in a prompt is advice. The read-first gate makes it a fact: an edit to the source is refused until the same session and agent has read the listed documents in full.

## Configuration

A repository gate in `.proctor/config.toml`:

```toml
[[gate]]
id = "read-first"
guards = { source-edit = { paths = ["src/**"], except = ["**/*.md", "tests/**"] } }
opens-on = { read = ["AGENTS.md", "docs/foundations.md"] }
reason = "Read the agent instructions and the design decisions before you change the source."
```

- `guards` takes the existing string form (`"code-search"`) or a table with one key, the action class, and its settings.
- `when` becomes optional. With no `when`, the gate guards wherever its file applies (for a repository gate: in that repository).
- The paths of `source-edit` and `read` are relative to the git top level. They use glob syntax: `*` within one path component, `**` across components. The same validation as `path-exists` applies: no absolute path, no `..` component, and not empty. A bad value makes the gate broken (rule 2 of the precondition gate).

## The `source-edit` action class

A call fits `source-edit` when it is an edit tool, and the file it edits is inside the git top level and matches a `paths` glob and no `except` glob.

The edit tools, by harness:

| Harness | Tool names | Path field |
|---|---|---|
| Claude Code | `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | `file_path` (`notebook_path` for `NotebookEdit`) |
| OpenCode | `edit`, `write`, `patch`, as the plugin passes them | to be confirmed from the OpenCode source |
| Codex | its file-edit tool, if its hook input exposes one | to be confirmed from the Codex source |

The specialist confirms the OpenCode and Codex names and fields from their source code and records the source in the tests. A tool that is not in the table is `Other` and fits no class.

A file write through the shell (`sed -i`, `echo > file`, a script) does not fit `source-edit`: the hook cannot see which files a shell command writes. The end-of-turn check and pre-commit (later designs) cover that path. The docs state this limit.

## The `read` opener

The opener lists files. The gate opens for a session and agent when that session and agent has read **each** listed file **in full**:

- the Read tool (`Read` in Claude Code; the OpenCode plugin passes its read tool as `Read`) with the file's path, and either no `offset` and no `limit`, or an `offset` of at most 1 and a `limit` of at least the file's line count. The hook counts the lines of the file when the read has a `limit`;
- or a shell command with exactly one segment, `cat` followed only by file operands, one of which is the listed file. This lets a harness with no Read tool satisfy the opener. A `cat` piped into `head`, or any other segment, does not count.

A read of a path outside the list, or a partial read, changes nothing. Each full read of a listed file writes a **progress marker**. When the last listed file is read, the gate's marker is written, as for any opener. Progress markers live beside the gate's markers: `<state>/proctor/gates/<gate id>/<session key>.read/<sha256 of the repository-relative path>`. They follow the same 7-day pruning.

A Read is never denied by a gate, so an agent can always read its way out.

## The deny

For a gate whose opener is `read`, the deny reason is the gate's `reason` followed by the list of the files **not yet** read, by repository-relative path, one per line:

```
Read the agent instructions and the design decisions before you change the source.
Not read yet: docs/foundations.md
Read each file in full with the Read tool (no offset or limit).
```

## Program design

```diff
 src
 ├── harness.rs   # ~ Tool gains Read { path, whole } and Edit { path }; the tool-name table above
 ├── gate.rs      # ~ ActionClass::SourceEdit(PathSet), Opener::Read(Vec<RepoPath>), `when` optional
+├── paths.rs     # RepoPath (relative, validated), PathSet (include and except globs)
 ├── marker.rs    # ~ progress markers for the read opener
 └── config.rs    # ~ the table form of `guards`, `read` lists, optional `when`
```

```rust
pub enum Tool { Grep, Glob, Shell { command: String }, Read { path: PathBuf, range: ReadRange }, Edit { path: PathBuf }, Other { name: String } }
pub enum ReadRange { Whole, Lines { offset: u64, limit: Option<u64> } }
pub enum ActionClass { CodeSearch, SourceEdit(PathSet) }
pub enum Opener { Command(Vec<String>), Read(Vec<RepoPath>) }
pub struct RepoPath(/* a validated repository-relative path */);
pub struct PathSet { /* include and except globs, and their source strings for messages */ }
```

- `ActionClass` carries data now, so it is no longer `Copy`. A broken gate with unreadable `guards` matches every class: `code-search`, and `source-edit` with every path.
- `decide` passes the git top level to `ActionClass::matches` and `Opener::matches`, which need it to resolve paths.
- An opener is matched before any deny, as today. A `read` opener records progress and opens the gate only on the last file.

## Acceptance tests (black-box, as for the precondition gate)

1. An Edit, a Write, a MultiEdit and a NotebookEdit of a matching path are denied before the reads, and allowed after.
2. An edit of a path that matches `except`, that matches no `paths` glob, or that is outside the top level is allowed.
3. A whole Read of each listed file opens the gate. A Read of only some files keeps it closed, and the deny lists exactly the files not yet read.
4. A Read with an `offset` above 1, or a `limit` below the line count, does not count. A Read whose `limit` covers the whole file counts.
5. `cat <listed file>` counts. `cat <listed file> | head` and `head <listed file>` do not.
6. Progress is per session and agent, and per gate.
7. A Read and a `cat` are never denied by the gate.
8. A gate with no `when` guards in its repository. A repository gate does not apply in another repository.
9. A bad glob, an absolute path, a `..` path or an empty list makes the gate broken (precondition gate rule 2).
10. The OpenCode and Codex edit inputs (in the shapes confirmed from their source) are classified as edits.
11. The existing 95 tests stay green.

## Dependencies

**`globset`** (by the ripgrep author; MIT or Unlicense), for the path globs. std has no glob matcher, and a hand-written one would be a second, weaker copy of a well-tested rule. It is a maintainer decision.

## Out of scope

Gating shell writes; a read that spans several partial Reads; the docs that a gate requires changing after they are read.
