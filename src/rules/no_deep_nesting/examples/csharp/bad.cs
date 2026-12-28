// X2 `no-deep-nesting`: each kind of block that adds a level, as the first block past the
// default limit of four. The finding starts at the block, so its keyword is on the marked line.

using System;
using System.Collections.Generic;

// Top-level statements are code outside any method, counted from 0: the fifth level.
if (Mode.IsOpen())
{
    if (Mode.IsPaid())
    {
        if (Mode.IsShipped())
        {
            if (Mode.IsLate())
            {
                if (Mode.IsLost()) // proctor: expect
                {
                    Mode.Search();
                }
            }
        }
    }
}

public class Billing
{
    // `if` at level 5. The blocks inside it are not findings of their own.
    public void Pay(Order order)
    {
        if (order.IsOpen())
        {
            foreach (var line in order.Lines())
            {
                if (line.IsTaxed())
                {
                    while (line.HasMore())
                    {
                        if (line.IsValid()) // proctor: expect
                        {
                            if (line.IsLarge())
                            {
                                if (line.IsSplit())
                                {
                                    line.Close();
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // `for` at level 5.
    public void AFor(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        for (var i = 0; i < 3; i++) // proctor: expect
                        {
                            order.Alert();
                        }
                    }
                }
            }
        }
    }

    // `foreach` at level 5.
    public void AForeach(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        foreach (var line in order.Lines()) // proctor: expect
                        {
                            line.Close();
                        }
                    }
                }
            }
        }
    }

    // `while` at level 5.
    public void AWhile(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        while (order.IsBusy()) // proctor: expect
                        {
                            order.WaitFor();
                        }
                    }
                }
            }
        }
    }

    // `do` at level 5.
    public void ADo(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        do // proctor: expect
                        {
                            order.WaitFor();
                        } while (order.IsBusy());
                    }
                }
            }
        }
    }

    // A `switch` statement at level 5. Its `case` entries are no level of their own.
    public void ASwitch(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        switch (order.Kind()) // proctor: expect
                        {
                            case Kind.Rush:
                                if (order.IsCold())
                                {
                                    order.Warm();
                                }
                                break;
                            default:
                                break;
                        }
                    }
                }
            }
        }
    }

    // `try` at level 5.
    public void ATry(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        try // proctor: expect
                        {
                            order.Alert();
                        }
                        finally
                        {
                            order.Close();
                        }
                    }
                }
            }
        }
    }

    // A `catch` body is at the level of its `try`, plus one: the `try` is level 4, so the `if` in
    // its `catch` is the fifth.
    public void InACatch(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    try
                    {
                        order.Alert();
                    }
                    catch (InvalidOperationException)
                    {
                        if (order.IsLate()) // proctor: expect
                        {
                            order.Close();
                        }
                    }
                }
            }
        }
    }

    // An `else { if … }` has the `if` in a block of its own, and it is a real level: the fifth.
    public void ElseBlock(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        order.Alert();
                    }
                    else
                    {
                        if (order.IsLost()) // proctor: expect
                        {
                            order.Search();
                        }
                    }
                }
            }
        }
    }

    // Two separate regions past the limit in one method give two findings.
    public void TwoRegions(Order order)
    {
        if (order.IsOpen())
        {
            if (order.IsPaid())
            {
                if (order.IsShipped())
                {
                    if (order.IsLate())
                    {
                        if (order.IsLost()) // proctor: expect
                        {
                            order.Search();
                        }
                    }
                }
            }
        }
        foreach (var line in order.Lines())
        {
            while (line.HasMore())
            {
                if (line.IsTaxed())
                {
                    switch (line.Kind())
                    {
                        case Kind.Rush:
                            if (line.IsCold()) // proctor: expect
                            {
                                line.Warm();
                            }
                            break;
                        default:
                            break;
                    }
                }
            }
        }
    }

    // A lambda starts the count again, so its own fifth level is a finding.
    public void InALambda(List<Order> orders)
    {
        orders.ForEach(order =>
        {
            if (order.IsOpen())
            {
                if (order.IsPaid())
                {
                    if (order.IsShipped())
                    {
                        if (order.IsLate())
                        {
                            if (order.IsLost()) // proctor: expect
                            {
                                order.Search();
                            }
                        }
                    }
                }
            }
        });
    }

    // An accessor is code of its own: its body counts from 0, and its fifth level is a finding.
    public int Band
    {
        get
        {
            if (Mode.IsOpen())
            {
                if (Mode.IsPaid())
                {
                    if (Mode.IsShipped())
                    {
                        if (Mode.IsLate())
                        {
                            if (Mode.IsLost()) // proctor: expect
                            {
                                return 1;
                            }
                        }
                    }
                }
            }
            return 0;
        }
    }
}
