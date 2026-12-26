// Code that C18 no-assertion-side-effects must not flag. This file is test data: it is not
// compiled.

class Inventory
{
    private int count;
    private int[] slots;
    private HashSet<int> seen;

    void ComparisonsOnly(int total)
    {
        Debug.Assert(count == total);
        Debug.Assert(count != total);
        Debug.Assert(count < total && count >= 0);
        Debug.Assert(count <= total || total > 1);
    }

    void WithAMessage(bool ok)
    {
        Debug.Assert(ok, "the inventory is ready");
        Debug.Assert(count > 0, $"count {count}");
        Debug.Assert(count > 0, "count", "items: " + count);
        Debug.Assert(condition: count > 0, message: "count");
    }

    void ArithmeticIsNotAnUpdate(int total)
    {
        Debug.Assert(count + 1 > total - 1);
        Debug.Assert(-count < 0 && +count >= 0);
        Debug.Assert(count - -total > 0);
        Debug.Assert(!(count > 3));
        Debug.Assert(~count != 0);
        Debug.Assert(slots[count] == total);
    }

    void TheNullForgivingOperatorIsNotAnUpdate(Order order)
    {
        Debug.Assert(order!.Paid);
        Debug.Assert(order!.Lines!.Count > 0);
    }

    void TheWorkOnItsOwnLine()
    {
        var copy = count++;
        Debug.Assert(copy >= 0);
        count = Load();
        Debug.Assert(count > 0, "count");
    }

    void AnAssignmentInALambdaDoesWorkWhenItIsCalled()
    {
        Debug.Assert(Run(() => count++) > 0);
        Debug.Assert(Run(() => count = 1) > 0);
        Debug.Assert(Run(() =>
        {
            count++;
            return count;
        }) > 0);
        Debug.Assert(items.All(item => (count += item) > 0));
        Debug.Assert(items.All(item => { var copy = item; copy++; return copy > 0; }));
    }

    void AnIncrementInAnAnonymousMethodDoesWorkWhenItIsCalled()
    {
        Debug.Assert(Run(delegate { count++; return 1; }) > 0);
    }

    void AVariableThatAPatternDeclaresIsNotAnAssignment(object value)
    {
        Debug.Assert(value is Order order && order.Paid);
        Debug.Assert(value is Order { Paid: true });
        Debug.Assert(items.Any(item => item is var copy && copy > 0));
    }

    void AnOutVariableIsNotAnAssignment()
    {
        Debug.Assert(queue.TryDequeue(out var job));
        Debug.Assert(int.TryParse(text, out count));
    }

    void ACallThatChangesStateIsNotReadBecauseItsNameDoesNotSayIt(int id)
    {
        Debug.Assert(seen.Add(id));
        Debug.Assert(iterator.MoveNext());
        Debug.Assert(queue.Dequeue() != null, queue.Count.ToString());
    }

    void AssertionsThatReleaseBuildsKeep()
    {
        Trace.Assert(count++ > 0);
        System.Diagnostics.Trace.Assert((count = 1) > 0);
    }

    void OtherCallsOfTheDebugClass()
    {
        Debug.WriteLine(count++);
        Debug.Fail($"count {count++}");
        Debug.WriteLineIf(count++ > 0, "count");
    }

    void AnAssertOfAnotherClass()
    {
        Checks.Assert(count++ > 0);
        Contracts.Debug.Assert(count++ > 0);
        Assert.True((count = 1) > 0);
        Assert(count++ > 0);
    }

    void TheSameWordsInACommentOrAString()
    {
        // Debug.Assert(count++ > 0);
        var text = "Debug.Assert((count = 1) > 0)";
        /* Debug.Assert(--count == 0); */
        Run(text);
    }

    void AVariableDeclarationIsNotAnAssignment()
    {
        Debug.Assert(items.All(item => { var copy = item; return copy > 0; }));
    }

    void NoAssertionAtAll()
    {
        count++;
        count = 3;
        slots[0] += 1;
    }
}
