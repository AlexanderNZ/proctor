// Code that C17 no-float-literal-equality must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

export function Zoom({ scale }: { scale: number }) {
  const isDefault = scale === 1.0; // proctor: expect
  return <div className={isDefault ? 'zoom-default' : 'zoom'}>{scale}</div>;
}

export function Speed({ rate }: { rate: number }) {
  return <p>{rate !== 1.5 ? 'changed' : 'normal'}</p>; // proctor: expect
}

export function InAnAttribute({ ratio }: { ratio: number }) {
  return <Chart active={ratio == 0.5} />; // proctor: expect
}

export function InAHandler({ scale }: { scale: number }) {
  return <button onClick={() => scale === -0.5}>reset</button>; // proctor: expect
}

export function OnTheLeft({ scale }: { scale: number }) {
  return <i>{0.25 !== scale && 'moved'}</i>; // proctor: expect
}

export function Exponent({ scale }: { scale: number }) {
  return <i>{scale === 1e-3 ? 'tiny' : 'normal'}</i>; // proctor: expect
}

export function InAParenthesisedLiteral({ scale }: { scale: number }) {
  return <i>{scale === (0.5) ? 'half' : 'other'}</i>; // proctor: expect
}
