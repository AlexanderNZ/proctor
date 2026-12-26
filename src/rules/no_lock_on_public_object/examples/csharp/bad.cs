// Code that C8 no-lock-on-public-object must flag. Each flagged line ends with the expect
// marker. The finding starts at `lock`, so the marker is on the line of `lock`.
// This file is test data: it is not compiled.

using System;
using System.Collections.Generic;

public class Bad
{
    private int count;

    public void LockOnThis()
    {
        lock (this) // proctor: expect
        {
            count++;
        }
    }

    public void LockOnThisWithOneStatement()
    {
        lock (this) count++; // proctor: expect
    }

    public void LockOnAType()
    {
        lock (typeof(Bad)) // proctor: expect
        {
            count++;
        }
    }

    public void LockOnAGenericType()
    {
        lock (typeof(List<int>)) // proctor: expect
        {
            count++;
        }
    }

    public void LockOnAQualifiedType()
    {
        lock (typeof(System.Collections.Generic.Dictionary<string, int>)) // proctor: expect
        {
            count++;
        }
    }

    public void LockOnAString()
    {
        lock ("orders") // proctor: expect
        {
            count++;
        }
    }

    public void LockOnAVerbatimString()
    {
        lock (@"C:\orders") // proctor: expect
        {
            count++;
        }
    }

    public void LockOnARawString()
    {
        lock ("""orders""") // proctor: expect
        {
            count++;
        }
    }

    public void LockOnAnEmptyString()
    {
        lock ("") // proctor: expect
        {
            count++;
        }
    }

    // A lock on a private field around a lock on this: the inner lock is the finding.
    public void LockOnThisInsideALockOnAField(object gate)
    {
        lock (gate)
        {
            lock (this) // proctor: expect
            {
                count++;
            }
        }
    }

    // Two findings in one method.
    public void TwoLocks()
    {
        lock (this) // proctor: expect
        {
            count++;
        }
        lock (typeof(Bad)) // proctor: expect
        {
            count--;
        }
    }

    public void LockInALambda()
    {
        Action work = () =>
        {
            lock (this) // proctor: expect
            {
                count++;
            }
        };
        work();
    }

    public void LockInALocalFunction()
    {
        void Inner()
        {
            lock (this) // proctor: expect
            {
                count++;
            }
        }
        Inner();
    }

    public int LockInAGetter
    {
        get
        {
            lock (this) // proctor: expect
            {
                return count;
            }
        }
    }

    private class Nested
    {
        public void Run()
        {
            lock (this) // proctor: expect
            {
            }
        }
    }
}

public struct BadStruct
{
    public void Run(Action action)
    {
        lock (typeof(BadStruct)) // proctor: expect
        {
            action();
        }
    }
}
