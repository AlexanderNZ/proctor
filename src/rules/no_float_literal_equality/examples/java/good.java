// Code that C17 no-float-literal-equality must not flag. This file is test data: it is not
// compiled.

class Prices {
    boolean zero(double x) {
        return x == 0.0;
    }

    boolean zeroNotEqual(double x) {
        return x != 0.0;
    }

    boolean zeroOnTheLeft(double x) {
        return 0.0 == x;
    }

    boolean zeroWithATrailingDot(double x) {
        return x == 0.;
    }

    boolean zeroWithALeadingDot(double x) {
        return x == .0;
    }

    boolean zeroWithAnExponent(double x) {
        return x == 0e0;
    }

    boolean zeroWithAnExponentAndAFraction(double x) {
        return x == 0.0e5;
    }

    boolean zeroWithAFloatSuffix(float x) {
        return x == 0f;
    }

    boolean zeroWithADoubleSuffix(double x) {
        return x == 0d;
    }

    boolean zeroWithAFractionAndASuffix(float x) {
        return x == 0.0F;
    }

    boolean zeroWithSeparators(double x) {
        return x == 0_0.0_0;
    }

    boolean zeroAsAHexFloat(double x) {
        return x == 0x0.0p0;
    }

    boolean negativeZero(double x) {
        return x == -0.0;
    }

    boolean zeroInParentheses(double x) {
        return x == (0.0);
    }

    boolean negativeZeroInParentheses(double x) {
        return x != (-0.0);
    }

    boolean anInteger(int x) {
        return x == 1;
    }

    boolean anIntegerNotEqual(int x) {
        return x != 10;
    }

    boolean aLong(long x) {
        return x == 10L;
    }

    boolean aHexInteger(int x) {
        return x == 0x1F;
    }

    boolean aCharacter(char c) {
        return c == 'a';
    }

    boolean aPlusSignIsNotAMinusSign(double x) {
        return x == +0.5;
    }

    boolean aNamedConstant(double x) {
        return x == HALF;
    }

    boolean lessThan(double x) {
        return x < 0.1;
    }

    boolean lessOrEqual(double x) {
        return x <= 0.1;
    }

    boolean greaterThan(double x) {
        return x > 0.1;
    }

    boolean greaterOrEqual(double x) {
        return x >= 0.1;
    }

    boolean aTolerance(double x) {
        return Math.abs(x - 0.1) < 1e-9;
    }

    boolean aTotalOrder(double x) {
        return Double.compare(x, 0.1) == 0;
    }

    boolean twoVariables(double a, double b) {
        return a == b;
    }

    boolean anEqualsCall(Double x) {
        return x.equals(0.5);
    }

    boolean aLibraryAssertion(double x) {
        assertEquals(0.1, x);
        return true;
    }

    boolean anArithmeticExpressionWithALiteral(double x, double y) {
        return x * 0.5 == y;
    }

    boolean aLiteralAddedInAComparison(double x, double y) {
        return x == y + 0.1;
    }

    boolean aLiteralInACallArgument(double x) {
        return x == round(0.1);
    }

    double anAssignmentIsNotAComparison() {
        double x;
        x = 0.1;
        return x;
    }

    boolean aLiteralInAComment(double x) {
        // x == 0.1 would be wrong here
        return x < 0.1;
    }

    boolean aLiteralInAString(double x) {
        String text = "x == 0.1";
        return text.length() == x;
    }

    boolean aLogicalOperator(boolean a, boolean b) {
        return a && b;
    }
}
