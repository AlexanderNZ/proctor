# no-stack-trace-in-response (H1)

A response carries an error's stack trace or full text, which tells the caller how the server is built.

## What it catches

Inside a `catch` or an error handler, the caught error's stack trace or full text goes into a response. It is a rule of the `http` pack, in Java, TypeScript, TSX, C# and Rust. Rust has a narrower form (below), because Rust has no `catch` and no stack trace unless the code captures one.

A **stack form** of the caught error `e` must be in an argument of a **response call** (at any depth, as in `json({ stack: e.stack })`), and the response call must be inside the scope where `e` is caught.

**The caught error** is:

| Language | The caught error is |
|---|---|
| Java | the name a `catch` binds; a parameter of a method annotated `@ExceptionHandler` whose type is `Throwable` or ends in `Exception` or `Error` |
| C# | the name a `catch` binds; a parameter of a method, local function or lambda declared as `Exception`, `System.Exception` or `global::System.Exception` (as `IExceptionHandler.TryHandleAsync` has) |
| TypeScript and TSX | the name a `catch` binds; the first parameter of a callback passed to `.catch(..)`; the first parameter of a function with exactly four parameters (an Express error middleware, `(err, req, res, next)`); the first parameter of a callback passed to `setErrorHandler(..)` (Fastify); the first parameter of a method named `catch` in a class decorated `@Catch(..)` (a NestJS exception filter) |
| Rust | no name: the places in the Rust row below |

**The stack forms and the response calls:**

| Language | Stack forms of `e` | Response calls |
|---|---|---|
| Java | `e.getStackTrace()`; `ExceptionUtils.getStackTrace(e)` and `getFullStackTrace(e)` (Commons Lang); `Throwables.getStackTraceAsString(e)` (Guava); and `e.printStackTrace(w)` where `w` holds a call of `getWriter()` or `getOutputStream()`, which is the response call by itself | a chain from `ResponseEntity` that reaches `.body(..)`; `ResponseEntity.ok(..)`; `new ResponseEntity<>(..)`; `ProblemDetail.forStatusAndDetail(..)`; `.setDetail(..)`; `new ResponseStatusException(..)`; `.write(..)`, `.print(..)` or `.println(..)` on a call of `getWriter()`; `.sendError(..)`; a JAX-RS chain from `Response` that reaches `.entity(..)` |
| Java, the bare `e` | `e` itself, because Jackson writes a `Throwable`'s `stackTrace` when it writes a body. It counts only when `e` is the whole argument, or an argument of `Map.of(..)`, `Map.entry(..)`, `List.of(..)` or `Collections.singletonMap(..)` that is the whole argument | only the calls that write a body as JSON: `.body(..)`, `ResponseEntity.ok(..)`, the first argument of `new ResponseEntity<>(..)`, and JAX-RS `.entity(..)` |
| C# | `e.StackTrace`, also further down a chain from `e` (`e.InnerException.StackTrace`, up to two `InnerException` reads); `e.ToString()`; `e` alone in an interpolation hole (`$"{e}"`), which calls `ToString()` | a call of `Ok`, `BadRequest`, `StatusCode`, `Problem`, `ValidationProblem`, `Json`, `Content`, `Conflict`, `NotFound`, `UnprocessableEntity` (also as `this.Ok(..)`); any call on `Results` or `TypedResults`; `new ObjectResult(..)`, `ContentResult`, `JsonResult`, `ProblemDetails`, with their initialisers; `.Response.WriteAsync(..)`, `.Response.WriteAsJsonAsync(..)` |
| TypeScript and TSX | `e.stack`, `e?.stack`, `e!.stack`, `(e as T).stack`, `(e as T)?.stack`, and in TypeScript only `(<T>e).stack` (in a `.tsx` file `<T>` opens JSX, so the form can't be written there) | on a receiver named `res`, `response` or `reply`, also after `.status(..)` or `.code(..)`: `send`, `json`, `jsonp`, `end`, `write`, `render`; `ctx.body = ..`; `new Response(..)`, `Response.json(..)`, `NextResponse.json(..)` |
| Rust | a `.backtrace()` call; a string in a macro that holds a Debug placeholder (`{:?}`, `{:#?}`, `{e:?}`). It catches `format!("{e:?}")` and a `format!` inside `json!({ .. })` alike | a tuple whose first element is a path that starts with `StatusCode::`; a call of `Json(..)` or `Html(..)`; a chain from `HttpResponse::<name>()` that reaches `.body(..)` or `.json(..)`. The response must be in a `match` arm whose pattern is `Err(..)`, the block of an `if let Err(..)`, a closure passed to `.map_err(..)` or `.unwrap_or_else(..)`, or a function of an `impl IntoResponse for ..` or `impl ResponseError for ..` block |

**Not flagged:**

- the error's message (`e.getMessage()`, `e.Message`, `e.message`);
- Java's `e.toString()`, and TypeScript's `String(e)` and `${e}`, which hold the type and the message but no stack;
- Rust's Display (`{}`, `{e}`, `e.to_string()`);
- a stack form written to a log, also `System.out.println(ExceptionUtils.getStackTrace(e))`, since `println` counts only on a call of `getWriter()`;
- a stack form inside a response call outside the scope of the `catch`;
- Java's `e` as the cause of `new ResponseStatusException(status, "could not save", e)`, `e` in `response.getWriter().print(e)`, and `e` as the receiver in `ResponseEntity.ok(Map.of("error", e.getMessage()))`;
- TypeScript's `res.json(e)`: a plain `Error`'s stack isn't an own enumerable property, so it serialises as `{}`.

A finding starts at the stack form, and its fingerprint holds the stack form's text. An `allow` goes on the line before it. In Rust, the stack form is the string that holds the Debug placeholder, or the `.backtrace()` call.

**C1 and H1 on one `catch`.** `catch (Exception e) { return Problem(e.ToString()); }` gets two findings. C1 `no-catch-all` says the `catch` takes every error, and H1 says the response leaks it. Each says a true thing, and the fix of one doesn't fix the other. An `allow` that names one covers that one only.

## Why it matters

When a `catch` sends the caught error's stack trace to the caller, anyone who can make the endpoint fail can read how the server is built. A TypeScript `err.stack` holds the message, which can be the text of a failed query, and the frames, with the server's file paths. Java's `getStackTrace()` holds the class, method, file name and line of each frame: the code's layout and the libraries it runs on. C#'s `ToString()` holds the type, the message, every inner exception and the frames. An `anyhow` error's Debug text in Rust holds the chain of causes, and a backtrace when one was captured.

*Patterns for API Design* (Zdun et al., "Pattern: ERROR REPORT, When and Why to Apply") asks: "When did you last see a SQL exception with full server-side stack trace in a Web page?" It says error reports "must not unveil any provider-side implementation details for security and data privacy reasons", and its Discussion says why: "such revealing of detailed information about system internals opens up attack vectors". *Software Architect's Handbook* (Ingeno, "Exception management") says the same of exceptions in general: "When logging and communicating exception details, sensitive information should not be revealed."

A message, an error code and a correlation id are never flagged: "ERROR REPORTS state what happened when and where but also have to make sure not to disclose provider-side implementation details." The books name no case where a stack trace belongs in a response.

The rule is keyed on the response calls, not on a layer of the layer map. The web layer writes stack traces to its log all the time, and that is the right place for them, so a layer alone cannot tell a log call from a response. The response list can, and it also finds a leak in a file that no layer holds, such as the `main` that wires an error middleware. A repository with no layer map gets the rule.

## False alarms and what to do

- **A handler that runs only in development,** inside `if (isDevelopment)` or behind a flag. Answer: the framework's own development error page (ASP.NET's developer exception page, or Express's default handler, which shows the stack only outside production), or an `allow` that says so. The rule does not look at the `if`: `if (debug)` is true in production more often than anyone means it to be.
- **An internal tool whose callers are its developers.** Answer: an `allow` with the reason.
- **TypeScript: a receiver named `res`, `response` or `reply` that isn't an HTTP response,** such as a file stream. Answer: a name that says what it is.
- **Rust: a Debug placeholder of something other than the error,** such as an id, in a response inside an `Err(..)` arm, or in the `into_response` of an `impl IntoResponse` for a type that isn't an error, such as a page or a report. The rule cannot tie a Debug placeholder to the error, because the content of a macro is loose tokens. Answer: Display, or an `allow`.

## What it misses, by design

- **The stack trace in a variable first:** Java's `e.printStackTrace(new PrintWriter(sw))` and then `.body(sw.toString())`, or `var trace = e.StackTrace;` and then `Problem(trace)`. A pattern reads one expression.
- **A helper that builds the response:** `return errorResponse(e);`. The helper doesn't see a caught name.
- **A response built after the `catch`,** from a value the `catch` stored.
- **Response calls not in the list:** NestJS's `throw new InternalServerErrorException(err.stack)`, Hono's `c.json(..)`, a framework's own result types.
- **C#: an error read from a context:** `context.Exception.StackTrace` in an exception filter, or the `Error` of `IExceptionHandlerFeature`. Neither is a caught name or an `Exception` parameter.
- **C#: `Ok(e)`,** the error itself as the body. What it writes depends on the serialiser.
- **TypeScript: `util.inspect(e)`,** which holds the stack.
- **Rust: `{:#}`,** which writes the chain of causes, and any form inside a `json!` that isn't a Debug placeholder, such as an `e.backtrace()` call written inside the macro.
- **Server configuration that turns stack traces on,** such as Spring's `server.error.include-stacktrace`. It isn't code.
