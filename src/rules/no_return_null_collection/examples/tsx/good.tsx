// Code that C16 no-return-null-collection must not flag in a TSX file: the near misses. The file
// holds no marker, so a finding anywhere is a failure.
// This file is test data: it is not compiled.

import * as React from "react";

// A component that returns JSX or null: its type is not a collection.
export function Banner(props: { text: string | null }): JSX.Element | null {
  if (props.text === null) {
    return null;
  }
  return <div>{props.text}</div>;
}

export const Empty = (): React.ReactNode => null;

// A declared "none".
export function rowsOrNone(page: Page | null): Row[] | null {
  return null;
}

export const toListOrNone = <T,>(item: T | undefined): T[] | undefined => undefined;

export function usePromiseOrNone(): Promise<Map<string, number> | null> {
  return null;
}

// A function with no written return type, and a type that is not in the table.
export function noType() {
  return null;
}

export const arrowWithNoType = <T,>(item: T) => null;
export function aRecord(): Record<string, number> { return null; }
export function anIterable(): Iterable<string> { return null; }

// An empty collection.
export function rows(page: Page): Row[] {
  const view = <div>{page.title}</div>;
  return [];
}

// An arrow function with no declared type, inside a function that returns a collection.
export function renderers(): Array<() => JSX.Element> {
  const none = () => null;
  const empty = () => { return null; };
  return [];
}

export class Table extends React.Component {
  title(): string | null { return null; }
  render() {
    return null;
  }
}
