// Code that C17 no-float-literal-equality must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

class Prices {
    boolean plainEqual(double x) {
        return x == 0.1; // proctor: expect
    }

    boolean plainNotEqual(double x) {
        return x != 0.1; // proctor: expect
    }

    boolean literalOnTheLeft(double x) {
        return 0.1 == x; // proctor: expect
    }

    boolean literalOnTheLeftNotEqual(double x) {
        return 2.5 != x; // proctor: expect
    }

    boolean onePointZero(double x) {
        return x == 1.0; // proctor: expect
    }

    boolean trailingDot(double x) {
        return x == 1.; // proctor: expect
    }

    boolean leadingDot(double x) {
        return x == .5; // proctor: expect
    }

    boolean exponent(double x) {
        return x == 2.0e3; // proctor: expect
    }

    boolean exponentWithoutAPoint(double x) {
        return x == 1e3; // proctor: expect
    }

    boolean negativeExponent(double x) {
        return x != 1.5E-3; // proctor: expect
    }

    boolean floatSuffix(float x) {
        return x == 1.5f; // proctor: expect
    }

    boolean upperCaseFloatSuffix(float x) {
        return x == 1.5F; // proctor: expect
    }

    boolean doubleSuffix(double x) {
        return x == 2.5d; // proctor: expect
    }

    boolean integerWithADoubleSuffix(double x) {
        return x == 1d; // proctor: expect
    }

    boolean integerWithAFloatSuffix(float x) {
        return x == 3F; // proctor: expect
    }

    boolean exponentWithASuffix(double x) {
        return x == 1e3d; // proctor: expect
    }

    boolean separators(double x) {
        return x == 1_000.5; // proctor: expect
    }

    boolean hexFloat(double x) {
        return x == 0x1.8p1; // proctor: expect
    }

    boolean hexFloatWithASuffix(float x) {
        return x != 0x1p3f; // proctor: expect
    }

    boolean negated(double x) {
        return x == -0.5; // proctor: expect
    }

    boolean negatedOnTheLeft(double x) {
        return -0.5 != x; // proctor: expect
    }

    boolean inParentheses(double x) {
        return x == (0.5); // proctor: expect
    }

    boolean negatedInParentheses(double x) {
        return x == (-0.5); // proctor: expect
    }

    boolean aNegationOfParentheses(double x) {
        return x == -(0.5); // proctor: expect
    }

    boolean nestedParentheses(double x) {
        return x == ((0.5)); // proctor: expect
    }

    boolean nestedNegation(double x) {
        return x == (-(0.5)); // proctor: expect
    }

    boolean aField(Point point) {
        return point.scale == 0.75; // proctor: expect
    }

    boolean aCall(Point point) {
        return point.scale() != 0.75; // proctor: expect
    }

    boolean aComputedValue(double a, double b) {
        return a + b == 0.3; // proctor: expect
    }

    boolean aParsedValue(String text) {
        return Double.parseDouble(text) == 0.5; // proctor: expect
    }

    void inACondition(double x) {
        if (x == 0.1) { // proctor: expect
            reset();
        }
    }

    void inALoop(double x) {
        while (x != 1.5) { // proctor: expect
            step();
        }
    }

    void inATernary(double x) {
        int n = x == 0.5 ? 1 : 0; // proctor: expect
    }

    long inALambda(List<Double> values) {
        return values.stream().filter(v -> v == 0.25).count(); // proctor: expect
    }

    boolean twoInOneLine(double x, double y) {
        return x == 0.1 && y == 0.2; // proctor: expect
    }

    boolean onBothSidesIsOneFinding() {
        return 0.1 == 0.2; // proctor: expect
    }

    boolean aComparisonInsideAComparison(double x, boolean flag) {
        return (x == 0.1) == flag; // proctor: expect
    }

    boolean aComparisonThatContinuesOnTheNextLine(double x) {
        return x == // proctor: expect
            0.1;
    }

    boolean aLiteralWithZeroDigitsBeforeThePoint(double x) {
        return x == 10.0; // proctor: expect
    }

    boolean aLiteralWithALeadingZero(double x) {
        return x == 0.05; // proctor: expect
    }

    boolean anExponentOfZero(double x) {
        return x != 1.0e0; // proctor: expect
    }
}
