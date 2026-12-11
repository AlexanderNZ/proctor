# Design: the read-first gate

Status: **accepted** 2026-12-10, with the `globset` dependency. Reads count in the after-hook (`proctor hook post-tool`), and the code-index opener moves there too. A change to the design is a change to this document first.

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

On a harness with no Read tool (Codex), the last line says so instead: "Read each file in full, with no offset or limit. This harness has no Read tool: a plain `cat <file>` of the whole file, with no pipe and no option, counts."

The agent reads those two files with its normal Read tool. After each read finishes, the harness tells proctor what came back, and proctor records the file as read if the whole file arrived. Once both are recorded, the next edit goes through, and so does every edit after it in that session.

Nothing else changes. The agent can still read, search and run commands. Only edits to the guarded paths wait.

Be clear about what this proves. It proves the agent was shown the whole document. It doesn't prove the agent understood it, or that the document survives the next context compaction. No hook can prove that. A gate guarantees exposure, and that's all it promises.

## Two hooks: one decides, one records

A harness can call proctor at two moments: just before a tool runs, and just after it finishes. This design uses both, and gives each one job.

- **Before a tool runs, proctor decides.** It reads its markers and answers allow or refuse. It writes nothing.
- **After a tool finishes, proctor records.** If the tool was a read that succeeded and returned the whole file, it writes a marker. It never refuses anything, because the tool has already run.

Why not record before? Because before the tool runs, proctor only sees the request. A read of a file that doesn't exist, a read you deny, or a read the harness cuts short would all count. After the tool runs, proctor sees the result.

The same flaw sits in the gate we already have: it opens when proctor sees a `codegraph explore` request, even if the command then fails. This design moves that opener to the after-hook too, so every gate follows one rule. The before-hook decides, and the after-hook records.

Every harness proctor supports has both moments:

| Harness | Before | After | Failed calls |
|---|---|---|---|
| Claude Code | `PreToolUse` | `PostToolUse` | go to a separate `PostToolUseFailure` event, which proctor doesn't listen to |
| Codex | `PreToolUse` | `PostToolUse` | a shell command that exits non-zero still fires `PostToolUse`, and its result holds the output text only, with no exit status. proctor can't tell a failed command from a success. For a `cat` read this is safe: proctor compares the output with the file on disk, and a failed `cat` can't match it. For `codegraph explore` it isn't: in Codex, any finished explore opens the code-index gate, also a failed one (maintainer ruling, 2026-12-11). Only a harness that does not run the after-hook for a failed call (Claude Code) keeps a failed explore from opening the gate. No supported harness reports an exit status to proctor |
| OpenCode | `tool.execute.before` | `tool.execute.after` | to confirm from the OpenCode source |

Sources: the Claude Code hooks reference (code.claude.com/docs/en/hooks), the Codex hooks reference (developers.openai.com/codex/hooks), and the OpenCode plugin docs, all read on 2026-12-10.

The record hook prints nothing. That matters on Codex, where a `PostToolUse` answer of "block" replaces the tool's output with the hook's message. A recording hook must leave the agent's view of the result alone.

Two consequences need handling:

- **Only one hook installed.** If someone wires the before-hook and not the after-hook, nothing is ever recorded, and every guarded edit is refused for good. That's the worst way to fail, so proctor makes it visible. The after-hook leaves a per-session note that it has run at least once. When the before-hook refuses an edit in a session where the after-hook has never run, the refusal says so: "proctor's post-tool hook isn't installed, so reads can't be recorded. See the setup docs."
- **A read and an edit sent together.** An agent can send both in one batch, and the harness may check the edit before the read has been recorded. The edit is refused once, and the refusal says to retry. The retry goes through. That's annoying, but it's safe.

## How it works: gates, guards and openers

This builds on the gate we already have (`docs/design/precondition-gate.md`). A **gate** is a rule in proctor's configuration with two halves:

- **what it guards**: the kind of tool call it refuses while it's closed;
- **what opens it**: the thing the agent has to do first.

The first gate we built guards *code search* and opens when the agent runs `codegraph explore`. This design adds one new thing to guard and one new way to open.

| | Existing (code-index gate) | New (read-first gate) |
|---|---|---|
| Guards | `code-search`: Grep, Glob, or a shell `grep`/`rg`/`find` | `source-edit`: an edit to a file whose path matches globs you choose |
| Opens on | `command`: the agent runs a named command (`codegraph explore`) | `read`: the agent reads each named file, all the way through |

**Is the read opener a tool? No.** It isn't something the agent calls. It's a line in proctor's configuration that says "this gate opens once these files have been read". The agent uses the Read tool it already has, and proctor's after-hook, which sees every finished tool call, keeps count.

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
- A leading `./` in a glob is ignored: `./src/**` matches as `src/**`. proctor strips one `./` once, where it reads the glob, so every later step sees the plain glob. A path that has no `./` component once the repository root is removed would otherwise never match, and the gate would guard nothing without a word.
- Matching is lexical and case-sensitive. proctor compares the path of an edit, as the harness gives it, with the globs, and it reads no file system. Two limits follow:
  - An edit through a symlinked spelling of the repository (for example `/var` and `/private/var` on macOS) is not matched. proctor does not make the path canonical, because the file of an edit can be new and then has no canonical path yet.
  - Case counts on every file system. With `paths = ["src/**"]`, an edit to `SRC/lib.rs` is not guarded, also on a file system that ignores case. One configuration then means the same on every OS.
- A path that is absolute, holds a `..`, or is empty is a configuration error. So is a glob with a `:` as its second character: it looks like a Windows drive prefix (`C:`), and proctor refuses it on every OS, so one configuration means the same on every OS. The message names this reason. The gate becomes "broken" and denies visibly, under the rule we already agreed (precondition gate, rule 2). A typo should never quietly switch a gate off.

## What counts as an edit

An edit is one of the harness's file-editing tools, on a file inside the repository that matches `paths` and doesn't match `except`.

| Harness | Edit tools | Where the path is |
|---|---|---|
| Claude Code | `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | `file_path` (`notebook_path` for notebooks) |
| OpenCode | its edit, write and patch tools, as the plugin passes them | to confirm from the OpenCode source |
| Codex | `apply_patch` | inside the patch text, `tool_input.command`: one `*** Add File:`, `*** Update File:` or `*** Delete File:` line per file, and a `*** Move to:` line for a move |

The tickets confirm the OpenCode and Codex names from their source code, not from memory, and the tests record where they came from. The Codex row was confirmed on 2026-12-11 from the Codex source (`codex-rs/core/src/tools/handlers/apply_patch.rs` and `codex-rs/apply-patch/src/parser.rs`).

A Codex patch counts as an edit of every file that it names, a moved file under both its old and its new path. A patch whose file paths can't be read (no patch text, no file header, or a header with no path) counts as an edit of a guarded file, and the refusal says why.

There's one hole, and it's worth naming. An agent can change a file through the shell (`sed -i`, `echo > file`, a script), and the hook can't see which files a shell command writes. This gate doesn't close that gap. The end-of-turn check and the pre-commit check do, in later designs. Until they land, the docs say so plainly.

## What counts as reading a file

The point is to read the whole document, not to skim the first screen, so the rules are strict. proctor checks them in the after-hook, on the result:

- **A Read that succeeded and returned every line of the file** counts. Asking for the whole file isn't enough: Claude Code's Read tool stops at about 2,000 lines even with no `offset` or `limit`, and a document that long doesn't count from one read. A captured Claude Code 2.1.336 event settles how: the Read result is `{ type: "text", file: { filePath, content, numLines, startLine, totalLines } }`, and a read is complete when `startLine` is 1 and `numLines` equals `totalLines`. (`totalLines` counts the empty line after a final newline.) The request's `offset` and `limit` don't matter; the result decides.
- **A shell `cat` of the file, on its own, that exits 0** counts, for harnesses that have no Read tool, such as Codex. `cat AGENTS.md | head` doesn't. proctor compares the output with the file on disk, so output the harness shortened doesn't count either.
  - The file of the `cat` can be a path relative to the working folder, a `./` path or an absolute path. On Windows it can also be a `C:/...` path, or a Git Bash drive path `/c/...`, which proctor reads as `C:/...`.
  - An unquoted path with backslashes never counts: a POSIX shell reads each `\` as an escape, so `cat C:\repo\AGENTS.md` names another file.
  - Limit: proctor reads a `cat` command as Git Bash does, the shell Claude Code uses on Windows. A harness whose shell on native Windows is PowerShell or cmd, where backslash paths are normal, is not supported for `cat` reads. Its agent reads with the Read tool where it has one.
- A partial read, a failed read, or a read of some other file changes nothing.

proctor remembers each full read for that session and agent, so the agent can read the files in any order. When the last one is read, the gate opens. A subagent has its own count: it reads the files itself, just as it runs its own `codegraph explore` today.

A Read is never refused. An agent can always read its way out of the gate.

## The program design

```diff
 src
 ├── cli.rs       # ~ a second hook command: `proctor hook post-tool`
 ├── hook.rs      # ~ pre-tool only decides; post-tool only records
 ├── harness.rs   # ~ new tool kinds: Read { path } and Edit { path }, and the after-event: the tool plus its result
 ├── gate.rs      # ~ ActionClass::SourceEdit(PathSet), Opener::Read(Vec<RepoPath>), `when` optional
+├── patch.rs     # the files that a Codex `apply_patch` call names
+├── paths.rs     # RepoPath (a checked, repository-relative path) and PathSet (include and except globs)
 ├── marker.rs    # ~ a store: one read marker per full read, and one gate marker per finished opener command; a read gate has no gate marker and is open when no listed file is unread
 └── config.rs    # ~ the table form of `guards`, the `read` list, the optional `when`
```

The harness setup gains one entry: `proctor hook post-tool` on the after-event, with no matcher, beside the existing `proctor hook pre-tool`.

```rust
pub enum Tool { Grep, Glob, Shell { command: String }, Read { path: PathBuf }, Edit { path: PathBuf }, Patch { files: PatchedFiles }, Other { name: String } }
pub enum ActionClass { CodeSearch, SourceEdit(PathSet) }
pub enum Opener { Command(Vec<String>), Read(Vec<RepoPath>) }
```

- `ActionClass` now carries data, so it is no longer `Copy`. A broken gate whose `guards` couldn't be read matches every class, which now means code search and any edit.
- Each full read leaves a small marker in proctor's state folder: `<state>/proctor/gates/<gate id>/<session>.read/<hash of the path>`. A read gate has no marker of its own: it is open when no listed file lacks a read marker, so a file added to the list closes it again. The gate marker means "open" only for a gate that opens on a command. Read markers are pruned after 7 days like the rest.

## How we'll know it works

Black-box tests, run against the built binary, like the precondition gate's:

1. Edit, Write, MultiEdit and NotebookEdit on a guarded path are refused before the reads, and allowed after.
2. An edit that matches `except`, matches no `paths` glob, or sits outside the repository goes through.
3. Reading every listed file opens the gate. Reading only some keeps it closed, and the refusal lists exactly the files still unread.
4. A read counts only in the after-hook. The before-hook sees a Read and records nothing, and the after-hook records it.
5. A Read result that holds fewer lines than the file doesn't count, whatever the `offset` and `limit` were. A complete result does.
6. `cat AGENTS.md` that exits 0 with the whole file counts. A non-zero exit, shortened output, `cat AGENTS.md | head` and `head AGENTS.md` don't.
7. `codegraph explore` opens the code-index gate only in the after-hook. Claude Code keeps the gate closed for a failed explore, because it runs the after-hook for a success only (and proctor skips a `PostToolUseFailure` input). Codex runs the after-hook also for a failed command and reports no exit status, so there any finished explore opens the gate.
8. The before-hook writes no file, ever.
9. The after-hook prints nothing and exits 0 on every input, including input it can't parse.
10. In a session where the after-hook has never run, a refused edit says the post-tool hook isn't installed.
11. Reads count per session and agent, and per gate.
12. A Read and a `cat` are never refused.
13. A gate with no `when` applies in its own repository, and never in another one.
14. A bad glob, an absolute path, a `..` path or an empty list makes the gate broken, and it denies visibly.
15. The OpenCode and Codex edit inputs and after-events, in the shapes confirmed from their source, are read correctly.
16. The existing tests stay green, apart from the ones that expect the code-index gate to open in the before-hook. Those move to the after-hook.

## The one new dependency

**`globset`**, from the author of ripgrep (MIT or Unlicense), to match the path globs. Rust's standard library has no glob matcher, and a hand-rolled one would be a second, weaker copy of something that's been tested for years. Every dependency is permanent, so this one is your call.

## Not in this design

Gating shell writes. A read spread across several partial reads. Noticing that a required document changed after it was read. Each is real, and none blocks the first version.
