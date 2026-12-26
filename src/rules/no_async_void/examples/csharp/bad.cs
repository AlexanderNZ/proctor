// Code that C7 no-async-void must flag. Each flagged line ends with the expect marker. The
// finding starts at the name of the method, so the marker is on the line of the name.
// This file is test data: it is not compiled.

using System;
using System.Threading.Tasks;

public class Bad
{
    public async void Save(string path) // proctor: expect
    {
        await WriteAsync(path);
    }

    async void NoAccessModifierAndNoParameter() // proctor: expect
    {
        await Task.Delay(1);
    }

    public static async void StaticMethod() // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void WithAnExpressionBody() => await Task.Delay(1); // proctor: expect

    public async void Generic<T>(T value) // proctor: expect
    {
        await HandleAsync(value);
    }

    [Obsolete("Use SaveAsync.")]
    public async void WithAnAttribute() // proctor: expect
    {
        await Task.Delay(1);
    }

    protected virtual async void Virtual() // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void
        TheNameIsOnTheSecondLine(string path) // proctor: expect
    {
        await WriteAsync(path);
    }

    async void IHandler.ExplicitInterfaceImplementation() // proctor: expect
    {
        await Task.Delay(1);
    }

    // Near misses of an event handler: each of these is still a finding.

    public async void OneParameterOfAnEventArgsType(EventArgs e) // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void TheSecondParameterIsNotAnEventArgs(object sender, string text) // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void TheEventArgsIsFirst(EventArgs e, object sender) // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void ThreeParameters(object sender, EventArgs e, int extra) // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void TheTypeStartsWithEventArgs(object sender, EventArgsFactory factory) // proctor: expect
    {
        await Task.Delay(1);
    }

    public async void TheTypeHasATypeArgument(object sender, Wrapper<EventArgs> wrapper) // proctor: expect
    {
        await Task.Delay(1);
    }

    // Local functions.

    public async Task OuterMethod()
    {
        async void LocalFunction() // proctor: expect
        {
            await Task.Delay(1);
        }

        static async void StaticLocalFunction(string name) => await Task.Delay(1); // proctor: expect

        LocalFunction();
        await Task.CompletedTask;
    }
}

public interface IHandler
{
    void ExplicitInterfaceImplementation();
}
