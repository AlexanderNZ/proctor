// Code that C17 no-float-literal-equality must not flag. This file is test data: it is not
// compiled.

export function Zero({ scale }: { scale: number }) {
  return <div>{scale === 0.0 ? 'none' : 'some'}</div>;
}

export function WholeNumber({ count }: { count: number }) {
  return <div>{count === 3 ? 'three' : 'other'}</div>;
}

export function Hex({ count }: { count: number }) {
  return <div>{count === 0xE ? 'fourteen' : 'other'}</div>;
}

export function Range({ scale }: { scale: number }) {
  return <div>{scale < 0.5 ? 'small' : 'large'}</div>;
}

export function TwoVariables({ a, b }: { a: number; b: number }) {
  return <div>{a === b ? 'same' : 'different'}</div>;
}

export function ALiteralAsAnAttribute() {
  return <Chart ratio={0.5} />;
}

export function ALiteralInAString({ label }: { label: string }) {
  return <div title="scale === 0.5">{label}</div>;
}

export function ALiteralInAComment({ scale }: { scale: number }) {
  // scale === 0.5 would be wrong here
  return <div>{scale > 0.5 ? 'large' : 'small'}</div>;
}

export function ANamedConstant({ scale }: { scale: number }) {
  return <div>{scale === DEFAULT_SCALE ? 'default' : 'custom'}</div>;
}
