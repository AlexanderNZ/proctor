// Code that C13 no-object-literal-assertion must flag. Each flagged line ends with the expect
// marker. The finding starts at the literal. This file is test data: it is not compiled. TSX has
// no angle-bracket assertion, so only `as` is here.

export const order = { id: 1, total: 20 } as Order; // proctor: expect

export const empty = {} as Order; // proctor: expect

export const names = ["a", "b"] as Name[]; // proctor: expect

export const wrapped = ({ id: 1 }) as Order; // proctor: expect

export const loose = { id: 1 } as any; // proctor: expect

export const nested = { id: 1 } as Wrapper<unknown>; // proctor: expect

// A literal in JSX: a style with a custom property.
export function Tip() {
  return <div style={{ "--tip-width": "2px" } as CSSProperties}>tip</div>; // proctor: expect
}

export function List() {
  return <Rows rows={[{ id: 1 }] as Row[]} />; // proctor: expect
}

export const make = () => ({ id: 1 }) as Order; // proctor: expect
export const generic = <T,>(value: T) => ({ value }) as Box<T>; // proctor: expect

export const wide = { // proctor: expect
  id: 1,
} as Order;
