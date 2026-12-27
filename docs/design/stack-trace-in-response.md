# Design: a stack trace in a response (H1)

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency.

When a `catch` sends the caught error's stack trace to the caller, anyone who can make the endpoint fail can read how the server is built. This design adds one rule for it, H1 `no-stack-trace-in-response`. The rule finds a stack form of a caught error inside a response call. It goes in a new pack, `http`, at `required`.

The research proposed keying H1 on a `web` layer of the layer map. This design keys it on a list of response calls instead (§ Why response calls, and not a layer). The layer-keyed rule from the same research is in [a layer's role, and M1](layer-keyed-rules.md).

## The problem

An agent debugging a failing endpoint writes `res.status(500).json({ error: err.message, stack: err.stack })`. The next run shows it what broke. The fix works, and the line ships. Now every caller who can make the endpoint fail can read the stack. What that holds depends on the language:

- **TypeScript:** `err.stack` starts with the message, so it holds the message, which can be the text of a failed query. Then it lists the frames, with the server's file paths.
- **Java:** `getStackTrace()` holds the frames: class, method, file name and line. That's the code's layout and the libraries it runs on.
- **C#:** `ToString()` holds the type, the message, every inner exception and the frames. `StackTrace` holds the frames, with file paths and lines when the symbol files are deployed.
- **Rust:** an `anyhow` error's Debug text holds the chain of causes, and a backtrace when one was captured.

*Patterns for API Design* (Zdun et al., "Pattern: ERROR REPORT, When and Why to Apply") asks:

> When did you last see a SQL exception with full server-side stack trace in a Web page?

and says error reports

> must not unveil any provider-side implementation details for security and data privacy reasons.

The same pattern's Discussion says why: "such revealing of detailed information about system internals opens up attack vectors". *Software Architect's Handbook* (Ingeno, "Exception management") says the same of exceptions in general: "When logging and communicating exception details, sensitive information should not be revealed."

## Before and after

**Before.** A stack trace in a response is a finding of no rule.

**After.** In a repository with the `http` pack on:

```
src/main/java/com/example/orders/web/OrderController.java:61:52: required H1[no-stack-trace-in-response] this response sends an error's stack trace or full text to the caller; fix: send a fixed message and an error code, and write the stack trace to the log
src/routes/orders.ts:27:45: required H1[no-stack-trace-in-response] this response sends an error's stack trace or full text to the caller; fix: send a fixed message and an error code, and write the stack trace to the log
```

## H1 `no-stack-trace-in-response`

**The rule in one line:** inside a `catch` or an error handler, the caught error's stack trace or full text goes into a response. Recommended level: `required`. Pack: `http`, a new pack, at edition 1 (§ The `http` pack). Languages: Java, TypeScript, TSX, C# and Rust (Rust in a narrower form, below).

### Why response calls, and not a layer

The research proposed keying H1 on a layer named `web`. Weighed against a list of response calls:

| | Keyed on a `web` layer | Keyed on response calls |
|---|---|---|
| Needs from the repository | a layer map, and a `web` role ([a layer's role](layer-keyed-rules.md)) | nothing |
| Inside the web layer, tells `logger.error(ex.ToString())` from `return Problem(ex.ToString())` | no | yes |
| A leak in a file in no layer (the `main` that wires an error middleware, a router file) | missed | found |
| A repository with no layer map | gets nothing | gets the rule |

The first row decides it. The web layer writes stack traces to its log all the time, and that's the right place for them. So a layer alone can't be the rule: it still needs the response list to tell a log call from a response. Once the list is there, the layer only takes findings away, and the ones it takes away are real leaks in files the map leaves out. A layer would add a need and remove true findings. So H1 is a plain pattern rule.

### The caught error

| Language | The caught error is |
|---|---|
| Java | the name a `catch` binds; a parameter of a method annotated `@ExceptionHandler` whose type is `Throwable` or ends in `Exception` or `Error` |
| C# | the name a `catch` binds; a parameter of a method or lambda declared as `Exception`, `System.Exception` or `global::System.Exception` (as `IExceptionHandler.TryHandleAsync` has) |
| TypeScript and TSX | the name a `catch` binds; the first parameter of a callback passed to `.catch(..)`; the first parameter of a function with exactly four parameters (an Express error middleware, `(err, req, res, next)`); the first parameter of a callback passed to `setErrorHandler(..)` (Fastify); the first parameter of a method named `catch` in a class decorated `@Catch(..)` (a NestJS exception filter) |
| Rust | no name: the places in the Rust row below |

### Flagged and not flagged

A **stack form** of the caught error `e` is in an argument of a **response call** (at any depth, as in `json({ stack: e.stack })`), and the response call is inside the scope where `e` is caught. Java's bare `e` is the one form with a narrower place (the second row).

| Language | Stack forms of `e` | Response calls |
|---|---|---|
| Java | `e.getStackTrace()`; `ExceptionUtils.getStackTrace(e)` and `getFullStackTrace(e)` (Commons Lang); `Throwables.getStackTraceAsString(e)` (Guava); and `e.printStackTrace(w)` where `w` holds a call of `getWriter()` or `getOutputStream()` at any depth (`response.getWriter()`, `new PrintWriter(response.getOutputStream())`), which is the response call by itself | a chain from `ResponseEntity` that reaches `.body(..)`; `ResponseEntity.ok(..)`; `new ResponseEntity<>(..)`; `ProblemDetail.forStatusAndDetail(..)`; `.setDetail(..)`; `new ResponseStatusException(..)`; `.write(..)`, `.print(..)` or `.println(..)` on a call of `getWriter()`; `.sendError(..)`; a JAX-RS chain from `Response` that reaches `.entity(..)` |
| Java, the bare `e` | `e` itself, because Jackson writes a `Throwable`'s `stackTrace` when it writes a body. It counts only when `e` is the whole argument, or the whole argument of `Map.of(..)`, `Map.entry(..)`, `List.of(..)` or `Collections.singletonMap(..)` in that position | only the calls that write a body as JSON: `.body(..)`, `ResponseEntity.ok(..)`, the first argument of `new ResponseEntity<>(..)`, and JAX-RS `.entity(..)`. Never `ResponseStatusException`, where `e` is the cause and isn't sent, nor `sendError` or a writer's `print`, which write `e.toString()` |
| C# | `e.StackTrace`, also further down a chain from `e` (`e.InnerException.StackTrace`); `e.ToString()`; `e` alone in an interpolation hole (`$"{e}"`), which calls `ToString()` | a call of `Ok`, `BadRequest`, `StatusCode`, `Problem`, `ValidationProblem`, `Json`, `Content`, `Conflict`, `NotFound`, `UnprocessableEntity`; any call on `Results` or `TypedResults`; `new ObjectResult(..)`, `ContentResult`, `JsonResult`, `ProblemDetails`, with their initialisers; `.Response.WriteAsync(..)`, `.Response.WriteAsJsonAsync(..)` |
| TypeScript and TSX | `e.stack`, `e?.stack`, `e!.stack`, `(e as T).stack`, `(e as T)?.stack`, and in TypeScript only `(<T>e).stack` (in a `.tsx` file `<T>` opens JSX, so the form can't be written there). Under `strict`, a caught `e` is `unknown`, so the cast is the common form | on a receiver named `res`, `response` or `reply`, also after `.status(..)` or `.code(..)`: `send`, `json`, `jsonp`, `end`, `write`, `render`; `ctx.body = ..`; `new Response(..)`, `Response.json(..)`, `NextResponse.json(..)` |
| Rust | a `.backtrace()` call; a macro whose text holds a Debug placeholder (`{:?}`, `{:#?}`, `{e:?}`). Reading the macro's text catches `format!("{e:?}")` and a `format!` inside `json!({ .. })` alike | a tuple whose first element is a path that starts with `StatusCode::`; a call of `Json(..)` or `Html(..)`; a chain from `HttpResponse::<name>()` that reaches `.body(..)` or `.json(..)`. The response must be in a `match` arm whose pattern is `Err(..)`, an `if let Err(..)`, a closure passed to `.map_err(..)` or `.unwrap_or_else(..)`, or a function of an `impl IntoResponse for ..` or `impl ResponseError for ..` block |

**Not flagged:**

- the error's message (`e.getMessage()`, `e.Message`, `e.message`);
- Java's `e.toString()`, and TypeScript's `String(e)` and `${e}`, which hold the type and the message but no stack;
- Rust's Display (`{}`, `{e}`, `e.to_string()`);
- a stack form written to a log, also `System.out.println(ExceptionUtils.getStackTrace(e))`, since `println` counts only on a call of `getWriter()`;
- a stack form inside a response call outside the scope of the `catch`;
- Java's `e` as the cause of `new ResponseStatusException(status, "could not save", e)`, `e` in `response.getWriter().print(e)`, and `e` as the receiver in `ResponseEntity.ok(Map.of("error", e.getMessage()))`;
- TypeScript's `res.json(e)`: a plain `Error`'s stack isn't an own enumerable property, so it serialises as `{}`.

A finding starts at the stack form, and its fingerprint holds the stack form's text. An `allow` goes on the line before it.

**The exact shape, for the YAML.** The rule matches the stack form. In Java, C# and TypeScript, the stack form binds `$E` first (`$E.getStackTrace()`, `$E.StackTrace`, `$E.stack`, and the cast and optional forms), then has to be `inside` a response call (`stopBy: end`), which is `inside` a `catch` clause or handler whose binding is `$E` (`stopBy: end`). F2's YAML binds a name and checks it in a later part of an `all` in the same way. In Rust the macro text is matched with a `regex`, since a macro's content is loose tokens (limits-flags-and-sleeps.md, "One miss that applies to every rule"). TypeScript and TSX share one YAML, except the angle-bracket cast `(<T>e).stack`: the TSX grammar has no node for it, so it goes in a part of the YAML that only TypeScript reads (from general knowledge of the grammars).

**Why Rust has a narrower form.** Rust has no `catch` and no stack trace on an error unless the code captures one. An error reaches a response in an `Err(..)` arm or in the one `IntoResponse` or `ResponseError` impl of an error type, so those are the places. The Display text of an error usually holds its message too, and H1 lets Display pass, as it lets the message pass in the other languages. What Debug adds is what the books warn about: `anyhow`'s Debug text is the whole chain of causes and the backtrace, and a derived Debug spells out the error's inner structure. What the pattern can't do is tie the Debug placeholder to the error, because the macro's content is tokens. Any Debug placeholder in a response in those places counts. That's the false alarm named below. The rule's words say "an error's stack trace or full text", not "the caught error's", so they stay true of the Rust form.

**Words.**

- Summary: "a response carries an error's stack trace or full text, which tells the caller how the server is built".
- Message: "this response sends an error's stack trace or full text to the caller". Fix: "send a fixed message and an error code, and write the stack trace to the log".
- Agent message: "this response sends an error's stack trace or full text to the caller, who can read the server's internals from it". Agent fix: "send a fixed message, an error code and a correlation id, and write the stack trace to the log; if this response only runs in development, say so in your report".

**Allowed, from the books.** Zdun names what an error report may hold: "ERROR REPORTS state what happened when and where but also have to make sure not to disclose provider-side implementation details." So a message, an error code and a correlation id are never flagged. The books name no case where a stack trace belongs in a response.

**False alarms, named:**

- **A handler that runs only in development,** inside `if (isDevelopment)` or behind a flag. The answer is the framework's own development error page (ASP.NET's developer exception page, or Express's default handler, which shows the stack only outside production), or an `allow` that says so. The pattern doesn't look at the `if`: a check of a word in a condition is a heuristic, and `if (debug)` is true in production more often than anyone means it to be.
- **An internal tool whose callers are its developers.** The answer is an `allow` with the reason.
- **TypeScript: a receiver named `res`, `response` or `reply` that isn't an HTTP response,** such as a file stream. The answer is a name that says what it is.
- **Rust: a Debug placeholder of something other than the error,** such as an id, in a response inside an `Err(..)` arm, or in the `into_response` of an `impl IntoResponse` for a type that isn't an error, such as a page or a report. The answer is Display, or an `allow`.

**Missed, by design:**

- **The stack trace in a variable first:** Java's `e.printStackTrace(new PrintWriter(sw))` and then `.body(sw.toString())`, or `var trace = e.StackTrace;` and then `Problem(trace)`. A pattern reads one expression.
- **A helper that builds the response:** `return errorResponse(e);`. The helper doesn't see a caught name.
- **A response built after the `catch`,** from a value the `catch` stored.
- **Response calls not in the list:** NestJS's `throw new InternalServerErrorException(err.stack)`, Hono's `c.json(..)`, a framework's own result types.
- **C#: an error read from a context:** `context.Exception.StackTrace` in an exception filter, or the `Error` of `IExceptionHandlerFeature`. Neither is a caught name or an `Exception` parameter.
- **C#: `Ok(e)`,** the error itself as the body. What it writes depends on the serialiser, so it isn't flagged.
- **TypeScript: `util.inspect(e)`,** which holds the stack.
- **Rust: `{:#}`,** which writes the chain of causes, and any form inside a `json!` that isn't a Debug placeholder.
- **Server configuration that turns stack traces on,** such as Spring's `server.error.include-stacktrace`. It isn't code.

**C1 and H1 on one `catch`.** `catch (Exception e) { return Problem(e.ToString()); }` gets two findings. C1 `no-catch-all` says the `catch` takes every error, and H1 says the response leaks it. Each says a true thing, and the fix of one doesn't fix the other. An `allow` that names one covers that one only, as with R1 and C1 ([a catch of every error](catch-all.md)).

**Existing linters** (from general knowledge): CodeQL's `java/stack-trace-exposure`, `js/stack-trace-exposure` and `cs/information-exposure-through-exception` find the same leak by following data, so they see the variable and the helper that H1 misses, and need a build and a database. SonarQube's S4507 flags debug features left on. No common rule for Rust.

## The `http` pack

| Pack | For | Needs from the repository | Rules |
|---|---|---|---|
| `http` | a repository that serves HTTP responses: an API or pages | nothing | H1 (edition 1) |

**The test for `core`.** The one sentence that every book-rules design uses: "`core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack." A subject in most code is errors, loops, waits, function signatures. That's the test [data access](data-access.md) applies to its `database` pack: in `core`, every repository with no database would meet its rules on trial, "with a note on every run until someone reviews it, for rules that can never find anything there". H1's subject is an HTTP server's error responses. A CLI, a library, a front end and proctor itself send none. So by the same test H1 goes in a pack of its own.

R7b `no-call-without-timeout` is in `core`, and also only finds anything in code that makes HTTP calls. It was put there before packs had this test. A rule never changes pack, so it stays, and this design doesn't take it as the precedent.

**Why `http`, and not `api`.** A pack's name and its needs are fixed when the pack is made, and every later rule of the pack lives with both. H1's response list holds `render`, `Html(..)`, `Content` and `ContentResult`, so it covers pages that a server renders, which aren't an API. The research also uses `api` for a wider group of API-design candidates (versions, error formats), and [layers](layers.md) lists an `api` pack as out because "each needs facts this design doesn't hold yet, or a different kind of check". A pack named `api` that needs nothing would bind those later rules to needing nothing too. `http` promises what H1 is about, the responses a server sends, and leaves `api` and its "Out" row as they are. The pack needs nothing from the repository, as `core` doesn't, so `proctor packs` prints it with the fixed `found: nothing to set up`.

A new pack starts at edition 1, so switching it on with `reviewed = 1` asks for H1 at once, with no trial. packs.md's advice holds: start the pack at `level = "report-only"` and read the findings first.

## What it finds today

On the 2,000-file Java and TypeScript monorepo (2026-12-26), read by text search, not by the pattern: **no findings.** Its error responses use a fixed text for each status. The one stack form in the code copies a stack trace from one exception to another, for a log, with no response in sight. That's a near miss for the examples. So the monorepo shows what clean looks like, and measures no false alarm rate.

## How we'll know it works

Through the built binary, as the other rules are tested:

1. **The example test** passes in Java, TypeScript, TSX, C# and Rust. Each stack form and each response call in the table has a marked line, and so does each kind of caught error: a `catch`, an `@ExceptionHandler` parameter, a C# `Exception` parameter, a `.catch(..)` callback, a four-parameter middleware, a `setErrorHandler` callback and a NestJS `@Catch` filter. TypeScript has a marked line for each cast and optional form, and TSX for each but the angle-bracket cast. Java has the bare `e` in `.body(e)` and in `.body(Map.of("error", e))`, and `e.printStackTrace(new PrintWriter(response.getOutputStream()))`. In Rust: an `Err(e)` arm, an `if let Err`, a `map_err` closure, an `IntoResponse` impl and a `ResponseError` impl, and a `format!` inside `json!`. Removing a form from a pattern fails the test, and the report shows one red run for each form.
2. **Near misses:** each item of "Not flagged", with the three Java cases of the bare `e` and `System.out.println(ExceptionUtils.getStackTrace(e))`; one exception's stack trace copied to another (`wrapped.setStackTrace(cause.getStackTrace())`); a stack form of a name the `catch` didn't bind; a response call outside the `catch`; the words in a comment and in a string.
3. `proctor check` with `[rules] no-stack-trace-in-response = "required"` on a copy of the bad examples reports every marked line with H1's words and exits 1.
4. `catch (Exception e) { return Problem(e.ToString()); }` gives one C1 and one H1 finding. An `allow` that names H1 covers H1 only.
5. `proctor explain no-stack-trace-in-response` prints `pack: http (edition 1); recommended level: required`. `proctor explain http` lists H1.
6. `proctor packs` prints the `http` block, with `found: nothing to set up`, and its snapshot changes with it.
7. **The speed guard** (`tests/rule_speed.rs`) reads the registry, so it runs H1 with no edit to its list. Its generated files hold today's shapes and no response call inside a `catch`, so H1's `inside … stopBy: end` walk would never be measured. Each generated file gains `catch` blocks with response calls that hold a stack form, at the guard's usual rate of one in each forty functions.

## Turning it on

Upgrade proctor on every machine and in CI first: an older proctor stops on `http` as an unknown pack. Then add `http = { level = "report-only", reviewed = 1 }`, read the findings with `proctor check --include-report-only`, and raise the level when fewer than one finding in ten is a false alarm. proctor's own repository sends no HTTP responses, so it doesn't switch `http` on.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **H1 `no-stack-trace-in-response`,** in Java, TypeScript, TSX, C# and Rust: the rule, its examples, its explanation, the `http` pack at edition 1 and its block in `proctor packs`, the speed guard's new shapes, tests 1 to 7, and a `### Consumer impact` entry in `CHANGELOG.md`: a new pack name, which an older proctor refuses, and a new block in `proctor packs` for scripts that read it | none |

It can't be split by form. A form added after the first release arrives at the rule's level with no trial (packs.md, "The promise, exactly"), and H1 is `required`, so a later form could fail a build on the day of an upgrade. Every form ships in the one ticket. No ticket needs a new dependency.

The coordinator makes these edits when the design is accepted:

- **[Layers](layers.md).** No edit: the "Out" row of an `api` pack stays as it is.
- **[Packs](packs.md).** "Not in this design" names the `http` pack, with a pointer here.

## Where the first implementation differs from this text (#126)

The patterns read the syntax tree, so some forms of the tables are narrower or placed differently. Each is a choice of the first implementation, and a change to one is a change to this list.

- **TypeScript and TSX read three files, not one.** `typescript-shared.yml` holds the shape, with no angle-bracket cast. `typescript.yml` adds the cast `(<T>e).stack` and `tsx.yml` adds nothing, so the TSX grammar never meets a node kind that it lacks. The shared file is the `shared_utils` of the two patterns.
- **Rust: the finding starts at the string, not at the macro.** The stack form is a string literal, or a raw string literal, in the tokens of a macro, that holds a Debug placeholder: `{:?}`, `{:#?}`, `{e:?}`, `{0:>8?}`. A doubled brace (`{{:?}}`) is text and not a placeholder. A string outside a macro is not read. A `.backtrace()` call written inside a `json!` is loose tokens, so it is missed, as the other forms inside a `json!` are. The place of `if let Err(..)` is its block, not its `else`.
- **C#: a hole is the finding.** `$"{e}"` is found at the hole `{e}`. A hole with a format or an alignment (`{e:N}`, `{e,5}`) is not the bare error and is not found. A chain from `e` reaches `StackTrace` through at most two `InnerException` reads.
- **Java: the bare `e` has one level of wrapper.** `e` counts when it is the first argument of a JSON call, or any argument of a `Map.of(..)`, `Map.entry(..)`, `List.of(..)` or `Collections.singletonMap(..)` that is the first argument of a JSON call. A wrapper inside a wrapper is missed. `e.getStackTrace()` is the no-argument call: a helper such as `ExceptionUtils.getStackTrace(e)` is its own form, and `ExceptionUtils` and `Throwables` may be written with their package.
- **TypeScript and TSX: only a plain name is the caught error.** A destructured `catch ({ stack })` and a destructured first parameter are missed. A function with four parameters is a function declaration or expression, an arrow function or a method.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **H1 keyed on response calls, not on a layer?** Recommended: response calls (§ Why response calls). A layer can't tell a log call from a response, so it would need the list anyway, and then it would only remove real leaks. The other choice: a `web` role, as the research proposed.
2. **H1's pack: a new pack, or `core`? And if a new pack, `http` or `api`?** The test above (a rule whose subject is one kind of system goes in that system's pack) is the one [data access](data-access.md) applies to `database`. Recommended: a new pack named `http`, by that test. Its cost is a pack of one rule. A pack name is permanent, so the name is part of the question (§ Why `http`, and not `api`). `http` says what H1 is about, the responses a server sends, pages too, and leaves layers.md's "Out" row for `api` alone. `api` is the research's name, and would reverse that row and fix "needs nothing" on the API-design rules that may join it later and need facts. The other choices: `api`; `web`, which reads as a layer, the thing H1 chose not to key on; or `core` at its next edition, as R7b is, which puts a trial note in front of every repository that sends no response.
3. **H1's level: `required`?** Recommended: yes. The shape is narrow (a stack form of the caught name inside a response call), the books say "must not", and the harm is a leak to anyone who can make the endpoint fail. The other choice: `flagged`, because no repository has measured its false alarms yet, and a recommended level never changes.
4. **H1 in Rust: the narrower form, or no pattern?** Recommended: the narrower form. `anyhow`'s Debug text in a response is the chain of causes and the backtrace. The cost is the false alarm of a Debug placeholder of something else in an error response. The other choice: no pattern, as C1, on the ground that Rust has no `catch`.
5. **Where does Java's bare `e` count?** Recommended: only as a JSON body, in the four calls the table names, because that's where Jackson writes the stack. The other choice: leave the bare `e` out, and name it as missed.
6. **The code H1** is a working name; the coordinator settles the codes of all the book-rules designs.
