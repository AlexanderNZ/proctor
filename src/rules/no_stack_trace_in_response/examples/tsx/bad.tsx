// H1 no-stack-trace-in-response, in TSX: the stack form of a caught error inside a response call.
// Each line that must be flagged ends with the expect marker. The marker is on the line where the
// stack form starts. The angle-bracket cast has no form here: `<Error>e` opens JSX in a TSX file.
import type { Request, Response } from "express";

declare const orders: { find(id: string): Promise<unknown> };
declare const app: any;

export async function renderThePage(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).send(<pre>{(e as Error).stack}</pre>); // proctor: expect
  }
}

export async function jsonWithTheStack(req: Request, res: Response) {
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

export function promiseCatch(req: Request, res: Response) {
  orders.find(req.params.id).catch((err) => res.status(500).send(err.stack)); // proctor: expect
}

app.use((err: Error, req: Request, res: Response, next: () => void) => {
  res.status(500).send(err.stack); // proctor: expect
});

app.setErrorHandler((error: Error, request: Request, reply: any) => {
  reply.send(error.stack); // proctor: expect
});

@Catch()
export class StackFilter {
  catch(exception: Error, host: any) {
    host.res.status(500);
    const res = host.switchToHttp().getResponse();
    res.json({ stack: exception.stack }); // proctor: expect
  }
}
