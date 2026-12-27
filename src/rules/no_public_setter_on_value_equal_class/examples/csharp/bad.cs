namespace Example.Orders.Domain;

using System;
using System.Collections.Generic;

// A class with equality of its own: a property with a `set` that is `public` or `internal`, and
// a field that can be written, are findings.
public class Money : IEquatable<Money>
{
    public int Amount { get; set; } // proctor: expect
    internal int Scale { get; set; } // proctor: expect
    public int Rounding { get; private set; }
    public int Guarded { get; protected set; }
    public int Narrow { get; private protected set; }
    public int Fixed { get; init; }
    public int Computed { get; }
    int Hidden { get; set; }
    public string Currency; // proctor: expect
    internal string Label; // proctor: expect
    public readonly string Code;
    public const int Limit = 1;
    public static int Counter;
    string quiet;

    public bool Equals(Money other)
    {
        return Amount.Equals(other.Amount);
    }
}

public class Price
{
    public int Amount { get; set; } // proctor: expect

    public override bool Equals(object obj) => Amount == ((Price)obj).Amount;
}

public class Weight
{
    public int Grams { get; set; } // proctor: expect

    public override int GetHashCode() => Grams;
}

// The base class of the common `ValueObject` writes the equality, from the components.
public class Address : ValueObject
{
    public string Street { get; set; } // proctor: expect

    protected override IEnumerable<object> GetEqualityComponents()
    {
        yield return Street;
    }
}

// A record: the language writes its equality.
public record Length
{
    public int Millimetres { get; set; } // proctor: expect
    public int Centimetres { get; init; }
}

public record class Height
{
    public int Millimetres { get; set; } // proctor: expect
}

public record struct Depth
{
    public int Millimetres { get; set; } // proctor: expect
}

// A positional `record struct` that is not `readonly`: the compiler writes its properties with
// `set`. The finding is at the declaration.
public record struct Point(int X, int Y); // proctor: expect

public record struct Segment(int From, int To) // proctor: expect
{
    public int Length => To - From;
}

// A struct is a value when it writes its own equality.
public struct Cell
{
    public int Value; // proctor: expect

    public override bool Equals(object obj) => Value == ((Cell)obj).Value;
}

// A hash code of two id names is a composite key, which is a value.
public class LineKey
{
    public long OrderId { get; set; } // proctor: expect
    public long LineId { get; set; } // proctor: expect

    public override bool Equals(object obj)
    {
        var that = (LineKey)obj;
        return OrderId == that.OrderId && LineId == that.LineId;
    }

    public override int GetHashCode() => HashCode.Combine(OrderId, LineId);
}

// An `Equals` of the instance form, on two members that are not id names, is a value's.
public class Tagged
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj)
    {
        var other = (Tagged)obj;
        return Amount.Equals(other.Amount) && Currency.Equals(other.Currency);
    }
}

public class Mixed
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj) => Id == ((Mixed)obj).Id && Amount == ((Mixed)obj).Amount;
}

public class Helped
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj) => IsEqual(Props, ((Helped)obj).Props);
}

public class Compared
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj) => string.Equals(Name, ((Compared)obj).Name, StringComparison.Ordinal);
}

// A hash code that is not of one id name, with an `Equals` of id names: the hash code decides.
public class Hashed
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj) => Id == ((Hashed)obj).Id;

    public override int GetHashCode() => HashCode.Combine(Id, Tag);
}

public class Constant
{
    public string Tag { get; set; } // proctor: expect

    public override bool Equals(object obj) => Amount == ((Constant)obj).Amount;

    public override int GetHashCode() => 17;
}

// A type nested in a value class is judged by its own equality.
public class Order
{
    public int Lines { get; set; } // proctor: expect

    public override bool Equals(object obj) => Lines == ((Order)obj).Lines;

    public class Builder
    {
        public int Lines { get; set; }
    }
}

public class Report
{
    public int Lines { get; set; }

    public class Cell
    {
        public int Value { get; set; } // proctor: expect

        public override bool Equals(object obj) => Value == ((Cell)obj).Value;
    }
}
