# #86: Java 2: a language on trial

Issue: https://github.com/AlexanderNZ/proctor/issues/86

## Parent

#75

## What to build

Ticket 2 of `docs/design/java-imports.md` § The work (§ The trial). The registry holds, for each rule, the edition at which each of its languages joined. The level of a finding, the trial note and the `here` line of `proctor packs` take the language into account:

- a finding at an import in a language that joined after the pack's `reviewed` is `report-only`, unless `[rules]` names the rule;
- the note lists `<slug> for <Language>` beside rules on trial, and `proctor packs` shows `<slug> (<Language>)`.

Proved one level down, with a unit-test registry that has a language edition, as packs.md ticket 1 proved the rule trial. No real rule gets a language edition in this ticket.

## Acceptance criteria

- [ ] With a test registry: below the language's edition the finding's level is `report-only`; at it, the rule's level; a `[rules]` line gives its own level.
- [ ] The note and the `here` line, word for word as § The trial shows them, from the test registry.
- [ ] Nothing changes for any real rule: the existing packs tests pass unchanged.
- [ ] The three gates pass.

## Blocked by

- #84 (the design text on `main`)

