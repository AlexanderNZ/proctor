// Code that C13 no-object-literal-assertion must flag. Each flagged line ends with the expect
// marker. The finding starts at the literal, so the marker is on the line where the literal
// starts. This file is test data: it is not compiled.

// An object literal asserted with `as`, on one line and on several.
export const order = { id: 1, total: 20 } as Order; // proctor: expect

export const wide = { // proctor: expect
  id: 1,
  lines: [],
} as Order;

// An empty object claims every field of the type.
export const empty = {} as Order; // proctor: expect

// An array literal with an element, with `as`.
export const names = ["a", "b"] as Name[]; // proctor: expect
export const rows = [{ id: 1 }, { id: 2 }] as Row[]; // proctor: expect
export const copy = [...names] as Name[]; // proctor: expect

// A literal in parentheses, in one pair or in more.
export const wrapped = ({ id: 1 }) as Order; // proctor: expect
export const deep = (({ id: 1 })) as Order; // proctor: expect
export const tuple = ([1, 2]) as Pair; // proctor: expect

// The angle-bracket form, which only a .ts file has.
export const angle = <Order>{ id: 1 }; // proctor: expect
export const angleList = <Name[]>["a"]; // proctor: expect
export const angleEmpty = <Order>{}; // proctor: expect

// `as any` switches off more checking, not less.
export const loose = { id: 1 } as any; // proctor: expect
export const looseList = [1] as any; // proctor: expect
export const looseAngle = <any>{ id: 1 }; // proctor: expect

// A spread is a literal too.
export const patched = { ...base, total: 5 } as Order; // proctor: expect

// A type that holds `unknown` or `const` as a part is still a type.
export const nested = { id: 1 } as Wrapper<unknown>; // proctor: expect
export const many = { id: 1 } as unknown[]; // proctor: expect

// A literal that is asserted more than once: the inner `as` has the literal as its operand.
export const twice = { id: 1 } as Order as Record<string, number>; // proctor: expect

// A literal inside another literal, in a call, a return and an arrow function.
export const style = { width: "1px", "--tip-width": "2px" } as CSSProperties; // proctor: expect
export const call = send({ id: 1 } as Order); // proctor: expect
export function make() {
  return { id: 1 } as Order; // proctor: expect
}
export const build = () => ({ id: 1 }) as Order; // proctor: expect
export const seed = values.reduce((acc, value) => acc, {} as Record<string, number>); // proctor: expect

// A literal inside a literal that `as const` covers is a literal of its own.
export const config = { limits: { max: 5 } as Limits, mode: "fast" } as const; // proctor: expect

// Two on one line.
export const pair = [{ a: 1 } as A, { b: 2 } as B]; // proctor: expect

// A comment inside the literal does not hide it.
export const noted = { /* note */ id: 1 } as Order; // proctor: expect
export const items = [ /* first */ 1] as Item[]; // proctor: expect

// A method or a function in the literal.
export const handler = { run() { return 1; } } as Handler; // proctor: expect
