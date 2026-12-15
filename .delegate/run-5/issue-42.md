# #42: Packs 5: proctor's own repository switches to [packs] core

Issue: https://github.com/AlexanderNZ/proctor/issues/42

## What to build

The last slice of `docs/design/packs.md`: proctor's own repository swaps its five `[rules]` lines for `[packs] core = { level = "required", reviewed = 1 }`, so proctor checks itself the way packs.md recommends. It can only land after a release that knows `[packs]` is installed where the hooks run, because an older proctor treats an unknown top-level key as a broken file and refuses agents' tool calls in the repository (packs.md § Turning it on).

## Acceptance criteria

- [ ] `.proctor/config.toml` holds `[packs]` and no `[rules]` line that only repeats a pack level; any rule kept below its recommended level keeps a `[rules]` line with a comment that says why.
- [ ] `proctor check` on proctor gives the same findings as before the swap (show both runs).
- [ ] CI's "proctor checks proctor" step passes.
- [ ] The report names the installed proctor version that the hooks use, and it is a release that holds #36, #38, #39 and #40.

## Blocked by

- #40
- a release that holds #36, #38, #39 and #40, installed where the hooks run


## Coordinator note (2026-12-15)

The blocker is met: proctor v0.3.0 is released, and the maintainer rebuilt their configuration, so the hooks that gate agents on this machine run proctor 0.3.0 (it knows `[packs]`). CI builds proctor fresh. Each of the five rules is at its recommended level today (R1 and R7b required; R7a, F2 and F7 flagged), so `[packs] core = { level = "required", reviewed = 1 }` should give the same levels with no `[rules]` line: confirm this with a run before and after.

The accepted design that this ticket names (docs/design/packs.md) is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
