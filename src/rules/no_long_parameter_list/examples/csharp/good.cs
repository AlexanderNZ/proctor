// X1 `no-long-parameter-list`: near misses. Each declaration here takes at most seven
// parameters by the rule's count, or is one that the rule does not count.

using System;
using System.Runtime.InteropServices;

public static class Text
{
    // Seven and the `this` of an extension method: the receiver is not a parameter.
    public static string Truncate(this string text, int a, int b, int c, int d, int e, int f, int g) => text;
}

public class Hotel : Building, IStore
{
    // Seven parameters, with `ref`, `out`, `in` and a default: the default threshold passes.
    public void Move(ref int a, out int b, in int c, int d, int e, int f, int g = 0) => b = a;

    // A `params` array as the seventh: the array is one.
    public void Notify(string guest, int room, DateOnly from, DateOnly to, int adults, bool sms, params string[] lines)
    {
    }

    // An `override` with nine: the base type fixed the list.
    public override void Open(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note, int tip)
    {
    }

    // An explicit interface implementation with nine: the interface fixed the list.
    void IStore.Save(string guest, int room, DateOnly from, DateOnly to, int adults, int children, bool breakfast, string note, int tip)
    {
    }

    // An `extern` method with nine: it describes a function written elsewhere.
    [DllImport("hotel")]
    private static extern void Lock(int a, int b, int c, int d, int e, int f, int g, int h, int i);

    public void Run()
    {
        // A lambda with eight passed as an argument: the method it is passed to fixed its list.
        Apply((a, b, c, d, e, f, g, h) => a + h);

        // A lambda with seven in a variable.
        Func<int, int, int, int, int, int, int, int> seven = (a, b, c, d, e, f, g) => a + g;

        // A lambda with one bare name in a variable.
        Func<int, int> twice = x => x * 2;
    }
}

// A class with no primary constructor has no list.
public class Plain
{
}

// A positional record of ten: a record is data, and it is the fix.
public record Stay(string Guest, int Room, DateOnly From, DateOnly To, int Adults, int Children, bool Breakfast, string Note, int Tip, int Floor);

// A positional record struct of ten.
public record struct Point(int A, int B, int C, int D, int E, int F, int G, int H, int I, int J);
