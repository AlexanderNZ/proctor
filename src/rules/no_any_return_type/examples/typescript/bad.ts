// Code that C12 no-any-return-type must flag. Each flagged line ends with the expect marker. The
// finding starts at the name of the function, or at an arrow function or a function expression
// that has no name. This file is test data: it is not compiled.

// A function declaration, with and without export, async and a generic type.
export function parse(text: string): any { // proctor: expect
  return JSON.parse(text);
}

function internal(): any { // proctor: expect
  return null;
}

export async function load(id: string): Promise<any> { // proctor: expect
  return fetch(id);
}

export function generic<T>(value: T): any { // proctor: expect
  return value;
}

export default function (): any { // proctor: expect
  return 1;
}

// An overload signature, and an ambient declaration.
export function convert(value: string): any; // proctor: expect
export function convert(value: number): any; // proctor: expect
export function convert(value: unknown): unknown {
  return value;
}

declare function legacy(name: string): any; // proctor: expect

// A method of a class, of every kind.
export class Store {
  read(key: string): any { // proctor: expect
    return key;
  }

  public static create(): any { // proctor: expect
    return new Store();
  }

  private async fetchAll(): Promise<any> { // proctor: expect
    return [];
  }

  #hidden(): any { // proctor: expect
    return null;
  }

  "quoted name"(): any { // proctor: expect
    return null;
  }

  [Symbol.iterator](): any { // proctor: expect
    return null;
  }

  @memoize()
  decorated(): any { // proctor: expect
    return null;
  }

  // An overload signature of a method.
  find(key: string): any; // proctor: expect
  find(key: number): any; // proctor: expect
  find(key: unknown): unknown {
    return key;
  }
}

export abstract class Source {
  abstract next(): any; // proctor: expect
  abstract nextLater(): Promise<any>; // proctor: expect
}

// A method signature in an interface and in a type literal.
export interface Reader {
  read(): any; // proctor: expect
  readLater(): Promise<any>; // proctor: expect
  readonly name: string;
}

export type Writer = {
  write(text: string): any; // proctor: expect
};

// A method of an object literal.
export const registry = {
  lookup(name: string): any { // proctor: expect
    return name;
  },
  async lookupLater(name: string): Promise<any> { // proctor: expect
    return name;
  },
};

// An arrow function and a function expression.
export const first = (): any => 1; // proctor: expect
export const second = async (): Promise<any> => 2; // proctor: expect
export const third = <T,>(value: T): any => value; // proctor: expect
export const fourth = function (): any { // proctor: expect
  return 4;
};
export const fifth = async function (): Promise<any> { // proctor: expect
  return 5;
};

// A function in a call.
export const mapped = [1, 2].map((value): any => value); // proctor: expect

// An arrow function over several lines: the finding starts at its first line.
export const wide = ( // proctor: expect
  first: string,
  second: number,
): any => first + second;

// A namespace and a function that is declared in it.
export namespace Tools {
  export function build(): any { // proctor: expect
    return null;
  }
}

// A getter is a method.
export class Sized {
  get size(): any { // proctor: expect
    return 1;
  }
}
