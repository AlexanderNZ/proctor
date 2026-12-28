// Code that C11 no-object-wrapper-types must leave alone, in TSX. This file is test data: it is
// not compiled.

import { useState } from "react";

type Props = {
  title: string;
  count?: number;
  onToggle: (next: boolean) => void;
  tag: symbol;
  total: bigint;
};

export function Badge({ title, count, onToggle }: Props): JSX.Element {
  const [open, setOpen] = useState<boolean>(false);
  const label: string = title + String(count);
  const flag = Boolean(open);
  const size = Number(label.length);
  const boxed = new String(label);

  return (
    <button onClick={() => onToggle(!open)}>
      {label}
      {String(flag)}
      {size}
      {boxed.length}
    </button>
  );
}

export const Row = ({ id }: { id: number }) => <li>{String(id)}</li>;

export function Text(): string {
  return String.raw`text`;
}

export const identity = <T extends string,>(value: T): T => value;

// The name of a declaration is not a use of the type.
declare global {
  interface String {
    shout(): string;
  }
}

class Boolean {
  flag = true;
}

type Number2 = { value: number };

// A qualified name is a different type.
export const glyph: glyphs.Symbol = { glyph: "x" };

// The words in a comment or a string: String, Number, Boolean, Symbol, BigInt.
export const words = <p>a value of type String</p>;
