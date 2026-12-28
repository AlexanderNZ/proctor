// Code that C11 no-object-wrapper-types must flag. Each flagged line ends with the expect marker,
// and holds one wrapper type. The finding starts at the name of the type. This file is test data:
// it is not compiled.

// An annotation, of each of the five names.
export const title: String = "orders"; // proctor: expect
export const count: Number = 3; // proctor: expect
export const ready: Boolean = true; // proctor: expect
export const tag: Symbol = Symbol("tag"); // proctor: expect
export const big: BigInt = 10n; // proctor: expect

// A parameter, an optional parameter, a rest parameter and a default value.
export function parameters(
  first: String, // proctor: expect
  second?: Number, // proctor: expect
  ...rest: Boolean[] // proctor: expect
): void {}

export function withDefault(limit: Number = 10): void {} // proctor: expect

// A return type.
export function returnsString(): String { // proctor: expect
  return "orders";
}

export async function returnsPromise(): Promise<Number> { // proctor: expect
  return 3;
}

export const arrow = (): Boolean => true; // proctor: expect

export class Reader {
  // A class property, a method return type and a constructor parameter.
  name: String = ""; // proctor: expect
  private offset: Number = 0; // proctor: expect
  static readonly empty: BigInt = 0n; // proctor: expect

  constructor(private path: String) {} // proctor: expect

  read(): String { // proctor: expect
    return this.name;
  }

  get length(): Number { // proctor: expect
    return this.offset;
  }
}

// A type argument.
export const names: Array<String> = []; // proctor: expect
export const lookup: Map<String, number> = new Map(); // proctor: expect
export const pending: Promise<Boolean> = Promise.resolve(true); // proctor: expect
export const called = identity<Symbol>(Symbol("tag")); // proctor: expect

// An array type, a tuple and a readonly array.
export const values: Number[] = []; // proctor: expect
export const matrix: Boolean[][] = []; // proctor: expect
export const pair: [String, number] = ["a", 1]; // proctor: expect
export const frozen: readonly BigInt[] = []; // proctor: expect

// A union, an intersection and an optional type.
export const maybe: String | null = null; // proctor: expect
export const either: number | Number = 1; // proctor: expect
export const both: Boolean & { flag: true } = { flag: true } as never; // proctor: expect

// The right side of a type alias.
export type Label = String; // proctor: expect
export type Amount = Number; // proctor: expect
export type Switch = Boolean; // proctor: expect
export type Key = Symbol; // proctor: expect
export type Large = BigInt; // proctor: expect
export type Fields = { [name: string]: Number }; // proctor: expect
export type Lazy = () => String; // proctor: expect
export type Pick<T> = T extends String ? T : never; // proctor: expect
export type Mapped = { [K in "a" | "b"]: Boolean }; // proctor: expect

// A member of an interface, a method signature and an index signature.
export interface Order {
  id: String; // proctor: expect
  quantity?: Number; // proctor: expect
  readonly paid: Boolean; // proctor: expect
  [index: number]: String; // proctor: expect
  describe(): String; // proctor: expect
  scale(factor: Number): void; // proctor: expect
}

// The name of a type that extends or implements a wrapper type is a use.
export interface Named extends String {} // proctor: expect
export class Text implements String {} // proctor: expect

// A type assertion, with `as` and with angle brackets.
export const forced = input as String; // proctor: expect
export const forcedTwice = (input as unknown) as Number; // proctor: expect
export const angled = <Boolean>input; // proctor: expect

// A function type and a generic constraint.
export function constrained<T extends String>(value: T): T { // proctor: expect
  return value;
}

export const callback: (name: String) => void = () => {}; // proctor: expect

// A type guard, and a declaration that merges into a built-in type but uses a wrapper type.
export function isText(value: unknown): value is String { // proctor: expect
  return typeof value === "string";
}

declare global {
  interface String {
    shout(): String; // proctor: expect
  }
}

// A type inside a function body, and a catch variable.
export function local(): void {
  const inner: Number = 1; // proctor: expect
  let items: Array<Symbol>; // proctor: expect
  try {
    run();
  } catch (error: unknown) {
    const text = error as String; // proctor: expect
    report(text);
  }
}

// A type that a file declares for itself, named like a wrapper, is flagged at each use.
interface Symbol {
  glyph: string;
}

export const own: Symbol = { glyph: "x" }; // proctor: expect

// `globalThis` is the global scope, so `globalThis.String` is the wrapper type itself.
export const global: globalThis.String = "x"; // proctor: expect
