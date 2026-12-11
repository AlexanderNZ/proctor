# #21: The after-hook note and can_record: two accuracy gaps from the review of #8

Issue: https://github.com/AlexanderNZ/proctor/issues/21

Two small accuracy gaps that the blind review of #8 found. Neither blocks #8.

## 1. The "post-tool hook has not run" notice can be wrong

The after-hook writes its per-session note only when a gate applies to the call's working folder. A session whose after-hook has run only in folders with no gate has no note. A later refusal in a gated repository then says the post-tool hook hasn't run in this session, which isn't true. The read-first design describes the note as "has run at least once".

## 2. `can_record` doesn't mention a folder owned by another user

`can_record` checks whether the state folder is read-only. On Unix, a folder owned by another user with mode 0755 isn't read-only by that test, yet the hook can't write there. Each refusal then stands for the whole session. The doc comment names a full disk and an access list, but not ownership. The trade-off is acceptable: the standard library has no `access(2)` without a new dependency. The comment should say so, and the precondition-gate design should record it.

## Acceptance criteria

- [ ] The after-hook leaves its per-session note on every call it reads, whether or not a gate applies
- [ ] A test: a session whose after-hook ran only in an ungated folder doesn't get the "hasn't run" notice in a gated repository
- [ ] `can_record`'s doc comment names the ownership case and why it isn't detected
- [ ] `docs/design/precondition-gate.md` Scope rule 5 records the same limit


## Coordinator rulings

- None needed. The two points and their acceptance criteria are complete.

The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
