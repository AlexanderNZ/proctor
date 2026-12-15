# #51: Layers 2: the layer map is checked against the repository's files

Issue: https://github.com/AlexanderNZ/proctor/issues/51

## What to build

The second slice of ticket 1 in `docs/design/layers.md` § The work: the rows of "The map itself" that need the list of files git would commit. `proctor check` keeps that list, not only the files it parses, and stops with exit code 2 on each row.

## Acceptance criteria

- [ ] A `paths` glob that matches no source file exits 2. A **source file** here is a file git would commit in a language proctor supports, or in JavaScript, whether or not `check.exclude` skips it. A layer of only Markdown fails. A layer for a folder that `check.exclude` skips passes.
- [ ] An `except` glob that takes no file git would commit out of its layer exits 2.
- [ ] A file that falls in two layers exits 2, and the message names the first such file and both layers. This counts every file git would commit, checked or not: a Markdown file in two layers fails.
- [ ] A Rust file `x.rs` beside a folder `x/` that holds a file in a layer, where `x.rs` is in no layer, exits 2 and names the file. proctor doesn't add the file to the layer by itself.
- [ ] Each message names the file and the key, and none tells the reader to switch a rule off.

## Blocked by

- #46

