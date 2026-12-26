// Code that C16 no-return-null-collection must flag. Each flagged line ends with the expect marker.
// The finding starts at `return`, or at the expression body of an arrow function, so the marker is
// on that line.
// This file is test data: it is not compiled.

// The types of the table, with `return null` and with `return undefined`.
export function anArray(): string[] { return null; } // proctor: expect
export function aReadonlyArray(): readonly string[] { return undefined; } // proctor: expect
export function anArrayType(): Array<string> { return null; } // proctor: expect
export function aReadonlyArrayType(): ReadonlyArray<string> { return null; } // proctor: expect
export function aSet(): Set<string> { return null; } // proctor: expect
export function aReadonlySet(): ReadonlySet<string> { return undefined; } // proctor: expect
export function aMap(): Map<string, number> { return null; } // proctor: expect
export function aReadonlyMap(): ReadonlyMap<string, number> { return undefined; } // proctor: expect
export function anArrayOfArrays(): string[][] { return null; } // proctor: expect

// A conditional with null or undefined as one of its branches.
export function aConditionWithNullLast(found: boolean, items: string[]): string[] {
  return found ? items : null; // proctor: expect
}

export function aConditionWithNullFirst(found: boolean, items: string[]): string[] {
  return found ? null : items; // proctor: expect
}

export function aConditionWithUndefined(found: boolean, items: string[]): string[] {
  return found ? items : undefined; // proctor: expect
}

// Each kind of function.
export const anArrowWithABlock = (): string[] => { return null; }; // proctor: expect
export const anArrowWithNull = (): string[] => null; // proctor: expect
export const anArrowWithUndefined = (): Set<string> => undefined; // proctor: expect
export const anArrowWithAConditional = (found: boolean, items: string[]): string[] => found ? items : null; // proctor: expect
export const aFunctionExpression = function (): Map<string, number> { return null; }; // proctor: expect
export const anAsyncArrow = async (): Promise<string[]> => null; // proctor: expect

export class Reader {
  names(): string[] { return null; } // proctor: expect
  static all(): Set<string> { return null; } // proctor: expect
  private cache(): Map<string, number> { return undefined; } // proctor: expect
  get rows(): readonly string[] { return null; } // proctor: expect
  async load(): Promise<string[]> { return null; } // proctor: expect
  static pick = (): string[] => null; // proctor: expect
}

export const reader = {
  names(): string[] { return null; }, // proctor: expect
  get rows(): Set<string> { return undefined; }, // proctor: expect
};

// The same type, inside a promise.
export function aPromiseOfArray(): Promise<string[]> { return null; } // proctor: expect
export function aPromiseOfSet(): Promise<Set<string>> { return null; } // proctor: expect
export function aPromiseOfReadonlyArray(): Promise<readonly string[]> { return null; } // proctor: expect
export function aPromiseOfMap(): Promise<Map<string, number>> { return null; } // proctor: expect
export async function anAsyncFunction(): Promise<Array<string>> { return null; } // proctor: expect

// A return that is deep inside the function, but not inside another function.
export function aReturnInsideBlocks(mode: number): string[] {
  if (mode > 0) {
    try {
      return null; // proctor: expect
    } finally {
      mode = 0;
    }
  }
  switch (mode) {
    case 0:
      return undefined; // proctor: expect
    default:
      break;
  }
  return [];
}

// A function inside a function is judged by its own type.
export function aNestedFunction(): number {
  function inner(): string[] { return null; } // proctor: expect
  return inner().length;
}

export function aFunctionThatReturnsAnArrow(): () => string[] {
  return () => null;
}

export class Outer {
  make() {
    return class Inner {
      names(): string[] { return null; } // proctor: expect
    };
  }
}
