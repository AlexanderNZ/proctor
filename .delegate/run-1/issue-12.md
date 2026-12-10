# #12: R1 no-swallowed-error for Rust, proven by its examples

Issue: https://github.com/AlexanderNZ/proctor/issues/12

## What to build

The first pattern rule, R1 `no-swallowed-error`, for Rust, proven by its example files (`docs/design/pattern-rules.md`). This brings in the embedded ast-grep engine, the one registry of rules, and R1's folder: its name and message words, its long explanation, its Rust YAML, and its `bad` and `good` examples.

The YAML is the rule and the example files are its tests. One test runs every rule's YAML on its examples and checks that the flagged lines in `bad` are exactly the lines marked `// proctor: expect`, and that `good` gets nothing.

No `proctor check` command yet; that is the next ticket.

## Acceptance criteria

- [ ] `ast-grep-core`, `ast-grep-config` and `ast-grep-language` are pinned to one exact version; cargo-deny passes
- [ ] R1 in Rust catches an empty `Err` arm (`{}` or `()`), an empty `if let Err` body, an `Err` handler that only logs (`println!`, `eprintln!`, `log::…!`, `tracing::…!`), and `.ok();` on its own line; it leaves `let _ = …;` alone
- [ ] The example test passes for R1 in Rust
- [ ] The example test is shown failing when a pattern line is removed from R1's YAML (red proof in the report)
- [ ] The example test fails when a rule claims a language with no `bad` or `good` file
- [ ] A test fails when a rule folder has no registry entry, or a registry entry has no folder
- [ ] Each YAML is parsed once per run; a YAML that ast-grep can't parse fails the example test


The accepted design that this ticket names is the spec. If the design and the ticket disagree, or the design is wrong, stop and report: the coordinator changes the design first.
