// Code that C17 no-float-literal-equality must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

class Prices
{
    bool PlainEqual(double x)
    {
        return x == 0.1; // proctor: expect
    }

    bool PlainNotEqual(double x)
    {
        return x != 0.1; // proctor: expect
    }

    bool LiteralOnTheLeft(double x)
    {
        return 0.1 == x; // proctor: expect
    }

    bool LiteralOnTheLeftNotEqual(double x)
    {
        return 2.5 != x; // proctor: expect
    }

    bool OnePointZero(double x)
    {
        return x == 1.0; // proctor: expect
    }

    bool LeadingDot(double x)
    {
        return x == .5; // proctor: expect
    }

    bool Exponent(double x)
    {
        return x == 2.0e3; // proctor: expect
    }

    bool ExponentWithoutAPoint(double x)
    {
        return x == 1e3; // proctor: expect
    }

    bool NegativeExponent(double x)
    {
        return x != 1.5E-3; // proctor: expect
    }

    bool FloatSuffix(float x)
    {
        return x == 1.5f; // proctor: expect
    }

    bool UpperCaseFloatSuffix(float x)
    {
        return x == 1.5F; // proctor: expect
    }

    bool DoubleSuffix(double x)
    {
        return x == 2.5d; // proctor: expect
    }

    bool IntegerWithADoubleSuffix(double x)
    {
        return x == 1d; // proctor: expect
    }

    bool IntegerWithAFloatSuffix(float x)
    {
        return x == 3F; // proctor: expect
    }

    bool ExponentWithASuffix(double x)
    {
        return x == 1e3d; // proctor: expect
    }

    bool Separators(double x)
    {
        return x == 1_000.5; // proctor: expect
    }

    bool Negated(double x)
    {
        return x == -0.5; // proctor: expect
    }

    bool NegatedOnTheLeft(double x)
    {
        return -0.5 != x; // proctor: expect
    }

    bool InParentheses(double x)
    {
        return x == (0.5); // proctor: expect
    }

    bool NegatedInParentheses(double x)
    {
        return x == (-0.5); // proctor: expect
    }

    bool ANegationOfParentheses(double x)
    {
        return x == -(0.5); // proctor: expect
    }

    bool NestedParentheses(double x)
    {
        return x == ((0.5)); // proctor: expect
    }

    bool NestedNegation(double x)
    {
        return x == (-(0.5)); // proctor: expect
    }

    bool AProperty(Point point)
    {
        return point.Scale == 0.75; // proctor: expect
    }

    bool ACall(Point point)
    {
        return point.Scale() != 0.75; // proctor: expect
    }

    bool AComputedValue(double a, double b)
    {
        return a + b == 0.3; // proctor: expect
    }

    bool AParsedValue(string text)
    {
        return double.Parse(text) == 0.5; // proctor: expect
    }

    void InACondition(double x)
    {
        if (x == 0.1) // proctor: expect
        {
            Reset();
        }
    }

    void InALoop(double x)
    {
        while (x != 1.5) // proctor: expect
        {
            Step();
        }
    }

    int InAConditionalExpression(double x)
    {
        return x == 0.5 ? 1 : 0; // proctor: expect
    }

    int InALambda(List<double> values)
    {
        return values.Count(v => v == 0.25); // proctor: expect
    }

    int InAnExpressionBody(double x) => x == 0.5 ? 1 : 0; // proctor: expect

    bool TwoInOneLine(double x, double y)
    {
        return x == 0.1 && y == 0.2; // proctor: expect
    }

    bool OnBothSidesIsOneFinding()
    {
        return 0.1 == 0.2; // proctor: expect
    }

    bool AComparisonInsideAComparison(double x, bool flag)
    {
        return (x == 0.1) == flag; // proctor: expect
    }

    bool AComparisonThatContinuesOnTheNextLine(double x)
    {
        return x == // proctor: expect
            0.1;
    }

    bool ALiteralWithZeroDigitsBeforeThePoint(double x)
    {
        return x == 10.0; // proctor: expect
    }

    bool ALiteralWithALeadingZero(double x)
    {
        return x == 0.05; // proctor: expect
    }

    bool AnExponentOfZero(double x)
    {
        return x != 1.0e0; // proctor: expect
    }
}
