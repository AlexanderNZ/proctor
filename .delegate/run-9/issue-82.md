# #82: Aliases 4: the draft drafts aliased TypeScript files

Issue: https://github.com/AlexanderNZ/proctor/issues/82

## What to build

Ticket 4 of `docs/design/ts-aliases.md` § The work, § The draft. `proctor layers draft` stops leaving out TypeScript under a `tsconfig` with `\"paths\"`: those files are drafted, and an aliased import is an arrow like any other. The review line `# review: <path> sets "paths", so … aren't in this draft` goes. A file under a `tsconfig` that § When proctor can't read it stops is still left out, with a new review line that names the file and the reason. Update the text of `docs/design/layers.md` § Bootstrapping a repository that this replaces.

## Acceptance criteria

- [ ] Test 6 of § How we'll know it works: the draft drafts aliased files, and its saved map passes `layers.md` test 2.
- [ ] Each new review line appears when its condition holds, with its exact words, and not otherwise.
- [ ] The three gates pass.

## Blocked by

- #81
