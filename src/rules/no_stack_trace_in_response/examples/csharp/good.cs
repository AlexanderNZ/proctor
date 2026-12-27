// H1 no-stack-trace-in-response, in C#: code that the rule leaves alone.
using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.AspNetCore.Diagnostics;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;
using Microsoft.Extensions.Logging;

namespace Example.Orders.Web;

public class OrdersController : ControllerBase
{
    private readonly IOrders orders;
    private readonly ILogger<OrdersController> logger;

    public OrdersController(IOrders orders, ILogger<OrdersController> logger)
    {
        this.orders = orders;
        this.logger = logger;
    }

    // The message, a fixed text and a code are what a response may hold.

    public IActionResult Message(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return Problem(e.Message);
        }
    }

    public IActionResult FixedText(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            logger.LogError(e, "could not load the order");
            return Problem("could not load the order", statusCode: 500);
        }
    }

    // A stack form that goes to a log, and not to a response.

    public IActionResult ToTheLog(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            logger.LogError(e.ToString());
            Console.WriteLine(e.StackTrace);
            return Problem("could not load the order");
        }
    }

    // `Ok(e)`: what it writes depends on the serialiser, so it is not a finding.

    public IActionResult TheErrorItself(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return Ok(e);
        }
    }

    // A hole with a format or an alignment is not the bare error.

    public IActionResult AFormattedHole(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return BadRequest($"failed: {e.Message} {id,5}");
        }
    }

    // A stack form of a name that the catch did not bind.

    public IActionResult AnotherName(int id, InvalidOperationException other)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return Problem(other.ToString());
        }
    }

    // A response call outside the scope of the catch.

    public IActionResult TheResponseIsAfterTheCatch(int id)
    {
        string trace = null;
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            trace = e.StackTrace;
        }

        return Problem(trace);
    }

    public IActionResult TheCatchIsInsideTheResponse(int id)
    {
        return Problem(Run(() =>
        {
            try
            {
                return orders.Find(id).ToString();
            }
            catch (InvalidOperationException e)
            {
                return e.StackTrace;
            }
        }));
    }

    // A call that does not send an answer.

    public IActionResult NotAResponseCall(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            Record(e.ToString());
            return Problem("could not load the order");
        }
    }

    // A method with an exception parameter is a handler only when the parameter is declared as
    // `Exception`.

    public IActionResult AMethodWithAnotherType(InvalidOperationException e)
    {
        return Problem(e.ToString());
    }

    public IActionResult ALambdaWithNoDeclaredType()
    {
        Func<Exception, IActionResult> handle = e => Problem(e.ToString());
        return handle(new Exception("x"));
    }

    public IActionResult AMethodWithAParameterOfAnotherName(Exception e, Exception other)
    {
        return Problem(other.Message);
    }

    // The words in a comment and in a string: Problem(e.ToString()).

    public string Words()
    {
        return "Problem(e.ToString())";
    }
}

public class FixedExceptionHandler : IExceptionHandler
{
    public async ValueTask<bool> TryHandleAsync(HttpContext httpContext, Exception exception, CancellationToken cancellationToken)
    {
        await httpContext.Response.WriteAsJsonAsync(new { error = "could not handle the request" }, cancellationToken);
        return true;
    }
}
