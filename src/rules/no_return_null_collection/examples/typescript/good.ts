// Code that C16 no-return-null-collection must not flag: the near misses of each form. The file
// holds no marker, so a finding anywhere is a failure.
// This file is test data: it is not compiled.

// A declared "none": the type says the caller must check.
export function nullableArray(): string[] | null { return null; }
export function undefinedArray(): string[] | undefined { return undefined; }
export function nullableReadonlyArray(): readonly string[] | null { return null; }
export function nullableSet(): Set<string> | null { return null; }
export function nullableMap(): Map<string, number> | undefined { return undefined; }
export const nullableArrow = (): string[] | null => null;
export function promiseOfNullableArray(): Promise<string[] | null> { return null; }
export async function asyncPromiseOfNullableSet(): Promise<Set<string> | undefined> { return undefined; }
export function nullablePromise(): Promise<string[]> | null { return null; }

// A function with no written return type: the type checker infers it, and V1 reads only a written type.
export function noAnnotation() { return null; }
export const arrowWithNoAnnotation = () => null;
export const arrowWithABlockAndNoAnnotation = () => { return undefined; };

// A return type that is not in the table, or that only starts like one that is.
export function aString(): string | null { return null; }
export function anOrder(): Order { return null; }
export function aRecord(): Record<string, number> { return null; }
export function anIterable(): Iterable<string> { return null; }
export function anArrayLike(): ArrayLike<string> { return null; }
export function anObservable(): Observable<string[]> { return null; }
export function aSetOfItsOwn(): MySet<string> { return null; }
export function aPromiseOfString(): Promise<string> { return null; }
export function aPromiseOfVoid(): Promise<void> { return null; }
export function aTuple(): [string, number] { return null; }
export function aFoo(): Foo<string[]> { return null; }

// A function that returns an empty collection, or throws.
export function empty(): string[] { return []; }
export function aFreshSet(): Set<string> { return new Set(); }
export function aFreshMap(): Map<string, number> { return new Map(); }
export function throwing(): string[] { throw new Error("none"); }
export function aConditionWithNoNull(found: boolean, items: string[]): string[] {
  return found ? items : [];
}
export async function anEmptyPromise(): Promise<string[]> { return []; }

// A return that is not a null: a variable that was null, which V1 misses by design, and a bare
// return, and `void 0`.
export function throughAVariable(found: boolean): string[] {
  let result: string[] = null;
  if (found) {
    result = [];
  }
  return result;
}

export function returnsNothing(): void { return; }
export function aVoidZero(): string[] { return void 0; }

// A null that an arrow function or a function expression with no declared type returns, inside a
// function that returns a collection: the return belongs to that function, not to the outer one.
export function aLambdaInside(): string[] {
  const none = () => { return null; };
  const alsoNone = function () { return undefined; };
  return [];
}

// A function inside a function is judged by its own type.
export function aNestedFunction(): string[] {
  function inner(): number | null { return null; }
  const arrow = (): string | null => null;
  return [];
}

// A generator inside a function has no collection type, and returns its own value.
export function aGeneratorInside(): string[] {
  function* inner() { return null; }
  const other = function* () { return undefined; };
  return [];
}

export class Holder {
  names(): string[] {
    const make = class Local {
      find(): Order | null { return null; }
    };
    return [];
  }

  find(): Order | null { return null; }
  get owner(): Order | null { return null; }
  static none = (): string | null => null;
}

// An overload and a declaration have no body.
export function overloaded(a: string): string[];
export function overloaded(a: number): string[];
export function overloaded(a: unknown): string[] { return []; }
declare function external(): string[];

// A comment or a string that holds the words of the rule gives no finding:
// function notReally(): string[] { return null; }
const text = "function notReally(): string[] { return null; }";
