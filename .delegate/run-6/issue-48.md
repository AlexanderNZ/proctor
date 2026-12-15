# #48: Layers 5: the Rust import reader

Issue: https://github.com/AlexanderNZ/proctor/issues/48

## What to build

The Rust reader that L1 and L2 use (`docs/design/layers.md` § What "depends on" means, the Rust row). A pure function: given a Rust file's path, its text and the list of files git would commit, it returns each import with the position of its path, and its target file or none. No rule uses it yet. It's proven by unit tests of the function, which the test bar allows for a pure function.

## Acceptance criteria

- [ ] It reads every path that starts with `crate::`, `super::`, `self::`, or the name of a module that the same file declares with `mod name;`, in a `use` line and anywhere else in the code. A `use` group (`use crate::{a, b::c}`) is one import for each path in it. A path in a visibility marker, `pub(in crate::a)`, isn't an import. A path inside a macro call isn't read.
- [ ] `crate` is the nearest `src/` folder above the file. A file with no `src/` above it, a file in `src/bin/`, and a file outside `src/` (`tests/`, `examples/`, `benches/`) have no targets.
- [ ] `super` and `self` are worked out from the file's own module plus any `mod name { … }` blocks around the path, so `use super::*` inside `mod tests { … }` is the file itself.
- [ ] The target is the file of the longest leading part that is a module: `src/a/b.rs` or `src/a/b/mod.rs`, else `src/a.rs` or `src/a/mod.rs`, else the crate's first file, `src/lib.rs`, or `src/main.rs` when there's no `lib.rs`. A module's first file beside its folder (`src/web.rs`) is a target.
- [ ] The position is that of the path, so in a multi-line `use` group it's the line of that path.
- [ ] A path that starts with a name from an earlier `use` has no target (missed by design).
- [ ] The cost grows with the size of the file: one pass over the tree.

## Blocked by

None (can start immediately).

