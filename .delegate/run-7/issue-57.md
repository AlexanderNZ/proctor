# #57: Layers 12: L3 no-banned-package-import, in four languages

Issue: https://github.com/AlexanderNZ/proctor/issues/57

## What to build

Ticket 4 in `docs/design/layers.md` § The work. The optional `banned-packages` key of a layer, and L3 `no-banned-package-import`, `layers` edition 3, recommended level `required`, in Rust, Java, TypeScript and C# (§ L3). L3 flags an import in a checked file of a layer whose name an entry bans. An entry bans its own name and everything under it: `x.` in Java and C#, `x/` in TypeScript, `x::` in Rust. There are no wildcards. When two entries ban one import, the message names the longer. The finding starts at the name. It reads the names that Layers 6, 10 and 11 return: in TypeScript, only strings that aren't relative.

It's the first rule whose design gives it a "waiting" line, so it builds the line (packs.md).

## Acceptance criteria

- [ ] The two rows of "A rule that would see nothing" exit 2 when L3 runs: no layer has a `banned-packages` list, and an entry matches no import in any checked file of the repository, in a layer or not.
- [ ] Test 3 of "The pack's own behaviour": with `layers` reviewed at 2 and no `banned-packages` anywhere, L3 doesn't run, the run isn't an error, and stderr says `proctor: layers: no-banned-package-import is on trial and isn't running yet; it needs banned-packages in at least one layer`. Test 5 for that line: it isn't printed with `--format agent`.
- [ ] Example repositories in all four languages hold the marked lines and the near misses that § How boundary rules are tested lists for L3, including `org.springframeworkx.Foo` against `org.springframework`. The example test passes.
- [ ] Words and agent words from § L3. Each format's snapshot of one L3 finding, and a row in the § Speed table.

## Blocked by

- #49
- #56
- #50
- #53

