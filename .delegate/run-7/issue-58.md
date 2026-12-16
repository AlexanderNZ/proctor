# #58: Layers 13: proctor layers draft, the core

Issue: https://github.com/AlexanderNZ/proctor/issues/58

## What to build

The first part of ticket 5 in `docs/design/layers.md` § The work, and § Bootstrapping a repository. `proctor layers draft` prints a first `[layers]` table on stdout: one layer for each folder of Rust and TypeScript source, and in each `may-import` exactly the imports that exist today (the readers of Layers 5 and 6). It reads and never writes a file. It works before a repository has a `.proctor/` folder. It gives the same bytes for the same repository. All it takes from the configuration is `check.exclude`.

The parts of this ticket: source roots, folder layers with a Rust module's first file, the `root` layer, the names (labels, `-2`, `any-folder`, characters a name can't hold), the order and bytes of the output, the three fixed lines, and the review lines for files directly in a root, for "nothing to draft" and for "one layer only". Nested roots, TypeScript under a `tsconfig` with `"paths"` and the Java and C# line are Layers 14. The marks are Layers 15.

## Acceptance criteria

- [ ] Test 1 of § How we'll know it works: two runs print the same bytes and create or change no file, and a repository with no `.proctor/` still has none. Outside a git repository, and with a `.proctor/config.toml` that isn't valid TOML or has a bad `check.exclude`, it exits 2 with the error `proctor check` gives. A wrong `[layers]` table doesn't stop it.
- [ ] Tests 3, 4 and 5. The snapshot of test 4 holds no marks yet.
- [ ] Test 6, without the L2 half of "test 2": a tree laid out as proctor is gives the four layers of the worked case, none named `src`.
- [ ] Test 7, without the nested-root case: labelled names, `root-2`, `any-folder`, and a top-level TypeScript file beside `packages/orders/src/` giving a `root` layer with `paths = ["*"]` and no layer named `packages`.
- [ ] Test 8 for the lines this ticket owns, with their singular forms. One folder, and no folder, each give one layer, and each exits 0.
- [ ] `proctor --help` lists the command, and the generated CLI reference changes with it.

## Blocked by

- #54

