// H1 no-stack-trace-in-response, in TSX: code that the rule leaves alone.
import type { Request, Response } from "express";

declare const orders: { find(id: string): Promise<unknown> };
declare const logger: { error(...args: unknown[]): void };

export async function renderTheMessage(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).send(<p>{(e as Error).message}</p>);
  }
}

export async function toTheLog(req: Request, res: Response) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    logger.error((e as Error).stack);
    res.status(500).json({ error: "failed" });
  }
}

export async function anotherName(req: Request, res: Response, other: Error) {
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    res.status(500).json({ stack: other.stack });
  }
}

export async function theResponseIsAfterTheCatch(req: Request, res: Response) {
  let trace: string | undefined;
  try {
    res.json(await orders.find(req.params.id));
  } catch (e) {
    trace = (e as Error).stack;
  }
  res.status(500).send(<pre>{trace}</pre>);
}
