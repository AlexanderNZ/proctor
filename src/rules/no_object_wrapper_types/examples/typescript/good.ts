// Code that C11 no-object-wrapper-types must leave alone. This file is test data: it is not
// compiled.

import { Symbol as Glyph } from "./glyphs";

// The lowercase primitive types.
export const title: string = "orders";
export const count: number = 3;
export const ready: boolean = true;
export const tag: symbol = Symbol("tag");
export const big: bigint = 10n;

export function parameters(first: string, second?: number, ...rest: boolean[]): symbol {
  return Symbol(first + second + rest.length);
}

export type Label = string | null;
export type Fields = { [name: string]: bigint };

export interface Order {
  id: string;
  quantity?: number;
  describe(): string;
}

// A call of the wrapper function is a value, not a type.
export const asText = (value: unknown) => String(value);
export const asNumber = (value: unknown) => Number(value);
export const asFlag = (value: unknown) => Boolean(value);
export const asBig = (value: number) => BigInt(value);
export const unique = () => Symbol("unique");

// A call as the value of a property, with the colon before it.
export function describe(index: number) {
  return { id: String(index), size: Number(index), live: Boolean(index) };
}

// `new` with a wrapper is a value too. The rule reads types.
export const boxed = new Number(3);
export const boxedText = new String("orders");
export const boxedFlag = new Boolean(false);

// Members of the wrapper objects, used as values.
export const raw = String.raw`orders\n`;
export const parsed = Number.parseFloat("1.5");
export const finite = Number.isFinite(3);
export const maximum = Number.MAX_SAFE_INTEGER;
export const symbolFor = Symbol.for("tag");
export const iterator = Symbol.iterator;
export const big64 = BigInt.asUintN(64, 1n);
export const code = String.fromCharCode(65);

// A test of the type of a value at run time.
export function isWrapper(value: unknown): boolean {
  return value instanceof String || value instanceof Number || value instanceof Boolean;
}

export const kind: typeof String = String;

// The name of a declaration is not a use of the type. A global augmentation of a built-in type
// must be named like it.
declare global {
  interface String {
    shout(): string;
  }

  interface Number {
    double(): number;
  }

  interface Boolean {
    toggle(): boolean;
  }

  interface Symbol {
    describeIt(): string;
  }

  interface BigInt {
    half(): bigint;
  }
}

// A class, an abstract class, a type alias and an enum that a file declares for itself.
export class Number2 {}
class Boolean {
  flag = true;
}
abstract class BigInt {}
type Symbol = { glyph: string };
export enum String2 {
  A,
}

// A type from another file, imported under another name.
export const glyph: Glyph = { glyph: "x" } as Glyph;

// A name that is not a wrapper, and a name that holds one as a part.
export const formatter: Intl.NumberFormat = new Intl.NumberFormat("en");
export const text: StringLike = "orders";
export const flags: BooleanFlags = { on: true };
export const wide: NumberOrString = 3;
export type Strings = Array<string>;

// A qualified name is a different type, whatever its last part is called. The one exception is
// `globalThis`, and `bad.ts` shows it.
export const own: glyphs.Symbol = { glyph: "x" };
export const row: table.String = table.empty;

// The words in a comment or a string: String, Number, Boolean, Symbol, BigInt.
export const words = "a value of type String";
export const regex = /: Number/;
export const template = `type ${"Boolean"}`;
