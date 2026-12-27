# no-object-wrapper-types (C11)

`String`, `Number`, `Boolean`, `Symbol` and `BigInt` written as a type are object types, not the primitive types that the code means.

## What it catches

In TypeScript and TSX: one of the five names, written where a type is used. The finding starts at the name.

These are findings:

- an annotation, a parameter, a return type or a class property: `let title: String`, `function f(n: Number): Boolean`;
- a type argument: `Array<String>`, `Promise<Number>`, `Map<string, Boolean>`;
- an array type or a tuple: `Number[]`, `[String, number]`;
- a union or an intersection: `String | null`;
- the right side of a type alias, and a member of an interface: `type Label = String`, `interface Order { id: String }`;
- an `as` target, an angle-bracket assertion and a type guard: `x as String`, `<Boolean>x`, `value is String`;
- a wrapper type that `globalThis` qualifies, such as `globalThis.String`: it names the global wrapper type itself;
- a type in a `declare global` block that uses a wrapper name, such as `shout(): String`;
- a use of a file's own type that is named like a wrapper (see "False alarms").

These are not findings:

- `String(x)`, `Number(x)`, `Boolean(x)`, `BigInt(x)`, `Symbol("tag")`, `new String(x)`, `String.raw`, `Number.parseFloat(x)` and `x instanceof String`: these are values, not types;
- the name of a declaration: `declare global { interface String { … } }`, and a file's own `class`, `abstract class`, `type` or `enum` with the name of a wrapper;
- `string`, `number`, `boolean`, `symbol` and `bigint`;
- the last part of a qualified name, such as `glyphs.Symbol` or `lib.String`: that is another type. The one exception is `globalThis`, as in the next list;
- a longer name such as `StringLike`, and the words in a comment, a string or a regular expression.

The rule is for TypeScript and TSX only. The other languages that proctor reads are left out for these reasons:

- **C#** and **Rust** have no wrapper types, so the problem does not exist there.
- **Java** boxed types are a different problem. Java converts `Integer` and `int` both ways, so the trap of a type that does not go where its primitive is wanted does not exist there.

## Why it matters

`String` is the type of a wrapper object, not of a text. A `string` goes where a `String` is wanted, but a `String` does not go where a `string` is wanted. A function that returns `String` hands its caller a type that most code cannot take.

*Effective TypeScript* (Dan Vanderkam), Item 10: "Avoid TypeScript object wrapper types. Use the primitive types instead: `string` instead of `String`, `number` instead of `Number`, `boolean` instead of `Boolean`, `symbol` instead of `Symbol`, and `bigint` instead of `BigInt`." The book adds: "So `string` is assignable to `String`, but `String` is not assignable to `string`."

## False alarms and what to do

- **A type of your own, or an imported one, that is named like a wrapper**, such as `import { Symbol } from "./glyphs"` and then `: Symbol`. The declaration is not a finding, but each use is. Answer: import the type under another name, as in `import { Symbol as Glyph }`.
- **A type parameter named like a wrapper**, such as `<Number>`. The rule reads the name as a use. Answer: rename the parameter, for example to `T`.

## What it misses, by design

- **`Object` and `{}` as types.** The book's advice against them is weaker ("`unknown` is generally preferable"), and both have uses.
- **A wrapper type written as the last part of a qualified name**, such as `lib.String`. The rule reads it as another type, except when `globalThis` is the whole qualifier. A longer qualifier, such as `globalThis.lib.String`, is another type too.

## Bad

```typescript
export function label(id: Number): String {
  return "order " + id;
}

export const flags: Array<Boolean> = [];
```

## Good

```typescript
export function label(id: number): string {
  return "order " + id;
}

export const flags: Array<boolean> = [];
```

## The fix

Write the lowercase type: `string`, `number`, `boolean`, `symbol` or `bigint`.

A global augmentation, `declare global { interface String { … } }`, is the one way to add a method to a built-in prototype, and its name must be `String`. The rule does not flag that name. It does flag a `String` that the members of the block use as a type, so write `string` there.
