# #136: test(X1, X2): kill the four missed mutants in no-deep-nesting and no-long-parameter-list

Issue: https://github.com/AlexanderNZ/proctor/issues/136

## What to build

`cargo mutants --in-diff` on PR #134 found four mutants that no test kills, in the two `complexity` rules. Kill each with a test of behaviour. If a mutant is equivalent (no input can tell the two versions apart), remove or simplify the code so the mutant no longer exists, and say in the commit why it was equivalent.

X2 `no-deep-nesting`, in `let_else_declaration` (the Rust `let … else` level):

- `replace || with && in let_else_declaration`, in the early return for a language that is not Rust or a node that is not a block. This looks equivalent: the parent check after it fails for those nodes anyway. If so, simplify.
- `replace && with || in let_else_declaration`, in the check that the parent is a `let_declaration` whose `alternative` is this block. With `||`, the value block of `let x = { ... };` counts as a `let … else` block. A test with deep nesting inside a `let` value block kills it.

X1 `no-long-parameter-list`:

- `replace && with || in not_counted`, in the Java check for an `@Override` annotation. With `||`, every annotated method is skipped. A test of a Java method with another annotation (for example `@Deprecated`) and too many parameters kills it.
- `replace match guard node.field("parameter").is_some() with false in parameters`, for a TypeScript arrow function with one bare parameter (`x => x`). One parameter can never be over the limit, so this may be equivalent. If no test can see it, simplify the arm.

## Acceptance criteria

- [ ] `scripts/mutants-in-diff` (or `cargo mutants --in-diff`) over the change gives no MISSED mutant in either rule.
- [ ] Each new test fails against the mutant it targets (red proof recorded in the commit or the report).
- [ ] Each simplification for an equivalent mutant keeps every existing test green and states the reason in its commit message.


## Run notes

- The run notes forbid `cargo mutants` and `scripts/mutants-in-diff` in this run. CI runs them on the pull request. Prove each new test here by hand: apply the mutant to the code, run the test, see it fail, and put the red output in your report. Then put the code back.
- For an equivalent mutant, the proof is the reasoning in the commit message, together with all existing tests green after the simplification.
