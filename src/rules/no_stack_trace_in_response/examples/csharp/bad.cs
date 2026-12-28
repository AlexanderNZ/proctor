// H1 no-stack-trace-in-response, in C#: the stack form of a caught error inside a response call.
// Each line that must be flagged ends with the expect marker. The marker is on the line where the
// stack form starts.
using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.AspNetCore.Diagnostics;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;

namespace Example.Orders.Web;

public class OrdersController : ControllerBase
{
    private readonly IOrders orders;

    public OrdersController(IOrders orders)
    {
        this.orders = orders;
    }

    // The stack forms of the design.

    public IActionResult ToStringOfTheError(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return Problem(e.ToString()); // proctor: expect
        }
    }

    public IActionResult StackTraceOfTheError(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return StatusCode(500, e.StackTrace); // proctor: expect
        }
    }

    public IActionResult StackTraceOfAnInnerError(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return StatusCode(500, e.InnerException.StackTrace); // proctor: expect
        }
    }

    public IActionResult StackTraceOfTheSecondInnerError(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return StatusCode(500, e.InnerException.InnerException.StackTrace); // proctor: expect
        }
    }

    public IActionResult TheErrorInAHole(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException e)
        {
            return BadRequest($"failed: {e}"); // proctor: expect
        }
    }

    // The response calls of the design.

    public IActionResult BadRequestWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return BadRequest(ex.StackTrace); // proctor: expect
        }
    }

    public IActionResult ValidationProblemWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return ValidationProblem(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult JsonWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return new JsonResult(new { trace = ex.StackTrace }); // proctor: expect
        }
    }

    public IActionResult JsonHelperWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return Json(new { trace = ex.StackTrace }); // proctor: expect
        }
    }

    public IActionResult ContentWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return Content(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult ConflictWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return Conflict(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult NotFoundWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return NotFound(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult UnprocessableWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return UnprocessableEntity(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult OkWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return this.Ok(new { trace = ex.StackTrace }); // proctor: expect
        }
    }

    public IActionResult ObjectResultWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return new ObjectResult(ex.ToString()) { StatusCode = 500 }; // proctor: expect
        }
    }

    public IActionResult ObjectResultInitializer(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return new ObjectResult(null) { StatusCode = 500, Value = ex.StackTrace }; // proctor: expect
        }
    }

    public IActionResult ContentResultWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return new ContentResult { Content = ex.ToString(), StatusCode = 500 }; // proctor: expect
        }
    }

    public IActionResult ProblemDetailsWithTheTrace(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            var details = new ProblemDetails { Detail = ex.ToString() }; // proctor: expect
            return new ObjectResult(details);
        }
    }

    public async Task WriteTheTrace(HttpContext context, int id)
    {
        try
        {
            await context.Response.WriteAsync(orders.Find(id).ToString());
        }
        catch (InvalidOperationException ex)
        {
            await context.Response.WriteAsync(ex.StackTrace); // proctor: expect
        }
    }

    public async Task WriteTheTraceAsJson(HttpContext context, int id)
    {
        try
        {
            await context.Response.WriteAsJsonAsync(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            await context.Response.WriteAsJsonAsync(new { trace = ex.StackTrace }); // proctor: expect
        }
    }

    // Minimal APIs.

    public static IResult ResultsProblem(IOrders orders, int id)
    {
        try
        {
            return Results.Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return Results.Problem(detail: ex.ToString()); // proctor: expect
        }
    }

    public static IResult TypedResultsProblem(IOrders orders, int id)
    {
        try
        {
            return TypedResults.Ok(orders.Find(id));
        }
        catch (InvalidOperationException ex)
        {
            return TypedResults.Json(new { trace = ex.StackTrace }); // proctor: expect
        }
    }

    // The kinds of caught error.

    public IActionResult CatchWithAFilter(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (Exception ex) when (id > 0)
        {
            return Problem(ex.ToString()); // proctor: expect
        }
    }

    public IActionResult NestedCatch(int id)
    {
        try
        {
            return Ok(orders.Find(id));
        }
        catch (InvalidOperationException outer)
        {
            try
            {
                orders.Rollback(id);
            }
            catch (InvalidOperationException inner)
            {
                return Problem(outer.ToString()); // proctor: expect
            }

            return null;
        }
    }
}

public class StackExceptionHandler : IExceptionHandler
{
    public async ValueTask<bool> TryHandleAsync(HttpContext httpContext, Exception exception, CancellationToken cancellationToken)
    {
        await httpContext.Response.WriteAsJsonAsync(new { trace = exception.StackTrace }, cancellationToken); // proctor: expect
        return true;
    }
}

public static class Handlers
{
    public static Func<System.Exception, IResult> BySystemName = (System.Exception ex) => Results.Problem(ex.ToString()); // proctor: expect

    public static Func<Exception, IResult> ByLambda = (Exception failure) => Results.Problem(detail: failure.StackTrace); // proctor: expect

    public static IResult ByGlobalName(global::System.Exception failure)
    {
        return Results.Problem(failure.ToString()); // proctor: expect
    }

    public static IResult ByLocalFunction()
    {
        IResult Handle(Exception failure) => Results.Problem(failure.ToString()); // proctor: expect
        return Handle(new Exception("x"));
    }
}
