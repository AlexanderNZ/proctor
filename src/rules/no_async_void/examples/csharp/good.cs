// Code that C7 no-async-void must leave alone. This file is test data: it is not compiled.

using System;
using System.Threading.Tasks;

public class Good
{
    public async Task ReturnsATask(string path)
    {
        await WriteAsync(path);
    }

    public async Task<int> ReturnsATaskOfAValue()
    {
        await Task.Delay(1);
        return 1;
    }

    public async ValueTask ReturnsAValueTask()
    {
        await Task.Delay(1);
    }

    public async IAsyncEnumerable<int> ReturnsAStream()
    {
        await Task.Delay(1);
        yield return 1;
    }

    // A method that returns void and is not async.

    public void NotAsync(string path)
    {
        Write(path);
    }

    public void AsyncIsOnlyPartOfTheName()
    {
        RunAsync();
    }

    // An event handler: two parameters, and the second has a type whose name ends in EventArgs.

    private async void OnClick(object sender, EventArgs e)
    {
        await Task.Delay(1);
    }

    private async void OnNullableSender(object? sender, RoutedEventArgs e)
    {
        await Task.Delay(1);
    }

    private async void OnQualifiedType(object sender, System.EventArgs e)
    {
        await Task.Delay(1);
    }

    private async void OnGlobalQualifiedType(object sender, global::EventArgs e)
    {
        await Task.Delay(1);
    }

    private async void OnNullableArgs(object sender, MyEventArgs? e)
    {
        await Task.Delay(1);
    }

    private async void OnGenericArgs(object sender, DataEventArgs<string> e)
    {
        await Task.Delay(1);
    }

    private async void OnQualifiedGenericArgs(object sender, System.Data.DataEventArgs<string>? e)
    {
        await Task.Delay(1);
    }

    private async void WithAnExpressionBody(object sender, EventArgs e) => await Task.Delay(1);

    private async void WithAnAttributeOnTheParameter([In] object sender, EventArgs e)
    {
        await Task.Delay(1);
    }

    // An override: the base class fixes the signature.

    protected override async void OnLoaded()
    {
        await Task.Delay(1);
    }

    public override async void RunWithTheBaseSignature(string name)
    {
        await Task.Delay(1);
    }

    // A local function that is an event handler.

    public async Task Wire(Button button)
    {
        async void OnLocalClick(object sender, EventArgs e)
        {
            await Task.Delay(1);
        }

        async Task LocalTask()
        {
            await Task.Delay(1);
        }

        button.Click += OnLocalClick;
        await LocalTask();
    }

    // A lambda and an anonymous method have no written return type, so the rule does not read them.

    public void Lambdas(Button button, List<int> list)
    {
        button.Click += async (s, e) =>
        {
            await Task.Delay(1);
        };
        list.ForEach(async x => await Task.Delay(x));
        button.Click += async delegate
        {
            await Task.Delay(1);
        };
    }
}

public abstract class Base
{
    protected abstract void OnLoaded();

    public virtual void RunWithTheBaseSignature(string name)
    {
    }
}
