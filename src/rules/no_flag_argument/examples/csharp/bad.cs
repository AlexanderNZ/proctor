// Code that F2 no-flag-argument must flag. Each flagged line ends with the expect marker. The
// finding starts at the first attribute or modifier of the method, so the marker is on that line.
// This file is test data: it is not compiled.

public class Bad
{
    public void Save(bool overwrite) // proctor: expect
    {
        if (overwrite)
        {
            WriteOver();
        }
        else
        {
            WriteNew();
        }
    }

    public void TheFlagIsNegated(bool overwrite) // proctor: expect
    {
        if (!overwrite)
        {
            WriteNew();
        }
        else
        {
            WriteOver();
        }
    }

    public void TheFlagIsTheSecondBoolean(bool verbose, bool overwrite) // proctor: expect
    {
        if (overwrite)
        {
            WriteOver();
        }
        else
        {
            WriteNew();
        }
    }

    public void TheNegatedFlagIsTheSecondBoolean(bool verbose, bool overwrite) // proctor: expect
    {
        if (!overwrite)
        {
            WriteNew();
        }
        else
        {
            WriteOver();
        }
    }

    public void TheFlagFollowsOtherParameters(string path, int retries, bool overwrite) // proctor: expect
    {
        if (overwrite)
        {
            WriteOver(path, retries);
        }
        else
        {
            WriteNew(path, retries);
        }
    }

    public void ALineCommentComesBeforeTheIf(bool overwrite) // proctor: expect
    {
        // Two ways to save, picked by the flag.
        if (overwrite)
        {
            WriteOver();
        }
        else
        {
            WriteNew();
        }
    }

    public void ABlockCommentComesBeforeTheIf(bool overwrite) // proctor: expect
    {
        /* Two ways to save, picked by the flag. */
        if (overwrite)
        {
            WriteOver();
        }
        else
        {
            WriteNew();
        }
    }

    public void ANullableBoolean(bool? overwrite) // proctor: expect
    {
        if (overwrite)
        {
            WriteOver();
        }
        else
        {
            WriteNew();
        }
    }

    public int NoBraces(bool fast) // proctor: expect
    {
        if (fast) return 1; else return 2;
    }

    public static int AStaticMethod(bool fast) // proctor: expect
    {
        if (fast)
        {
            return 1;
        }
        else
        {
            return 2;
        }
    }

    public async Task AnAsyncMethod(bool fast) // proctor: expect
    {
        if (fast)
        {
            await RunAsync();
        }
        else
        {
            await WalkAsync();
        }
    }

    public virtual void AVirtualMethod(bool fast) // proctor: expect
    {
        if (fast)
        {
            Run();
        }
        else
        {
            Walk();
        }
    }

    [Obsolete] // proctor: expect
    public void AnAttributeComesFirst(bool fast)
    {
        if (fast)
        {
            Run();
        }
        else
        {
            Walk();
        }
    }

    public T AGenericMethod<T>(T left, T right, bool first) // proctor: expect
    {
        if (first)
        {
            return left;
        }
        else
        {
            return right;
        }
    }

    public void TheBodyIsOnOneLine(bool fast) { if (fast) { Run(); } else { Walk(); } } // proctor: expect

    // An `else if` chain has an `else`, so the flag still picks the first branch against the rest.
    public void AnElseIfChain(bool overwrite) // proctor: expect
    {
        if (overwrite)
        {
            WriteOver();
        }
        else if (Cached())
        {
            WriteCached();
        }
        else
        {
            WriteNew();
        }
    }

    public class Nested
    {
        public void InANestedClass(bool fast) // proctor: expect
        {
            if (fast)
            {
                Run();
            }
            else
            {
                Walk();
            }
        }
    }
}

public struct BadStruct
{
    public void InAStruct(bool fast) // proctor: expect
    {
        if (fast)
        {
            Run();
        }
        else
        {
            Walk();
        }
    }
}

public record BadRecord
{
    public void InARecord(bool fast) // proctor: expect
    {
        if (fast)
        {
            Run();
        }
        else
        {
            Walk();
        }
    }
}
