// Code that C8 no-lock-on-public-object must leave alone. This file is test data: it is not
// compiled.

using System;

public class Good
{
    private readonly object gate = new object();
    private static readonly object StaticGate = new object();
    private int count;

    public void LockOnAPrivateField()
    {
        lock (gate)
        {
            count++;
        }
    }

    public void LockOnAFieldThroughThis()
    {
        lock (this.gate)
        {
            count++;
        }
    }

    public void LockOnAStaticField()
    {
        lock (StaticGate)
        {
            count++;
        }
    }

    public void LockOnAParameter(object other)
    {
        lock (other)
        {
            count++;
        }
    }

    public void LockOnTheResultOfACall()
    {
        lock (GateFor(count))
        {
            count++;
        }
    }

    // `this` in the body of a lock is not the object that is locked.
    public void ThisInTheBody()
    {
        lock (gate)
        {
            this.count++;
            Console.WriteLine(this);
        }
    }

    // A member of a type or of a string is another object, not the type or the string itself.
    public void LockOnAMemberOfAType()
    {
        lock (Registry.Gate)
        {
            count++;
        }
    }

    public void LockOnAnInterpolatedString(string name)
    {
        lock ($"orders-{name}")
        {
            count++;
        }
    }

    // The words of the rule in a comment and in a string are not a lock.
    public string Words()
    {
        // lock (this) { }
        return "lock (this) { }";
    }

    // A method that is named lock, and a call of it, are not a lock statement.
    public void Lock(object value)
    {
    }

    public void CallsLock()
    {
        Lock(this);
        Lock(typeof(Good));
        Lock("orders");
    }

    // Monitor.Enter is not a lock statement.
    public void MonitorOnThis()
    {
        Monitor.Enter(this);
        Monitor.Exit(this);
    }
}
