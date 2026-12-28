// Code that C17 no-float-literal-equality must not flag. This file is test data: it is not
// compiled.

class Prices
{
    bool Zero(double x)
    {
        return x == 0.0;
    }

    bool ZeroNotEqual(double x)
    {
        return x != 0.0;
    }

    bool ZeroOnTheLeft(double x)
    {
        return 0.0 == x;
    }

    bool ZeroWithALeadingDot(double x)
    {
        return x == .0;
    }

    bool ZeroWithAnExponent(double x)
    {
        return x == 0e0;
    }

    bool ZeroWithAnExponentAndAFraction(double x)
    {
        return x == 0.0e5;
    }

    bool ZeroWithAFloatSuffix(float x)
    {
        return x == 0f;
    }

    bool ZeroWithADoubleSuffix(double x)
    {
        return x == 0d;
    }

    bool ZeroWithAFractionAndASuffix(float x)
    {
        return x == 0.0F;
    }

    bool ZeroWithSeparators(double x)
    {
        return x == 0_0.0_0;
    }

    bool NegativeZero(double x)
    {
        return x == -0.0;
    }

    bool ZeroInParentheses(double x)
    {
        return x == (0.0);
    }

    bool NegativeZeroInParentheses(double x)
    {
        return x != (-0.0);
    }

    bool ADecimal(decimal x)
    {
        return x == 1.5m;
    }

    bool ADecimalInUpperCase(decimal x)
    {
        return x == 1.5M;
    }

    bool ADecimalNotEqual(decimal x)
    {
        return x != 0.1m;
    }

    bool AWholeDecimal(decimal x)
    {
        return x == 10m;
    }

    bool ADecimalOnTheLeft(decimal x)
    {
        return 0.1M == x;
    }

    bool ANegatedDecimal(decimal x)
    {
        return x == -0.1m;
    }

    bool AnInteger(int x)
    {
        return x == 1;
    }

    bool AnIntegerNotEqual(int x)
    {
        return x != 10;
    }

    bool ALong(long x)
    {
        return x == 10L;
    }

    bool AHexInteger(int x)
    {
        return x == 0x1F;
    }

    bool ACharacter(char c)
    {
        return c == 'a';
    }

    bool APlusSignIsNotAMinusSign(double x)
    {
        return x == +0.5;
    }

    bool ANamedConstant(double x)
    {
        return x == Half;
    }

    bool LessThan(double x)
    {
        return x < 0.1;
    }

    bool LessOrEqual(double x)
    {
        return x <= 0.1;
    }

    bool GreaterThan(double x)
    {
        return x > 0.1;
    }

    bool GreaterOrEqual(double x)
    {
        return x >= 0.1;
    }

    bool ATolerance(double x)
    {
        return Math.Abs(x - 0.1) < 1e-9;
    }

    bool ATotalOrder(double x)
    {
        return x.CompareTo(0.1) == 0;
    }

    bool TwoVariables(double a, double b)
    {
        return a == b;
    }

    bool AnEqualsCall(double x)
    {
        return x.Equals(0.5);
    }

    bool AnIsPattern(double x)
    {
        return x is 0.1;
    }

    string ACaseLabel(double x)
    {
        switch (x)
        {
            case 0.1:
                return "tenth";
            default:
                return "other";
        }
    }

    bool AnArithmeticExpressionWithALiteral(double x, double y)
    {
        return x * 0.5 == y;
    }

    bool ALiteralAddedInAComparison(double x, double y)
    {
        return x == y + 0.1;
    }

    bool ALiteralInACallArgument(double x)
    {
        return x == Round(0.1);
    }

    double AnAssignmentIsNotAComparison()
    {
        double x;
        x = 0.1;
        return x;
    }

    bool ALiteralInAComment(double x)
    {
        // x == 0.1 would be wrong here
        return x < 0.1;
    }

    bool ALiteralInAString(double x)
    {
        var text = "x == 0.1";
        return text.Length == x;
    }

    bool ALogicalOperator(bool a, bool b)
    {
        return a && b;
    }
}
