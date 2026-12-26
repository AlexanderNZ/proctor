// Code that C12 no-any-return-type must leave alone, in TSX. This file is test data: it is not
// compiled.

import { useState } from "react";

export function Badge(props: { title: string }): JSX.Element {
  return <span>{props.title}</span>;
}

export const Label = (props: { title: string }) => {
  return <b>{props.title}</b>;
};

export const List = function (): JSX.Element {
  return <ul />;
};

export async function loadView(id: string): Promise<unknown> {
  return fetch(id);
}

export function useCount(): number {
  const [count] = useState<number>(0);
  return count;
}

// An `any` that is not a return type.
export function Item(props: { payload: any; items: any[]; later: Promise<any> }): JSX.Element {
  return <li>{String(props.payload)}</li>;
}

export const [first] = useState<any>(null);

export type Render = () => any;
export type Renderer = { render: (props: unknown) => any };

export function Host(props: { render: () => any; onLoad: () => Promise<any> }): JSX.Element {
  return <div>{props.render()}</div>;
}

export class View {
  render(): JSX.Element {
    return <div />;
  }

  rows(): any[] {
    return [];
  }
}
