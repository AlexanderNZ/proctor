# #52: Layers 3: the benchmark repository

Issue: https://github.com/AlexanderNZ/proctor/issues/52

## What to build

Ticket 2a in `docs/design/layers.md` § The work. A script that writes the **benchmark repository** of § Speed: 2,000 source files, 500 in each of Rust, Java, TypeScript and C#, in eight layers, each file with ten imports, and a `.proctor/config.toml` with its `[layers]` table. The boundary tickets measure `proctor check` on it. It holds no rule.

## Acceptance criteria

- [ ] The script writes the same tree, byte for byte, each time it runs. It needs no network and no new dependency.
- [ ] The tree has the counts above. In Rust and TypeScript, the imports lead to files in other layers and inside each layer, and some are library imports, so L1 and L2 have work to do.
- [ ] The map passes the checks of Layers 1 and 2: `proctor check` with `core` on doesn't exit 2.
- [ ] `docs/design/layers.md` § Speed says how to run it and the two `hyperfine -N --warmup 3 --runs 20` measures: one with `core` and `layers` on, one with only `core`, both with the same files and the same `[layers]` table.

## Blocked by

- #51

