// Code that C13 no-object-literal-assertion must leave alone. This file is test data: it is not
// compiled.

// `as const` keeps the literal as it is, and `as unknown` checks nothing on purpose.
export const modes = { fast: 1, slow: 2 } as const;
export const names = ["a", "b"] as const;
export const wrapped = ({ id: 1 }) as const;
export const angleConst = <const>["a", "b"];
export const hidden = { id: 1 } as unknown;
export const hiddenList = [1, 2] as unknown;
export const angleUnknown = <unknown>{ id: 1 };

// An empty array has no element to check.
export const none = [] as string[];
export const noneWrapped = ([]) as string[];
export const noneAngle = <string[]>[];
export const noneNoted = [/* nothing */] as string[];

// An annotation, and `satisfies`, check the literal against the type.
export const order: Order = { id: 1, total: 20 };
export const checked = { id: 1, total: 20 } satisfies Order;
export const checkedList = ["a", "b"] satisfies string[];
export const checkedThenAsserted = ({ id: 1 } satisfies Order) as Order;

// A value that is not a literal.
export const parsed = JSON.parse(text) as Order;
export const fallback = (cached ?? {}) as Order;
export const picked = (flag ? { id: 1 } : { id: 2 }) as Order;
export const made = new Order({ id: 1 }) as Order;
export const called = load({ id: 1 }) as Order;
export const first = [{ id: 1 }][0] as Order;
export const field = { id: 1 }.id as number;
export const length = [1, 2].length as Size;
export const plain = value as Order;

// A double assertion has an assertion as its operand, not a literal.
export const doubled = { id: 1 } as unknown as Order;
export const doubledList = [1, 2] as unknown as Order[];

// A literal that is an operand of nothing, or that holds an assertion.
export const holder = { id: value as number, rows: [row as Row] };
export const typeOnly = null as Order | null;
export type Shape = { id: number };
export type Tuple = [string, number];

// An `as` that is not an assertion.
import * as path from "node:path";
export { order as renamed };

// The words in a comment or a string.
// const a = { id: 1 } as Order;
export const text = "const a = { id: 1 } as Order";
export const template = `const a = ${"[1] as T[]"}`;
