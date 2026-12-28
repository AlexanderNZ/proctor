// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

using Dapper;
using Microsoft.Data.SqlClient;
using Microsoft.EntityFrameworkCore;
using Neo4j.Driver;
using System.Collections.Generic;
using System.Data;
using System.Linq;
using System.Threading.Tasks;

namespace Example.Orders;

public class OrderService
{
    private readonly IOrderRepository _orders;
    private readonly CustomerRepo customers;
    private LineDao lines;
    private readonly IRepository<Invoice> invoices;
    private readonly Data.ShipmentRepository shipments;
    private readonly Repository<Note> notes;

    public IRefundRepository Refunds { get; }

    public async Task ForBody(List<int> ids)
    {
        for (var i = 0; i < ids.Count; i++)
        {
            await _orders.FindByIdAsync(ids[i]); // proctor: expect
        }
    }

    public async Task ForeachBody(List<int> ids)
    {
        foreach (var id in ids)
        {
            await this._orders.GetByIdAsync(id); // proctor: expect
        }
    }

    public async Task WhileBody(Queue<int> queue)
    {
        while (queue.Count > 0)
        {
            await customers.FetchByCodeAsync(queue.Dequeue()); // proctor: expect
        }
    }

    public async Task DoBody(Queue<int> queue)
    {
        do
        {
            await lines.LoadForAsync(queue.Dequeue()); // proctor: expect
        } while (queue.Count > 0);
    }

    public void BodyWithNoBraces(List<int> ids)
    {
        foreach (var id in ids) invoices.ReadOne(id); // proctor: expect
    }

    public async Task EachRepositoryMember(List<int> ids)
    {
        foreach (var id in ids)
        {
            await shipments.FindByOrderAsync(id); // proctor: expect
            await Refunds.FindAsync(id); // proctor: expect
            await this.Refunds.FindAsync(id); // proctor: expect
            await notes.FindAsync(id); // proctor: expect
        }
    }

    public async Task EachReadWord(List<int> ids)
    {
        foreach (var id in ids)
        {
            await _orders.FindAsync(id); // proctor: expect
            await _orders.FetchLinesAsync(id); // proctor: expect
            await _orders.LoadOneAsync(id); // proctor: expect
            await _orders.ReadTotalsAsync(id); // proctor: expect
            await _orders.QueryByStatusAsync(id); // proctor: expect
            await _orders.SearchAsync(id); // proctor: expect
            await _orders.ListForCustomerAsync(id); // proctor: expect
            await _orders.StreamAllAsync(id); // proctor: expect
            await _orders.CountAsync(id); // proctor: expect
            await _orders.ExistsAsync(id); // proctor: expect
            await _orders.GetAllAsync(id); // proctor: expect
            await _orders.GetOneByNumberAsync(id); // proctor: expect
            await _orders.findAsync(id); // proctor: expect
        }
    }

    public void ForEachLambda(List<int> ids)
    {
        ids.ForEach(id => _orders.FindById(id)); // proctor: expect
    }

    public void ForEachLambdaWithABlock(List<int> ids)
    {
        ids.ForEach(id =>
        {
            _orders.FindById(id); // proctor: expect
        });
    }

    public Task<Order[]> SelectLambda(List<int> ids)
    {
        return Task.WhenAll(ids.Select(id => _orders.FindByIdAsync(id))); // proctor: expect
    }

    public List<Line> SelectManyLambda(List<int> ids)
    {
        return ids.SelectMany(id => lines.ListForOrder(id)).ToList(); // proctor: expect
    }

    public List<Order> MethodGroupInSelect(List<int> ids)
    {
        return ids.Select(_orders.FindById).ToList(); // proctor: expect
    }

    public void MethodGroupInForEach(List<int> ids)
    {
        ids.ForEach(this._orders.FindById); // proctor: expect
    }

    public async Task LambdaInsideALoop(List<int> ids)
    {
        foreach (var id in ids)
        {
            await Retry(() => _orders.FindByIdAsync(id)); // proctor: expect
        }
    }

    public async Task ChainOverManyLines(List<int> ids)
    {
        foreach (var id in ids)
        {
            await _orders
                .FindByIdAsync(id) // proctor: expect
                .ConfigureAwait(false);
        }
    }

    public async Task NestedLoops(List<List<int>> groups)
    {
        foreach (var group in groups)
        {
            foreach (var id in group)
            {
                await _orders.FindByIdAsync(id); // proctor: expect
            }
        }
    }

    public async Task HeaderOfAnInnerLoop(List<int> customerIds)
    {
        foreach (var customer in customerIds)
        {
            foreach (var order in await _orders.FindByCustomerAsync(customer)) // proctor: expect
            {
                Handle(order);
            }
        }
    }
}

public class ReportService(IReportRepository reports)
{
    public async Task PrimaryConstructorParameter(List<int> ids)
    {
        foreach (var id in ids)
        {
            await reports.FindAsync(id); // proctor: expect
        }
    }
}

// Mark 2: the read calls of the database libraries. Each one counts because the file imports its
// library, and each runs once for each pass of a loop.
public class LibraryReads(AppDbContext db)
{
    public void AdoNetReads(List<int> ids, SqlCommand cmd)
    {
        foreach (var id in ids)
        {
            cmd.ExecuteReader(); // proctor: expect
            cmd.ExecuteScalar(); // proctor: expect
        }
    }

    public async Task AdoNetAsyncReads(List<int> ids, SqlCommand cmd)
    {
        foreach (var id in ids)
        {
            await cmd.ExecuteReaderAsync(); // proctor: expect
            await cmd.ExecuteScalarAsync(); // proctor: expect
        }
    }

    public async Task DapperReads(List<int> ids, IDbConnection conn)
    {
        foreach (var id in ids)
        {
            conn.Query("SELECT * FROM orders"); // proctor: expect
            conn.QueryFirst("SELECT * FROM orders"); // proctor: expect
            conn.QueryFirstOrDefault("SELECT * FROM orders"); // proctor: expect
            conn.QuerySingle("SELECT * FROM orders"); // proctor: expect
            conn.QuerySingleOrDefault("SELECT * FROM orders"); // proctor: expect
            conn.QueryMultiple("SELECT * FROM orders"); // proctor: expect
            conn.ExecuteScalar("SELECT COUNT(*) FROM orders"); // proctor: expect
            conn.ExecuteReader("SELECT * FROM orders"); // proctor: expect
            await conn.QueryAsync("SELECT * FROM orders"); // proctor: expect
            await conn.QueryFirstAsync("SELECT * FROM orders"); // proctor: expect
            await conn.QueryFirstOrDefaultAsync("SELECT * FROM orders"); // proctor: expect
            await conn.QuerySingleAsync("SELECT * FROM orders"); // proctor: expect
            await conn.QuerySingleOrDefaultAsync("SELECT * FROM orders"); // proctor: expect
            await conn.QueryMultipleAsync("SELECT * FROM orders"); // proctor: expect
            await conn.ExecuteScalarAsync("SELECT COUNT(*) FROM orders"); // proctor: expect
            await conn.ExecuteReaderAsync("SELECT * FROM orders"); // proctor: expect
            conn.Query<Order>("SELECT * FROM orders"); // proctor: expect
            await conn.QueryFirstOrDefaultAsync<Order>("SELECT * FROM orders WHERE id = @id", new { id }); // proctor: expect
        }
    }

    public async Task EfCoreReads(List<int> ids)
    {
        foreach (var id in ids)
        {
            await db.Orders.ToListAsync(); // proctor: expect
            await db.Orders.ToArrayAsync(); // proctor: expect
            await db.Orders.ToDictionaryAsync(o => o.Id); // proctor: expect
            await db.Orders.FirstAsync(); // proctor: expect
            await db.Orders.FirstOrDefaultAsync(); // proctor: expect
            await db.Orders.SingleAsync(); // proctor: expect
            await db.Orders.SingleOrDefaultAsync(); // proctor: expect
            await db.Orders.LastAsync(); // proctor: expect
            await db.Orders.LastOrDefaultAsync(); // proctor: expect
            await db.Orders.FindAsync(id); // proctor: expect
            await db.Orders.AnyAsync(); // proctor: expect
            await db.Orders.AllAsync(o => o.Open); // proctor: expect
            await db.Orders.CountAsync(); // proctor: expect
            await db.Orders.LongCountAsync(); // proctor: expect
            await db.Orders.SumAsync(o => o.Total); // proctor: expect
            await db.Orders.MinAsync(o => o.Total); // proctor: expect
            await db.Orders.MaxAsync(o => o.Total); // proctor: expect
            await db.Orders.AverageAsync(o => o.Total); // proctor: expect
            await db.Orders.Where(o => o.Id == id).LoadAsync(); // proctor: expect
        }
    }

    public async Task Neo4jReads(List<int> ids, IAsyncSession session, IDriver driver)
    {
        foreach (var id in ids)
        {
            await session.RunAsync("MATCH (o:Order) RETURN o"); // proctor: expect
            session.Run("MATCH (o:Order) RETURN o"); // proctor: expect
            await driver.ExecutableQuery("MATCH (o:Order) RETURN o").ExecuteAsync(); // proctor: expect
        }
    }

    // The two-statement form: the read is the call that runs the command, once.
    public void CreateThenRun(List<int> ids, SqlConnection conn)
    {
        foreach (var id in ids)
        {
            var cmd = new SqlCommand("SELECT * FROM orders WHERE id = @id", conn);
            using var reader = cmd.ExecuteReader(); // proctor: expect
        }
    }

    // A chain gives one finding, at its read, also over many lines.
    public async Task OneFindingForOneChain(List<int> ids)
    {
        foreach (var id in ids)
        {
            await db.Orders
                .FromSqlRaw("SELECT * FROM orders")
                .Where(o => o.Id == id)
                .ToListAsync(); // proctor: expect
        }
    }

    // A lock is a read, and `MATCH(..)` and `(SELECT ..)` start with a keyword.
    public async Task TextsThatAreReads(List<int> ids, IDbConnection conn, IAsyncSession session)
    {
        foreach (var id in ids)
        {
            conn.Query("SELECT * FROM orders WHERE id = 1 FOR UPDATE"); // proctor: expect
            conn.Query("SELECT * FROM orders WHERE id = 1 FOR NO KEY UPDATE"); // proctor: expect
            await session.RunAsync("MATCH(n:Person) RETURN n"); // proctor: expect
            await session.RunAsync("OPTIONAL MATCH (n:Person) RETURN n"); // proctor: expect
            conn.Query("(SELECT id FROM a) UNION (SELECT id FROM b)"); // proctor: expect
            conn.Query(@"with t as (select 1) select * from t"); // proctor: expect
            conn.Query("""SELECT * FROM orders"""); // proctor: expect
        }
    }

    public void InsideALambda(List<int> ids, IDbConnection conn)
    {
        ids.Select(id => conn.Query("SELECT * FROM orders")).ToList(); // proctor: expect
    }

    public void LimitOfOneRowIsNotAPage(List<int> ids, IDbConnection conn)
    {
        foreach (var id in ids)
        {
            conn.Query("SELECT * FROM orders LIMIT 1"); // proctor: expect
        }
    }
}
