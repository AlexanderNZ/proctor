// Code that C16 no-return-null-collection must flag in a TSX file. Each flagged line ends with the
// expect marker. The finding starts at `return`, or at the expression body of an arrow function,
// so the marker is on that line.
// This file is test data: it is not compiled.

import * as React from "react";

// A function that has JSX beside it.
export function rowsOf(page: Page): Row[] {
  const view = <div>{page.title}</div>;
  return null; // proctor: expect
}

// A generic arrow function, which only the TSX grammar writes with a comma.
export const toList = <T,>(item: T): T[] => null; // proctor: expect
export const toSet = <T,>(item: T): Set<T> => { return undefined; }; // proctor: expect

// A hook that returns a collection.
export function useNames(ready: boolean): string[] {
  const [names] = React.useState<string[]>([]);
  if (!ready) {
    return null; // proctor: expect
  }
  return names;
}

export function usePromise(): Promise<Map<string, number>> {
  return null; // proctor: expect
}

// A conditional, in each order.
export function pick(found: boolean, items: string[]): string[] {
  return found ? items : null; // proctor: expect
}

export function pickFirst(found: boolean, items: readonly string[]): readonly string[] {
  return found ? undefined : items; // proctor: expect
}

// A method of a class component.
export class Table extends React.Component {
  columns(): string[] { return null; } // proctor: expect
  render() {
    return <table />;
  }
}

// A function that returns JSX inside a function that returns a collection is judged by its own
// type: the arrow function has none, so it is not judged, and the outer function is.
export function renderers(): Array<() => JSX.Element> {
  const one = () => <span />;
  return null; // proctor: expect
}
