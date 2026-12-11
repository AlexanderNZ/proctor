// Code that R1 no-swallowed-error must catch. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.
//
// A marker straight after the `}` of a `catch` body is read as a comment inside
// the body, and the body is then not empty. So an empty `catch` here ends with
// `{};` and the marker comes after the `;`.

import { readFile, unlink } from "node:fs/promises";

class Bad {
  async emptyCatch(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) {}; // proctor: expect
  }

  async emptyCatchOverTwoLines(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
    }
  }

  async emptyCatchWithATypedBinding(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e: unknown) {}; // proctor: expect
  }

  async catchWithOnlyAComment(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      // The file is optional.
    }
  }

  async catchWithOnlyATodo(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      // TODO handle this
    }
  }

  async catchWithOnlyAFixmeBlockComment(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      /* FIXME: the caller should hear about this */
    }
  }

  async catchThatOnlyLogs(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      console.log("cannot delete " + path);
    }
  }

  async catchThatOnlyLogsAnError(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      console.error("cannot delete " + path, e);
    }
  }

  async catchThatOnlyUsesALogger(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      this.logger.warn("cannot delete", e);
    }
  }

  async catchThatOnlyLogsTwiceWithAComment(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) { // proctor: expect
      // Retrying is someone else's job.
      LOGGER.error("cannot delete " + path, e);
      log.debug("the file stays");
    }
  }

  async bareCatchThatCarriesOn(path: string): Promise<string> {
    try {
      return await readFile(path, "utf8");
    } catch { // proctor: expect
      return "";
    }
  }

  async bareCatchThatSetsAFlag(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch { // proctor: expect
      this.failed = true;
    }
  }

  async bareCatchThatLogsAndCarriesOn(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch { // proctor: expect
      console.error("cannot delete");
      this.failed = true;
    }
  }

  async swallowedCatchInsideAHandlerThatRethrows(path: string): Promise<void> {
    try {
      await unlink(path);
    } catch (e) {
      try {
        await unlink(path + ".bak");
      } catch (again) {}; // proctor: expect
      throw new Error("cannot delete", { cause: e });
    }
  }

  emptyPromiseCatch(job: Promise<void>): void {
    job.catch(() => {}); // proctor: expect
  }

  promiseCatchWithAnUnusedError(job: Promise<void>): void {
    job.catch((e) => {}); // proctor: expect
  }

  promiseCatchWithAFunction(job: Promise<void>): void {
    job.catch(function () {}); // proctor: expect
  }

  promiseCatchWithOnlyATodo(job: Promise<void>): void {
    job.catch(() => { // proctor: expect
      // TODO handle this
    });
  }

  promiseCatchThatOnlyLogs(job: Promise<void>): void {
    job.catch((e) => console.error(e)); // proctor: expect
  }

  promiseCatchWhoseBlockOnlyLogs(job: Promise<void>): void {
    job.catch((e) => { // proctor: expect
      console.warn("job failed", e);
    });
  }

  promiseCatchAtTheEndOfAChain(path: string): void {
    unlink(path)
      .then(() => this.done())
      .catch(() => {}); // proctor: expect
  }
}
