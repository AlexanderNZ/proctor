// Code that C17 no-float-literal-equality must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

export function tripleEqual(x: number): boolean {
  return x === 0.1; // proctor: expect
}

export function tripleNotEqual(x: number): boolean {
  return x !== 0.1; // proctor: expect
}

export function doubleEqual(x: number): boolean {
  return x == 0.1; // proctor: expect
}

export function doubleNotEqual(x: number): boolean {
  return x != 0.1; // proctor: expect
}

export function literalOnTheLeft(x: number): boolean {
  return 0.1 === x; // proctor: expect
}

export function literalOnTheLeftNotEqual(x: number): boolean {
  return 2.5 != x; // proctor: expect
}

export function onePointZero(x: number): boolean {
  return x === 1.0; // proctor: expect
}

export function trailingDot(x: number): boolean {
  return x === 1.; // proctor: expect
}

export function leadingDot(x: number): boolean {
  return x === .5; // proctor: expect
}

export function exponent(x: number): boolean {
  return x === 1e-3; // proctor: expect
}

export function upperCaseExponent(x: number): boolean {
  return x !== 2.5E3; // proctor: expect
}

export function exponentWithoutAPoint(x: number): boolean {
  return x === 1e3; // proctor: expect
}

export function exponentWithAPlus(x: number): boolean {
  return x === 1e+3; // proctor: expect
}

export function separators(x: number): boolean {
  return x === 1_000.5; // proctor: expect
}

export function negated(x: number): boolean {
  return x === -0.5; // proctor: expect
}

export function negatedOnTheLeft(x: number): boolean {
  return -0.5 !== x; // proctor: expect
}

export function inParentheses(x: number): boolean {
  return x === (0.5); // proctor: expect
}

export function negatedInParentheses(x: number): boolean {
  return x === (-0.5); // proctor: expect
}

export function aNegationOfParentheses(x: number): boolean {
  return x === -(0.5); // proctor: expect
}

export function nestedParentheses(x: number): boolean {
  return x === ((0.5)); // proctor: expect
}

export function nestedNegation(x: number): boolean {
  return x === (-(0.5)); // proctor: expect
}

export function aProperty(point: Point): boolean {
  return point.scale === 0.75; // proctor: expect
}

export function aCall(point: Point): boolean {
  return point.scale() !== 0.75; // proctor: expect
}

export function aComputedValue(a: number, b: number): boolean {
  return a + b === 0.3; // proctor: expect
}

export function aParsedValue(text: string): boolean {
  return parseFloat(text) === 0.5; // proctor: expect
}

export function inACondition(x: number): void {
  if (x === 0.1) { // proctor: expect
    reset();
  }
}

export function inALoop(x: number): void {
  while (x !== 1.5) { // proctor: expect
    step();
  }
}

export function inATernary(x: number): number {
  return x === 0.5 ? 1 : 0; // proctor: expect
}

export function inAnArrowFunction(values: number[]): number[] {
  return values.filter((v) => v === 0.25); // proctor: expect
}

export const inAnExpressionBody = (x: number): boolean => x === 0.5; // proctor: expect

export function twoInOneLine(x: number, y: number): boolean {
  return x === 0.1 && y === 0.2; // proctor: expect
}

export function onBothSidesIsOneFinding(): boolean {
  return 0.1 === 0.2; // proctor: expect
}

export function aComparisonInsideAComparison(x: number, flag: boolean): boolean {
  return (x === 0.1) === flag; // proctor: expect
}

export function aComparisonThatContinuesOnTheNextLine(x: number): boolean {
  return x === // proctor: expect
    0.1;
}

export function aLiteralWithZeroDigitsBeforeThePoint(x: number): boolean {
  return x === 10.0; // proctor: expect
}

export function aLiteralWithALeadingZero(x: number): boolean {
  return x === 0.05; // proctor: expect
}

export function anExponentOfZero(x: number): boolean {
  return x !== 1.0e0; // proctor: expect
}

export function aTypeAssertion(x: unknown): boolean {
  return (x as number) === 0.5; // proctor: expect
}
