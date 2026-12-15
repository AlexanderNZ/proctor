# #46: Layers 1: the layer map is read and checked as configuration

Issue: https://github.com/AlexanderNZ/proctor/issues/46

## What to build

The first slice of ticket 1 in `docs/design/layers.md` § The work. A repository's `.proctor/config.toml` can hold a `[layers]` table. The hooks accept it and never look inside it. `proctor check` reads it whenever it exists, whether or not a rule uses it yet, and stops with exit code 2 on each row of "The map itself" that needs no list of files. The rows that need the files are Layers 2. No rule reads the map yet.

`banned-packages` is still an unknown key in a layer here: Layers 12 adds it with L3.

## Acceptance criteria

- [ ] `[layers]` is in the one list of permitted top-level keys. The error for an unknown top-level key now reads "the `[rules]`, `[check]`, `[packs]` and `[layers]` tables", in `proctor check` and in a hook's refusal, and the two existing tests that assert those words change with it.
- [ ] Each of these exits 2 with a message that names the file and the key: a glob that isn't valid, is absolute, holds `..`, or is empty; a layer with no `paths`; a layer named `any`; a layer name with a character other than ASCII letters, digits, `-` and `_`; a `may-import` entry that names no layer; a missing `may-import`; an unknown key in `[layers.<name>]`.
- [ ] `may-import` takes a list of layer names or the word `"any"`, and `except` is optional, with the glob rules of `check.exclude`.
- [ ] No message tells the reader to switch a rule off.
- [ ] Test 6 of "The pack's own behaviour": with `[layers]` in the file, a hook call still reads its gates, and a broken layer map doesn't break a gate.

## Blocked by

None (can start immediately).

