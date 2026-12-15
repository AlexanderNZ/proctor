# #53: Layers 11: the Rust package-path reader

Issue: https://github.com/AlexanderNZ/proctor/issues/53

## What to build

The Rust reader that L3 uses (`docs/design/layers.md` § L3, the Rust row). A pure function: given a Rust file's text, it returns each package path and its position. It reuses the tree walk of Layers 5 where that fits. No rule uses it yet. It's proven by unit tests of the function.

## Acceptance criteria

- [ ] It reads every path in a `use` line; in the rest of the code, every path of two or more parts (`sqlx::query(..)`), which includes the path of an attribute (`#[tokio::main]`) and a macro's own path (`sqlx::query!(..)`); and the name in `extern crate x;`. A leading `::` is dropped.
- [ ] A path that starts with `crate`, `super` or `self`, or with a module the same file declares (`mod name;` or `mod name { … }`), isn't read.
- [ ] The arguments of an attribute (`#[derive(sqlx::FromRow)]`) and the body of a macro call aren't read. A bare name outside a `use` line (`let sqlx = 1;`) is never read.
- [ ] A unit test covers each form and each skip above.

## Blocked by

- #48

