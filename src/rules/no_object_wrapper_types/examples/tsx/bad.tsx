// Code that C11 no-object-wrapper-types must flag, in TSX. Each flagged line ends with the expect
// marker, and holds one wrapper type. The finding starts at the name of the type. This file is
// test data: it is not compiled.

import { useState } from "react";

type Props = {
  title: String; // proctor: expect
  count?: Number; // proctor: expect
  onToggle: (next: Boolean) => void; // proctor: expect
  tag: Symbol; // proctor: expect
  total: BigInt; // proctor: expect
};

export function Badge({ title, count, onToggle }: Props): JSX.Element {
  const [open, setOpen] = useState<Boolean>(false); // proctor: expect
  const label: String = title + String(count); // proctor: expect
  const labels: Array<String> = [label]; // proctor: expect
  const sizes: Number[] = []; // proctor: expect

  return (
    <button onClick={() => onToggle(!open)}>
      {label}
      {labels.length}
      {sizes.length}
    </button>
  );
}

export const Row = ({ id }: { id: Number }) => <li>{id}</li>; // proctor: expect

export function Text(): String { // proctor: expect
  return "text";
}

export const Named = (props: { name: string | String }) => <p>{props.name}</p>; // proctor: expect

export const identity = <T extends String,>(value: T): T => value; // proctor: expect

export const forced = (input: unknown) => input as String; // proctor: expect

export type Label = String; // proctor: expect

export interface Order {
  id: String; // proctor: expect
  describe(): Number; // proctor: expect
}

declare global {
  interface String {
    shout(): String; // proctor: expect
  }
}
