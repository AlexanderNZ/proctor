// Code that C17 no-float-literal-equality must not flag. This file is test data: it is not
// compiled.

export function zero(x: number): boolean {
  return x === 0.0;
}

export function zeroNotEqual(x: number): boolean {
  return x !== 0.0;
}

export function zeroLoose(x: number): boolean {
  return x == 0.0;
}

export function zeroOnTheLeft(x: number): boolean {
  return 0.0 === x;
}

export function zeroWithATrailingDot(x: number): boolean {
  return x === 0.;
}

export function zeroWithALeadingDot(x: number): boolean {
  return x === .0;
}

export function zeroWithAnExponent(x: number): boolean {
  return x === 0e0;
}

export function zeroWithAnExponentAndAFraction(x: number): boolean {
  return x === 0.0e5;
}

export function zeroWithSeparators(x: number): boolean {
  return x === 0_0.0_0;
}

export function negativeZero(x: number): boolean {
  return x === -0.0;
}

export function zeroInParentheses(x: number): boolean {
  return x === (0.0);
}

export function negativeZeroInParentheses(x: number): boolean {
  return x !== (-0.0);
}

export function anInteger(x: number): boolean {
  return x === 1;
}

export function anIntegerNotEqual(x: number): boolean {
  return x !== 10;
}

export function anIntegerLoose(x: number): boolean {
  return x == 3;
}

export function aHexLiteral(x: number): boolean {
  return x === 0xE;
}

export function aHexLiteralWithAnExponentLikeDigit(x: number): boolean {
  return x === 0x1e3;
}

export function aBinaryLiteral(x: number): boolean {
  return x === 0b101;
}

export function anOctalLiteral(x: number): boolean {
  return x === 0o17;
}

export function aBigInt(x: bigint): boolean {
  return x === 10n;
}

export function aString(x: string): boolean {
  return x === 'a';
}

export function aPlusSignIsNotAMinusSign(x: number): boolean {
  return x === +0.5;
}

export function typeofIsNotAMinusSign(x: string): boolean {
  return x === typeof 0.5;
}

export function aNamedConstant(x: number): boolean {
  return x === HALF;
}

export function lessThan(x: number): boolean {
  return x < 0.1;
}

export function lessOrEqual(x: number): boolean {
  return x <= 0.1;
}

export function greaterThan(x: number): boolean {
  return x > 0.1;
}

export function greaterOrEqual(x: number): boolean {
  return x >= 0.1;
}

export function aTolerance(x: number): boolean {
  return Math.abs(x - 0.1) < 1e-9;
}

export function twoVariables(a: number, b: number): boolean {
  return a === b;
}

export function anObjectIs(x: number): boolean {
  return Object.is(x, 0.5);
}

export function anArithmeticExpressionWithALiteral(x: number, y: number): boolean {
  return x * 0.5 === y;
}

export function aLiteralAddedInAComparison(x: number, y: number): boolean {
  return x === y + 0.1;
}

export function aLiteralInACallArgument(x: number): boolean {
  return x === round(0.1);
}

export function anAssignmentIsNotAComparison(): number {
  let x: number;
  x = 0.1;
  return x;
}

export function aCaseLabel(x: number): string {
  switch (x) {
    case 0.1:
      return 'tenth';
    default:
      return 'other';
  }
}

export function aLiteralInAComment(x: number): boolean {
  // x === 0.1 would be wrong here
  return x < 0.1;
}

export function aLiteralInAString(x: number): boolean {
  const text = 'x === 0.1';
  return text.length === x;
}

export function aLiteralInATemplate(x: number): boolean {
  const text = `x === ${0.1}`;
  return text.length === x;
}

export function aLogicalOperator(a: boolean, b: boolean): boolean {
  return a && b;
}
