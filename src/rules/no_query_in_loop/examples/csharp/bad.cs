// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

using System.Collections.Generic;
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
