// Code that F7 no-sleep-to-wait must flag. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.

using System.Threading;
using System.Threading.Tasks;

class Bad
{
    void WaitsForTheServer()
    {
        Thread.Sleep(2000); // proctor: expect
    }

    async Task WaitsWithADelay()
    {
        await Task.Delay(1000); // proctor: expect
    }

    async Task WaitsWithADelayAndAToken(CancellationToken token)
    {
        await Task.Delay(TimeSpan.FromSeconds(1), token); // proctor: expect
    }

    void PollsUntilTheServerIsUp()
    {
        while (!ServerIsUp())
        {
            Thread.Sleep(100); // proctor: expect
        }
    }

    void StartsOnTheFirstLineOfALongCall()
    {
        Thread.Sleep( // proctor: expect
            2000);
    }

    // A false alarm, on record: the delay is kept in a variable and then raced,
    // and a pattern cannot follow the variable.
    async Task RacesAStoredDelay(Task work, TimeSpan limit)
    {
        var delay = Task.Delay(limit); // proctor: expect
        await Task.WhenAny(work, delay);
    }

    [Fact]
    async Task ATestWaitsForTheServerToStart()
    {
        StartServer();
        await Task.Delay(3000); // proctor: expect
        Assert.True(ServerIsUp());
    }
}
