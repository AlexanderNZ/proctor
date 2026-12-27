// X1 `no-long-parameter-list`: each kind of declaration that the rule counts, with eight
// parameters, one past the default of seven. The finding starts at the name.

using System;

public class Hotel
{
    // A constructor: the finding starts at the class's name.
    public Hotel(string name, int rooms, int floors, string city, string street, int stars, bool open, string phone) // proctor: expect
    {
    }

    // A method.
    public Booking Book(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note) // proctor: expect
    {
        return null;
    }

    // A method whose eighth parameter is a `params` array: the array is one.
    public void Notify(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool sms, params string[] lines) // proctor: expect
    {
    }

    // `ref`, `out`, `in` and a default: each is one.
    public void Move(ref int a, out int b, in int c, int d, int e, int f, int g, int h = 0) => b = a; // proctor: expect

    // A lambda that is the value of a field.
    private Func<int, int, int, int, int, int, int, int, int> sum = (a, b, c, d, e, f, g, h) => a + h; // proctor: expect

    public void Run()
    {
        // A local function.
        int Inner(int a, int b, int c, int d, int e, int f, int g, int h) => a + h; // proctor: expect

        // A lambda that is the value of a variable, with typed parameters.
        var typed = (int a, int b, int c, int d, int e, int f, int g, int h) => a + h; // proctor: expect
    }

    // A delegate.
    public delegate void Booked(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note); // proctor: expect

    // A `partial` method: counted at its declaration with no body, not again at its body.
    partial void OnBooked(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note, int tip); // proctor: expect

    partial void OnBooked(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note, int tip)
    {
    }
}

// The primary constructor of a class: the finding starts at the class's name.
public class Desk(string name, int rooms, int floors, string city, string street, int stars, bool open, string phone) // proctor: expect
{
}

// The primary constructor of a struct.
public struct Stay(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note) // proctor: expect
{
}

// The primary constructor of a `partial` class: only the body of a `partial` method is not
// counted, so a `partial` type with a body is counted.
public partial class Lobby(string name, int rooms, int floors, string city, string street, int stars, bool open, string phone) // proctor: expect
{
}

// The primary constructor of a `partial` struct.
public partial struct Visit(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note) // proctor: expect
{
}

public interface IRooms
{
    // An interface's method.
    Booking Hold(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note); // proctor: expect
}

public abstract class Building
{
    // An abstract method.
    public abstract void Open(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note); // proctor: expect
}
