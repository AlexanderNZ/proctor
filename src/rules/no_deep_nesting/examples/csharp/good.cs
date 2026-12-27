// X2 `no-deep-nesting`: near misses. Nothing here is nested past the default limit of four by
// the rule's count.

using System;
using System.Collections.Generic;

public class Billing
{
    // A block at exactly level 4 is at the limit, and the limit passes.
    public void AtTheLimit(Order order)
    {
        if (order.IsOpen())
        {
            foreach (var line in order.Lines())
            {
                while (line.HasMore())
                {
                    if (line.IsValid())
                    {
                        line.Close();
                    }
                }
            }
        }
    }

    // An `else if` chain of ten arms is one level. An `else` is the level of its `if`.
    public int AChain(int code)
    {
        if (code == 0)
        {
            return 10;
        }
        else if (code == 1)
        {
            return 11;
        }
        else if (code == 2)
        {
            return 12;
        }
        else if (code == 3)
        {
            return 13;
        }
        else if (code == 4)
        {
            return 14;
        }
        else if (code == 5)
        {
            return 15;
        }
        else if (code == 6)
        {
            return 16;
        }
        else if (code == 7)
        {
            return 17;
        }
        else if (code == 8)
        {
            return 18;
        }
        else if (code == 9)
        {
            return 19;
        }
        else
        {
            return 20;
        }
    }

    // A `switch` with many `case` entries is one level, and each entry that holds an `if` is at
    // level 2.
    public void Entries(Order order)
    {
        switch (order.Kind())
        {
            case Kind.Rush:
                if (order.IsCold())
                {
                    order.Warm();
                }
                break;
            case Kind.Slow:
                if (order.IsCold())
                {
                    order.Warm();
                }
                break;
            case Kind.Bulk:
                if (order.IsCold())
                {
                    order.Warm();
                }
                break;
            default:
                break;
        }
    }

    // `using`, `lock`, `unsafe`, `fixed`, `checked`, a bare block, a `switch` expression and `?:`
    // are no level: with any of them counted, the `if` would be level 5 or more.
    public unsafe void BlocksThatDoNotCount(Order order, byte[] bytes)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    using (var channel = order.Open())
                    {
                        lock (order)
                        {
                            unsafe
                            {
                                fixed (byte* pointer = bytes)
                                {
                                    checked
                                    {
                                        {
                                            var days = order.IsRush() ? (order.IsCold() ? 1 : 2) : 3;
                                            var label = days switch { 1 => "one", _ => "many" };
                                            if (order.IsLate())
                                            {
                                                order.Alert(label);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // A `catch` and a `finally` are at the level of their `try`.
    public void TryLevels(Order order)
    {
        try
        {
            order.Alert();
        }
        catch (InvalidOperationException)
        {
            if (order.IsLate())
            {
                order.Close();
            }
        }
        finally
        {
            if (order.IsOpen())
            {
                order.Close();
            }
        }
    }

    // A lambda starts the count at 0: its own body nests four levels, and the lambda stands at
    // level 4 of its method.
    public void WithALambda(Order order, List<Line> lines)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        lines.ForEach(line =>
                        {
                            if (line.IsOpen())
                            {
                                if (line.IsPaid())
                                {
                                    if (line.IsShipped())
                                    {
                                        if (line.IsLate())
                                        {
                                            line.Alert();
                                        }
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
    }

    // An anonymous method starts the count at 0.
    public void WithAnAnonymousMethod(Order order, List<Line> lines)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        lines.ForEach(delegate (Line line)
                        {
                            if (line.IsOpen())
                            {
                                if (line.IsPaid())
                                {
                                    if (line.IsShipped())
                                    {
                                        if (line.IsLate())
                                        {
                                            line.Alert();
                                        }
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
    }

    // A local function starts the count at 0.
    public void WithALocalFunction(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        void Inner(Line line)
                        {
                            if (line.IsOpen())
                            {
                                if (line.IsPaid())
                                {
                                    if (line.IsShipped())
                                    {
                                        if (line.IsLate())
                                        {
                                            line.Alert();
                                        }
                                    }
                                }
                            }
                        }
                        Inner(order.First());
                    }
                }
            }
        }
    }

    // A property whose body is an expression holds no block.
    public int Rank => Mode.IsOpen() ? 1 : 2;
}
