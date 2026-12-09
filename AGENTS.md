# Agent instructions

This repository holds `proctor`: a Rust command-line tool (crate `proctor-cli`, binary `proctor`) in `src/`, with black-box tests in `tests/`.

- The agent rules for this repository are in `docs/agents/delegation.md`. Read that document before you change a file. Its gates and hotspots bind every agent.
- The design decisions are in `docs/foundations.md`. Read it before you design a change.
- proctor is a public tool. Never put a personal path, a personal name, a machine name or a private project name in a file. The neutrality test checks this when a maintainer sets `PROCTOR_NEUTRALITY_DENYLIST`.
