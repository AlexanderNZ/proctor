// Code that R1 no-swallowed-error must leave alone. No line in this file is
// flagged. This file is test data: it is not compiled.

import { readFile, unlink } from "node:fs/promises";

const noop = () => {};

class Good {
  async catchThatRethrowsWithContext(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) {
      throw new Error("cannot delete " + path, { cause: e });
    }
  }

  async catchThatReturnsAFallback(path: string): Promise<string> {
    try {
      return await readFile(path, "utf8");
    } catch (e) {
      return "";
    }
  }

  async catchThatReportsTheError(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) {
      this.report(e);
    }
  }

  async catchThatLogsAndHandlesIt(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) {
      console.error("cannot delete " + path, e);
      this.failed = true;
    }
  }

  async bareCatchThatRethrows(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch {
      throw new Error("cannot delete " + path);
    }
  }

  async bareCatchThatRethrowsFromAnInnerBlock(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch {
      if (this.strict) {
        throw new Error("cannot delete " + path);
      }
      this.failed = true;
    }
  }

  async tryWithOnlyAFinally(path: string): Promise<void> {
    try {
      await unlink(path);
    } finally {
      this.done();
    }
  }

  promiseCatchWithAHandler(job: Promise<void>): void {
    job.catch(this.report);
  }

  promiseCatchThatHandlesTheError(job: Promise<void>): void {
    job.catch((e) => {
      this.report(e);
    });
  }

  promiseCatchThatRethrows(job: Promise<void>): void {
    job.catch((e) => {
      throw new Error("job failed", { cause: e });
    });
  }

  promiseCatchThatReturnsAFallback(job: Promise<string>): Promise<string> {
    return job.catch(() => "fallback");
  }

  promiseThenWithAnEmptyCallback(job: Promise<void>): void {
    job.then(() => {});
  }

  words(): string {
    return "catch (e) {} and .catch(() => {}) in a string, not in code";
  }

  async bareCatchThatCarriesOn(path: string): Promise<string> {
    try {
      return await readFile(path, "utf8");
    } catch {
      return "";
    }
  }

  async bareCatchThatSetsAnErrorState(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch {
      this.failed = true;
    }
  }

  async bareCatchThatLogsAndRecordsTheFailure(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch {
      console.error("cannot delete");
      this.failed = true;
    }
  }
}
