// Code that C12 no-any-return-type must flag, in TSX. Each flagged line ends with the expect
// marker. The finding starts at the name of the function, or at an arrow function that has no
// name. This file is test data: it is not compiled.

import { useState } from "react";

// A component that returns `any`: its callers get no check on what it renders.
export function Badge(props: { title: string }): any { // proctor: expect
  return <span>{props.title}</span>;
}

export const Label = (props: { title: string }): any => { // proctor: expect
  return <b>{props.title}</b>;
};

export const List = function (): any { // proctor: expect
  return <ul />;
};

export async function loadView(id: string): Promise<any> { // proctor: expect
  return fetch(id);
}

// A hook and a handler.
export function useCount(): any { // proctor: expect
  const [count] = useState(0);
  return count;
}

export const Panel = () => {
  const read = (): any => 1; // proctor: expect
  const onOpen = async (): Promise<any> => { // proctor: expect
    return read();
  };
  return <div onClick={onOpen}>{read()}</div>;
};

// A method of a class component.
export class View {
  render(): any { // proctor: expect
    return <div />;
  }

  load(): Promise<any> { // proctor: expect
    return Promise.resolve();
  }
}

export interface Renderer {
  render(): any; // proctor: expect
}
