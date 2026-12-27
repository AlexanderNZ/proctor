// H1 no-stack-trace-in-response, in TypeScript: the stack form of a caught error inside a response
// call. Each line that must be flagged ends with the expect marker. The marker is on the line
// where the stack form starts.
import type { Request, Response } from "express";

declare const orders: { find(id: string): Promise<unknown> };
declare const app: any;
declare const ctx: any;

// The stack form, in each response call of the table.

export async function jsonWithTheStack(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ error: "failed", stack: e.stack }); // proctor: expect
  }
}

export async function sendWithTheStack(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (error) {
    res.status(500).send(error.stack); // proctor: expect
  }
}

export async function afterTwoCalls(req: Request, reply: any) {
  try {
    reply.send(await orders.find(req.params.id));
  } catch (error) {
    reply.status(500).code(500).send({ trace: error.stack }); // proctor: expect
  }
}

export async function endTheResponse(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.end(e.stack); // proctor: expect
  }
}

export async function writeTheResponse(req: Request, response: Response) {
  try {
    response.json(await orders.find(req.params.id));
  } catch (e) {
    response.write(e.stack); // proctor: expect
  }
}

export async function jsonpTheResponse(req: Request, res: any) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.jsonp({ stack: e.stack }); // proctor: expect
  }
}

export async function renderTheResponse(req: Request, res: any) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.render("error", { stack: e.stack }); // proctor: expect
  }
}

export async function koaBody() {
  try {
    ctx.body = await orders.find("1");
  } catch (e) {
    ctx.body = e.stack; // proctor: expect
  }
}

export async function webResponse(id: string) {
  try {
    return Response.json(await orders.find(id));
  } catch (e) {
    return new Response(e.stack, { status: 500 }); // proctor: expect
  }
}

export async function webResponseJson(id: string) {
  try {
    return Response.json(await orders.find(id));
  } catch (e) {
    return Response.json({ stack: e.stack }, { status: 500 }); // proctor: expect
  }
}

export async function nextResponseJson(id: string) {
  try {
    return NextResponse.json(await orders.find(id));
  } catch (e) {
    return NextResponse.json({ stack: e.stack }, { status: 500 }); // proctor: expect
  }
}

// The casts and the optional forms of the stack.

export async function optionalChain(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: e?.stack }); // proctor: expect
  }
}

export async function nonNull(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: e!.stack }); // proctor: expect
  }
}

export async function asCast(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: (e as Error).stack }); // proctor: expect
  }
}

export async function asCastOptional(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: (e as Error)?.stack }); // proctor: expect
  }
}

export async function angleCast(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: (<Error>e).stack }); // proctor: expect
  }
}

// The kinds of caught error.

export function promiseCatch(req: Request, res: Response) {
  orders.find(req.params.id).catch((err) => res.status(500).send(err.stack)); // proctor: expect
}

export function promiseCatchWithABlock(req: Request, res: Response) {
  orders.find(req.params.id).catch(function (err) {
    res.status(500).send(err.stack); // proctor: expect
  });
}

export function promiseCatchWithOneName(req: Request, res: Response) {
  orders.find(req.params.id).catch(err => res.status(500).send(err.stack)); // proctor: expect
}

export function errorMiddleware(err: Error, req: Request, res: Response, next: () => void) {
  res.status(500).json({ stack: err.stack }); // proctor: expect
}

app.use(function (err: Error, req: Request, res: Response, next: () => void) {
  res.status(500).send(err.stack); // proctor: expect
});

app.use((err: Error, req: Request, res: Response, next: () => void) => {
  res.status(500).send(err.stack); // proctor: expect
});

app.setErrorHandler((error: Error, request: Request, reply: any) => {
  reply.status(500).send({ stack: error.stack }); // proctor: expect
});

@Catch(HttpException)
export class StackFilter {
  catch(exception: Error, host: ArgumentsHost) {
    const res = host.switchToHttp().getResponse();
    res.status(500).json({ stack: exception.stack }); // proctor: expect
  }
}

@Catch()
class PlainStackFilter {
  catch(exception: Error, host: ArgumentsHost) {
    const res = host.switchToHttp().getResponse();
    res.status(500).json({ stack: exception.stack }); // proctor: expect
  }
}
