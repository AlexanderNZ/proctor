// Code that C18 no-assertion-side-effects must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

class Inventory
{
    private int count;
    private int[] slots;
    private string last;

    void AssignmentInTheCondition()
    {
        Debug.Assert((count = Load()) > 0); // proctor: expect
    }

    void AssignmentToAMember()
    {
        Debug.Assert((this.count = Load()) > 0); // proctor: expect
    }

    void AssignmentToAnElement(int index)
    {
        Debug.Assert((slots[index] = 1) > 0); // proctor: expect
    }

    void AddAssignment(int added)
    {
        Debug.Assert((count += added) > 0); // proctor: expect
    }

    void SubtractAssignment(int removed)
    {
        Debug.Assert((count -= removed) >= 0); // proctor: expect
    }

    void MultiplyAssignment()
    {
        Debug.Assert((count *= 2) > 0); // proctor: expect
    }

    void ShiftAssignment()
    {
        Debug.Assert((count <<= 1) > 0); // proctor: expect
    }

    void OrAssignment()
    {
        Debug.Assert((count |= 1) > 0); // proctor: expect
    }

    void NullCoalescingAssignment()
    {
        Debug.Assert((last ??= "none").Length > 0); // proctor: expect
    }

    void PostfixIncrement(int expected)
    {
        Debug.Assert(count++ == expected); // proctor: expect
    }

    void PrefixIncrement(int expected)
    {
        Debug.Assert(++count == expected); // proctor: expect
    }

    void PostfixDecrement(int expected)
    {
        Debug.Assert(count-- == expected); // proctor: expect
    }

    void PrefixDecrement(int expected)
    {
        Debug.Assert(--count == expected); // proctor: expect
    }

    void TheFullName()
    {
        System.Diagnostics.Debug.Assert(count++ > 0); // proctor: expect
    }

    void TheGlobalName()
    {
        global::System.Diagnostics.Debug.Assert(count++ > 0); // proctor: expect
    }

    void AssignmentInTheMessage(bool ok)
    {
        Debug.Assert(ok, last = "no"); // proctor: expect
    }

    void IncrementInTheDetailMessage(bool ok)
    {
        Debug.Assert(ok, "no", $"count {count++}"); // proctor: expect
    }

    void IncrementInANamedArgument()
    {
        Debug.Assert(condition: count++ > 0, message: "count"); // proctor: expect
    }

    void IncrementInACallArgument()
    {
        Debug.Assert(Check(count++)); // proctor: expect
    }

    void IncrementInAnAndChain(bool ready)
    {
        Debug.Assert(ready && count++ > 0 && count < 100); // proctor: expect
    }

    void IncrementUnderANot()
    {
        Debug.Assert(!(count++ > 3)); // proctor: expect
    }

    void IncrementInAConditional(bool ready)
    {
        Debug.Assert(ready ? count++ > 0 : count > 0); // proctor: expect
    }

    void IncrementBeforeTheNullForgivingOperator(Order order)
    {
        Debug.Assert(order!.Lines[count++] != null); // proctor: expect
    }

    void IncrementInsideBrackets()
    {
        Debug.Assert((((count++))) > 0); // proctor: expect
    }

    void TwoSideEffectsGiveOneFinding()
    {
        Debug.Assert((count = Load()) > count++); // proctor: expect
    }

    void AnAssertionThatSpansLines()
    {
        Debug.Assert( // proctor: expect
            (count = Load())
                > 0,
            "count");
    }

    void ALambdaThatDoesWorkAndAnAssignmentOutsideIt()
    {
        Debug.Assert(Run(() => count++) && (count = 1) > 0); // proctor: expect
    }

    void AnAnonymousMethodThatDoesWorkAndAnIncrementOutsideIt()
    {
        Debug.Assert(Run(delegate { count++; return 1; }) > count++); // proctor: expect
    }

    void AnAssertionInsideALambda()
    {
        Run(() =>
        {
            Debug.Assert(count++ > 0); // proctor: expect
            return 1;
        });
    }

    void AnAssertionInsideALocalFunction()
    {
        int Twice()
        {
            Debug.Assert((count = 2) > 0); // proctor: expect
            return count * 2;
        }
        Twice();
    }

    int Total
    {
        get
        {
            Debug.Assert(count++ >= 0); // proctor: expect
            return count;
        }
    }

    void AnAssignmentInAnObjectInitializerIsReadAsAnAssignment()
    {
        Debug.Assert(new Order { Id = 1 }.Id == 1); // proctor: expect
    }
}
