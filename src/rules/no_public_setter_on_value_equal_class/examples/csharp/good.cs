namespace Example.Orders.Domain;

using System;
using System.Collections.Generic;

// A value that is set in its constructor and gives a new value for a change.
public sealed class Money : IEquatable<Money>
{
    public int Amount { get; }
    public string Currency { get; init; }
    public int Rounding { get; private set; }
    public int Guarded { get; protected set; }
    public int Narrow { get; private protected set; }
    internal readonly int Scale;
    public const int Limit = 1;
    public static int Counter;
    int hidden;
    string Label { get; set; }

    public Money(int amount, string currency)
    {
        Amount = amount;
        Currency = currency;
    }

    public Money WithAmount(int amount) => new Money(amount, Currency);

    public bool Equals(Money other)
    {
        return Amount == other.Amount && Currency == other.Currency;
    }

    public override bool Equals(object obj) => obj is Money other && Equals(other);

    public override int GetHashCode() => HashCode.Combine(Amount, Currency);
}

// Setters and no equality of its own: not a value.
public class Form
{
    public int Amount { get; set; }
    public string Name;
}

// Equality from a base class, other than `GetEqualityComponents`, is not read.
public class Child : Money
{
    public int Extra { get; set; }
}

// A struct with no equality of its own.
public struct Cell
{
    public int Value;
}

// A positional `record` and a `readonly record struct`: their properties are `init`.
public record Length(int Millimetres, int Centimetres);

public record class Height(int Millimetres);

public readonly record struct Point(int X, int Y);

public record Depth
{
    public int Millimetres { get; init; }
}

// An entity is compared by its identity, and its setters are its behaviour.
public class Customer
{
    public string Name { get; set; }

    public override bool Equals(object obj)
    {
        if (ReferenceEquals(this, obj)) return true;
        if (obj == null || GetType() != obj.GetType()) return false;
        var other = (Customer)obj;
        return Id == other.Id;
    }

    public override int GetHashCode() => Id.GetHashCode();
}

public class Invoice
{
    public string Note { get; set; }

    public override bool Equals(object obj)
    {
        return Equals(this.InvoiceId, ((Invoice)obj).InvoiceId);
    }

    public override int GetHashCode()
    {
        return InvoiceId?.GetHashCode() ?? 0;
    }
}

public class Ticket
{
    public string Note { get; set; }

    public override bool Equals(object obj) => this.UserID.Equals(((Ticket)obj).UserID);

    public override int GetHashCode()
    {
        return HashCode.Combine(UserID);
    }
}

public class Session
{
    public string Note { get; set; }

    public override bool Equals(object obj) => ReferenceEquals(this, obj) || Id == ((Session)obj).Id;

    public override int GetHashCode() => 17;
}

public class Visit
{
    public string Note { get; set; }

    public override bool Equals(object obj) => Id == ((Visit)obj).Id;

    public override int GetHashCode()
    {
        return GetType().GetHashCode();
    }
}

public class Booking
{
    public string Note { get; set; }

    public override bool Equals(object obj) => GetBookingId() == ((Booking)obj).GetBookingId();
}

public class Receipt
{
    public string Note { get; set; }

    public bool Equals(Receipt other)
    {
        return other != null && ReceiptID.Equals(other.ReceiptID);
    }
}

// A partial class with its equality in another file is missed by design: this file has none.
public partial class Parcel
{
    public string Note { get; set; }
}
