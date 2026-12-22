# #95: Java draft 3: proctor packs counts Java

Issue: https://github.com/AlexanderNZ/proctor/issues/95

## Parent

#77

## What to build

Ticket 3 of `docs/design/java-draft.md` § The work. The `found` line of the `layers` block of `proctor packs` counts Java files, and its layer count includes the Java layers of the draft: `found: N Rust, TypeScript and Java files; a draft has N layers; …`.

## Acceptance criteria

- [ ] Test 7: `proctor packs` in a repository with Java files counts them, with the draft's number of layers.
- [ ] The existing `proctor packs` tests are updated only where the words change.
- [ ] The three gates pass.

## Blocked by

- #94

