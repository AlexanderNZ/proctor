# no-any-return-type (C12)

A function that is declared to return `any` turns off type checking in every caller.

## What it catches

In TypeScript and TSX: a function whose written return type is `any` or `Promise<any>`. The finding starts at the name of the function, so an `allow` goes on the line above the name. An arrow function has no name, so the finding starts at the function. A function expression starts at its `function` keyword, also when it has a name, as in `const f = function named(): any {}`.

These are findings:

- a function declaration, with or without `export`, `async` or type parameters: `function parse(text: string): any`, `async function load(): Promise<any>`;
- an overload signature and an ambient declaration: `function convert(value: string): any;`, `declare function legacy(): any;`;
- a method of a class or of an object literal, also a `static`, `private`, `#private` or computed one, a getter, and an overload signature of a method;
- a method signature in an interface or in a type literal, and an `abstract` method;
- an arrow function and a function expression: `const f = (): any => 1`, `const g = async (): Promise<any> => 2`.

These are not findings:

- `unknown` and `Promise<unknown>`;
- `any[]`, `Array<any>`, `Promise<any[]>`, `Record<string, any>`, `Map<string, any>` and `Promise<Record<string, any>>`: the `any` is a part of a type, not the whole type;
- `any | null`: a union is another type;
- a function type, such as `type Handler = () => any` or a parameter `cb: (x: string) => any`. The book calls `() => any` one of the more precise forms of `any`;
- a function with no written return type: the type checker infers it;
- an `any` that is not a return type: a parameter, a variable, a property, or a type argument such as `useState<any>(null)`.

The rule is for TypeScript and TSX only. The other languages that proctor reads are left out for these reasons:

- **Java** and **Rust** have no `any`, so the problem does not exist there.
- **C#** has the same problem in a method that returns `dynamic`. No source backs a rule there yet, so C# is a candidate for a later language edition.

## Why it matters

An `any` does not stay where it is written. A caller that gets an `any` can call it, index it and pass it on with no check, and each value that it flows into becomes `any` as well.

*Effective TypeScript* (Dan Vanderkam), Item 43: "Never return an `any` type from a function. This will silently lead to the loss of type safety for code that calls the function." The book adds: "An `any` return type is “contagious” in that it can spread throughout a codebase."

## False alarms and what to do

- **A `.d.ts` file that describes untyped JavaScript.** proctor reads `.d.ts` files as TypeScript. Answer: for a vendored or generated file, `check.exclude`; for a file that the repository writes, a precise type.
- **A function that must return `any` to fit a signature that someone else wrote**, such as a callback that a library types with an `any` return. Answer: `unknown`, where the library accepts it, or an `allow` that names the library.

## What it misses, by design

- **A function with no written return type that returns an `any` value.** Its return type is inferred, and only the type checker knows it.
- **A call signature and a constructor signature in an interface**, such as `(x: string): any`. The rule reads functions, methods and method signatures.

## Bad

```typescript
export function parse(text: string): any {
  return JSON.parse(text);
}

export const load = async (id: string): Promise<any> => fetch(id);
```

## Good

```typescript
export function parse(text: string): unknown {
  return JSON.parse(text);
}

export const load = async (id: string): Promise<Response> => fetch(id);
```

## The fix

Declare the precise type that the function returns. When the type is not known, write `unknown`: the caller must then narrow it before it uses it, and the type checker keeps its hold.
