// Code that F7 no-sleep-to-wait must leave alone. This file is test data: it is
// not compiled.

using System.Threading;
using System.Threading.Tasks;

class Good
{
    async Task GivesUpAfterALimit(Task work, TimeSpan limit)
    {
        await Task.WhenAny(work, Task.Delay(limit));
    }

    async Task GivesUpAfterALimitWithTheDelayFirst(Task work, TimeSpan limit)
    {
        await Task.WhenAny(Task.Delay(limit), work);
    }

    async Task WaitsForEveryTask(Task first, Task second)
    {
        await Task.WhenAll(first, second);
    }

    async Task WaitsForTheSignal(SemaphoreSlim ready)
    {
        await ready.WaitAsync();
    }

    void WaitsForAThreadToFinish(Thread worker)
    {
        worker.Join();
    }

    void AMethodThatIsNamedSleep(RateLimiter limiter)
    {
        limiter.Sleep();
    }

    string MentionsAPauseInText()
    {
        // Thread.Sleep(1000) is only a comment here.
        return "Thread.Sleep(1000) is only text here";
    }
}
