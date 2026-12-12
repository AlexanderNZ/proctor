// Code that R7a no-endless-loop must leave alone. This file is test data: it is not compiled.
//
// `while (!done)` and `while (e.MoveNext())` can run forever too, but a pattern cannot tell: the
// rule misses them by design. They are here so that a change that starts to flag them is noticed.

class Good
{
    void ABoundedFor()
    {
        for (var attempt = 0; attempt < MaxAttempts; attempt++)
        {
            TryOnce(attempt);
        }
    }

    void AForWithOnlyACondition(int n)
    {
        var i = 0;
        for (; i < n;)
        {
            i++;
        }
    }

    void AForWithAnInitializerAndACondition(int n)
    {
        for (var i = 0; i < n;)
        {
            i++;
        }
    }

    void AForWithAConditionAndAnUpdate(int n)
    {
        var i = 0;
        for (; i < n; i++)
        {
            Poll();
        }
    }

    void AForEach(List<string> items)
    {
        foreach (var item in items)
        {
            Handle(item);
        }
    }

    void WhileNotDone(bool done)
    {
        while (!done)
        {
            done = Poll();
        }
    }

    void WhileTheEnumeratorHasMore(IEnumerator<string> e)
    {
        while (e.MoveNext())
        {
            Handle(e.Current);
        }
    }

    void WhileADeadline(DateTime deadline)
    {
        while (DateTime.UtcNow < deadline)
        {
            Poll();
        }
    }

    void WhileAFlagThatIsNamedTrue(bool isTrue)
    {
        while (isTrue)
        {
            Poll();
        }
    }

    void WhileTrueAndSomethingElse(bool other)
    {
        while (true && other)
        {
            Poll();
        }
    }

    void WhileNotFalse()
    {
        while (!false)
        {
            Poll();
        }
    }

    void DoWhileACondition(int n)
    {
        var i = 0;
        do
        {
            i++;
        } while (i < n);
    }

    void DoWhileNotDone(bool done)
    {
        do
        {
            done = Poll();
        } while (!done);
    }

    void ALoopWordInTextAndComments()
    {
        // while (true) { } and for (;;) { } in a comment are not loops.
        var text = "while (true) { } for (;;) { }";
    }
}
