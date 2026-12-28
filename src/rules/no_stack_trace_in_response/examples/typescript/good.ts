// H1 no-stack-trace-in-response, in TypeScript: code that the rule leaves alone.
import type { Request, Response } from "express";

declare const orders: { find(id: string): Promise<unknown> };
declare const app: any;
declare const logger: { error(...args: unknown[]): void };

// The message, a fixed text and a code are what a response may hold.

export async function message(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ error: (e as Error).message });
  }
}

export async function typeAndMessage(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).send(String(e));
    res.status(500).send(`${e}`);
  }
}

export async function fixedText(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    logger.error("could not load the order", e);
    res.status(500).json({ error: "could not load the order", code: "ORDER_500" });
  }
}

export async function theErrorItself(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    // A plain Error serialises as `{}`: its stack is not an own enumerable property.
    res.status(500).json(e);
  }
}

// A stack form that goes to a log, and not to a response.

export async function toTheLog(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    logger.error((e as Error).stack);
    console.error(e.stack);
    res.status(500).json({ error: "failed" });
  }
}

// A stack form of a name that the catch did not bind.

export async function anotherName(req: Request, res: Response, other: Error) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: other.stack });
  }
}

export async function notCaught(req: Request, res: Response, e: Error) {
  res.status(500).json({ stack: e.stack });
}

// A response call outside the scope of the catch.

export async function theResponseIsAfterTheCatch(req: Request, res: Response) {
  let trace: string | undefined;
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    trace = (e as Error).stack;
  }
  res.status(500).send(trace);
}

export async function theCatchIsInsideTheResponse(req: Request, res: Response) {
  res.status(500).json({
    size: (() => {
      try {
        return 1;
      } catch (e) {
        return (e as Error).stack?.length;
      }
    })(),
  });
}

export async function theStackIsNotAnArgument(req: Request, res: any) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status((e as Error).stack ? 500 : 503).json({ error: "failed" });
  }
}

// A receiver that is not a response, and a call that is not a send.

export async function notAResponse(req: Request, file: any) {
  try {
    file.read(await orders.find(req.params.id));
  } catch (e) {
    file.write((e as Error).stack);
  }
}

export async function notASend(req: Request, res: any) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.set("X-Failed", (e as Error).stack);
    res.status(500).json({ error: "failed" });
  }
}

// An error handler that sends a fixed text, and a function that is not a handler.

app.use((err: Error, req: Request, res: Response, next: () => void) => {
  res.status(500).json({ error: "failed" });
});

app.use((err: Error, req: Request, res: Response) => {
  // Three parameters: not an error middleware, so `err` is not a caught error.
  res.status(500).json({ stack: err.stack });
});

app.use((err: Error, req: Request, res: Response, next: () => void, extra: number) => {
  // Five parameters: not an error middleware either.
  res.status(500).json({ stack: err.stack });
});

orders.find("1").catch((err) => logger.error(err.stack));

orders.find("1").then((value) => value, (err) => (err as Error).stack);

class NotAFilter {
  catch(exception: Error, host: any) {
    host.res.status(500).json({ stack: exception.stack });
  }
}

// The words in a comment and in a string: res.json({ stack: e.stack }).

export const words = "res.json({ stack: e.stack })";
