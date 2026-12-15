# #50: Layers 10: the Java and C# package-name reader

Issue: https://github.com/AlexanderNZ/proctor/issues/50

## What to build

The Java and C# reader that L3 uses (`docs/design/layers.md` § L3, the Java and C# rows). A pure function: given a Java or C# file's text, it returns the name each import or `using` is written with, and its position. No rule uses it yet. It's proven by unit tests of the function.

## Acceptance criteria

- [ ] Java: the name in `import` and `import static`, with or without `.*`.
- [ ] C#: the name in `using N;`, `using static N.Type;`, `using Alias = N.Type;`, and each of them with `global`.
- [ ] The position is the start of the name. The same words in a comment or a string aren't read.
- [ ] A name written in full with no import (`@jakarta.persistence.Entity`) isn't read (missed by design).

## Blocked by

None (can start immediately).

