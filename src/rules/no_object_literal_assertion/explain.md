# no-object-literal-assertion (C13)

A type assertion on an object literal or an array literal stops the type checker from checking the literal.

## What it catches

In TypeScript and TSX: an object literal, or an array literal with at least one element, that `as` asserts to a type. In a `.ts` file, the angle-bracket form `<T>{ … }` is read too. TSX has no such form. The finding starts at the literal, so an `allow` goes on the line above the literal.

These are findings:

- an object literal: `{ id: 1 } as Order`, also over several lines, and with a spread, a method or a comment in it;
- an empty object literal: `{} as Order`. An empty object claims every field of the type;
- an array literal with an element: `["a", "b"] as Name[]`, `[...names] as Name[]`;
- a literal in parentheses, in one pair or in more: `({ id: 1 }) as Order`;
- the angle-bracket form in a `.ts` file: `<Order>{ id: 1 }`, `<Name[]>["a"]`;
- `as any`, because it switches off more checking, not less: `{ id: 1 } as any`;
- a type that holds `unknown` as a part, such as `as Wrapper<unknown>` or `as unknown[]`;
- the inner `as` of two assertions in a row, such as `{ id: 1 } as Order as Row`;
- a literal inside another literal that `as const` covers: the inner one is a finding of its own.

These are not findings:

- `{ … } as const` and `[ … ] as const`, also `<const>[ … ]`: a `const` assertion keeps the literal as it is, and the book calls it always OK;
- `{ … } as unknown` and `<unknown>{ … }`;
- an empty array: `[] as string[]`. It has no element to check;
- `const order: Order = { … }` and `{ … } satisfies Order`: these check the literal;
- a value that is not a literal: `JSON.parse(text) as Order`, `(x ?? {}) as Order`, `load({ id: 1 }) as Order`, `[{ id: 1 }][0] as Order`;
- a double assertion, `{ … } as unknown as Order`: its outer `as` has an assertion as its operand, not a literal;
- the words in a comment or a string, and the `as` of `import * as ns`.

The rule is for TypeScript and TSX only. The other languages that proctor reads are left out for this reason:

- **Java**, **C#** and **Rust** have no assertion that switches off the check of a literal, so the problem does not exist there.

## Why it matters

An annotation checks the literal against the type. An assertion checks much less, so a missing field or an extra one passes.

*Effective TypeScript* (Dan Vanderkam), Item 9: "Prefer type annotations (`: Type`) to type assertions (`as Type`)." Item 11: "Excess property checking does not happen when you use a type assertion."

The book allows one form: "While type assertions are best avoided (Item 9), a `const` assertion doesn’t compromise type safety and is always OK."

## Why it is on trial at report-only

In a real repository, most of what this rule finds is a partial object in a test: a mock or a fixture that is short on purpose, so that the test does not break when the type grows a field. That is correct code, and no rule that prints it as a failure would earn trust. So the recommended level of the rule is `report-only`: a person reads what it finds with `proctor check --include-report-only`. A repository that wants the rule to fail a build can raise it in `[rules]` and exclude its test files with `check.exclude`.

## False alarms and what to do

- **A partial object in a test.** Answer: `check.exclude` for the test files, or an `allow` on the line above the literal.
- **A literal whose keys the type cannot name**, such as a style with a CSS custom property: `{ "--tip-width": "2px" } as CSSProperties`. The assertion is needed there. Answer: an `allow` that says so.
- **An empty object as a seed**, as in `values.reduce((acc, value) => acc, {} as Record<string, number>)` or `useState({} as Filters)`. Answer: the type argument of the call, `reduce<Record<string, number>>(…, {})`, or an annotated variable.

## What it misses, by design

- **A double assertion**, `{ … } as unknown as Order`. It is no safer than `as any`, but its outer `as` has another assertion as its operand, not a literal. A rule for it would read test mocks.
- **A literal that a function call or a conditional hides**, such as `(flag ? { id: 1 } : { id: 2 }) as Order`.
- **An array literal that holds only a hole**, such as `[,] as T[]`.

## Bad

```typescript
export const order = { id: 1, total: 20 } as Order;

export const names = ["a", "b"] as Name[];
```

## Good

```typescript
export const order: Order = { id: 1, total: 20 };

export const names = ["a", "b"] satisfies Name[];
```

## The fix

Declare the type of the variable, or write `satisfies Order` after the literal. The type checker then compares the literal with the type, and a missing or an extra field is an error. When a test needs a partial object on purpose, keep the assertion and put an `allow` above it.
