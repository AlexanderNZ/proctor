// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

using Dapper;
using Microsoft.EntityFrameworkCore;
using System.Collections.Generic;
using System.Data;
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
            await reports.FindByIdAsync(id);
        }
    }
}

// Mark 2: the read calls of the database libraries. This file imports ADO.NET (`System.Data`),
// Dapper and EF Core, and does not import the Neo4j driver.
public class LibraryReads(AppDbContext db)
{
    // A read in the collection of a `foreach` runs once, and a `while` condition is a cursor.
    public async Task ReadInTheCollection(IDbConnection conn, IDataReader reader)
    {
        foreach (var order in await db.Orders.ToListAsync())
        {
            Handle(order);
        }
        foreach (var row in conn.Query("SELECT * FROM orders"))
        {
            Handle(row);
        }
    }

    // A command made in a loop is not a read: the call that runs it is outside the loop.
    public void CreateInTheLoop(List<int> ids, IDbConnection conn)
    {
        IDbCommand cmd = null;
        foreach (var id in ids)
        {
            cmd = new SqlCommand("SELECT * FROM orders WHERE id = @id", conn);
        }
        var reader = cmd.ExecuteReader();
    }

    // Writes in a loop are not reads, whatever the name of the call.
    public async Task WritesInALoop(List<int> ids, IDbConnection conn, IDbCommand cmd)
    {
        foreach (var id in ids)
        {
            cmd.ExecuteNonQuery();
            conn.Execute("UPDATE orders SET seen = 1");
            conn.Query("WITH t AS (SELECT 1) DELETE FROM orders");
            conn.Query("INSERT INTO orders VALUES (1) RETURNING id");
            new SqlCommand("INSERT INTO orders VALUES (1); SELECT SCOPE_IDENTITY()", conn).ExecuteScalar();
            await db.Orders.FromSqlRaw("UPDATE orders SET seen = 1").ToListAsync();
            await db.SaveChangesAsync();
            db.Orders.Add(order);
        }
    }

    // A page at a time is the right way to walk a large table.
    public async Task PageForms(IDbConnection conn, int size)
    {
        for (var page = 0; page < 10; page++)
        {
            await db.Orders.Skip(page * size).Take(size).ToListAsync();
            await db.Orders
                .OrderBy(o => o.Id)
                .Skip(page * size)
                .Take(size)
                .ToListAsync();
            conn.Query("SELECT * FROM orders LIMIT @size OFFSET @skip", new { size, skip = page * size });
            conn.Query("SELECT * FROM orders LIMIT @size");
            conn.Query(@"SELECT * FROM orders ORDER BY id OFFSET @skip ROWS FETCH NEXT @size ROWS ONLY");
        }
    }

    // The Neo4j driver is not imported in this file, so `RunAsync` is any other method.
    public async Task NoImportNoRead(List<int> ids, ISession session, IDriver driver)
    {
        foreach (var id in ids)
        {
            await session.RunAsync("MATCH (o:Order) RETURN o");
            await driver.ExecutableQuery("MATCH (o:Order) RETURN o").ExecuteAsync();
        }
    }

    // `Task.Run(..)` is not a read, and the LINQ methods with no `Async` are missed by design.
    public void OtherCalls(List<int> ids)
    {
        foreach (var id in ids)
        {
            Task.Run(() => Work(id));
            db.Orders.ToList();
            db.Orders.First();
        }
    }

    // A read before the loop, and its result used inside it.
    public async Task ReadBeforeTheLoop(List<int> ids)
    {
        var found = await db.Orders.Where(o => ids.Contains(o.Id)).ToListAsync();
        foreach (var id in ids)
        {
            Handle(found[id]);
        }
    }

    // A read outside any loop.
    public Task<Order> One(int id) => db.Orders.FirstAsync(o => o.Id == id);
}
