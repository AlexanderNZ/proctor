// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace Example.Orders;

public class OrderService
{
    private readonly IOrderRepository _orders;
    private readonly Repository repository;
    private readonly OrderRepositoryFactory factories;

    // A read in the collection of a `foreach` runs once.
    public async Task ReadInTheCollection()
    {
        foreach (var order in await _orders.ListAllAsync())
        {
            Handle(order);
        }
    }

    // A read in a `while` condition is a cursor or a retry, and the header is out.
    public async Task ReadInTheWhileCondition(string token)
    {
        while (await _orders.ExistsByTokenAsync(token))
        {
            token = Next(token);
        }
    }

    // A read in the condition or the update of a `for` is in the header too.
    public void ReadInTheForHeader()
    {
        for (var n = _orders.CountAll(); n > 0; n = _orders.CountAll())
        {
            Shrink();
        }
    }

    // Writes in a loop are not reads.
    public async Task WritesInALoop(List<Order> batch)
    {
        foreach (var order in batch)
        {
            await _orders.AddAsync(order);
            await _orders.SaveAsync(order);
            await _orders.DeleteAsync(order);
        }
    }

    // A field of the bare type `Repository` is a git or a code-hosting repository.
    public void BareRepositoryType(List<string> refs)
    {
        foreach (var name in refs)
        {
            repository.FindRef(name);
        }
    }

    // A type that only starts like a repository's name is not one.
    public void TypeThatDoesNotEndWithTheWord(List<string> names)
    {
        foreach (var name in names)
        {
            factories.FindByName(name);
        }
    }

    // A local and a parameter with a repository's type are a test's fake or a value.
    public void LocalAndParameter(List<int> ids, IInvoiceRepository invoices)
    {
        IOrderRepository local = Make();
        foreach (var id in ids)
        {
            local.FindById(id);
            invoices.FindById(id);
        }
    }

    // `GetReference..` is not a read.
    public void References(List<int> ids)
    {
        foreach (var id in ids)
        {
            _orders.GetReferenceById(id);
        }
    }

    // A member of the field that is read, not called, and a method that does not read.
    public void NotAReadCall(List<int> ids)
    {
        foreach (var id in ids)
        {
            var count = _orders.Count;
            _orders.Attach(id);
        }
    }

    // A read before the loop, and its result used inside it.
    public async Task ReadBeforeTheLoop(List<int> ids)
    {
        var found = await _orders.FindAllAsync(ids);
        foreach (var id in ids)
        {
            Handle(found[id]);
        }
    }

    // A method group passed to a method that is not one that iterates.
    public void MethodGroupToAnotherMethod(List<int> ids, Dictionary<int, Order> cache)
    {
        foreach (var id in ids)
        {
            cache.GetOrAdd(id, _orders.FindById);
        }
    }

    // A lambda passed to a method that is not one that iterates.
    public Task<Order> LambdaToAnotherMethod(int id)
    {
        return Retry(() => _orders.FindByIdAsync(id));
    }

    // LINQ's `Where` is not one of the methods that iterate in this rule.
    public List<int> WhereLambda(List<int> ids)
    {
        return ids.Where(id => _orders.ExistsById(id)).ToList();
    }

    // A read outside any loop.
    public Task<Order> One(int id)
    {
        return _orders.FindByIdAsync(id);
    }
}

// A parameter of a method is not a parameter of a primary constructor.
public class ReportService
{
    public async Task Run(IReportRepository reports, List<int> ids)
    {
        foreach (var id in ids)
        {
            await reports.FindAsync(id);
        }
    }
}
