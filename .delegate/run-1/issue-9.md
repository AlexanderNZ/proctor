# #9: Guarding edits: the source-edit action class

Issue: https://github.com/AlexanderNZ/proctor/issues/9

## What to build

A gate can guard edits: the `source-edit` action class (`docs/design/read-first-gate.md`). It refuses the harness's file-editing tools on files inside the repository whose path matches the gate's `paths` globs and none of its `except` globs. `when` becomes optional: a repository gate with no `when` applies everywhere in that repository.

This ticket uses the existing `command` opener, so it can be demonstrated before the `read` opener exists. It adds the `globset` dependency (accepted with the design).

## Acceptance criteria

- [ ] Claude Code `Edit`, `MultiEdit`, `Write` and `NotebookEdit` on a guarded path are refused while the gate is closed and allowed once it opens
- [ ] An edit that matches `except`, matches no `paths` glob, or is outside the repository goes through
- [ ] A repository gate with no `when` applies in its own repository and never in another
- [ ] A bad glob, an absolute path, a `..` path or an empty `paths` list makes the gate broken, and it denies visibly under the existing broken-gate rule
- [ ] A broken gate whose `guards` can't be read matches code search and any edit
- [ ] All existing tests stay green


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
