// Code that C1 no-catch-all must leave alone. This file is test data: it is
// not compiled.

export function catchThatNamesTheError(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch (e) {
    return String(e);
  }
}

export function catchThatNamesTheErrorAndIgnoresIt(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch (e) {
    return null;
  }
}

export function catchThatUnpacksTheError(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch ({ message }) {
    return message;
  }
}

export function catchThatChecksTheTypeAndRethrows(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch (e) {
    if (e instanceof SyntaxError) {
      return null;
    }
    throw e;
  }
}

export function bareCatchThatThrowsANewError(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    throw new Error("the text is not JSON");
  }
}

export function bareCatchThatThrowsInABranch(text: string, strict: boolean): unknown {
  try {
    return JSON.parse(text);
  } catch {
    if (strict) {
      throw new Error("the text is not JSON");
    }
    return null;
  }
}

export function bareCatchThatThrowsAfterCleanUp(): void {
  try {
    run();
  } catch {
    cleanUp();
    throw new Error("run failed");
  } finally {
    release();
  }
}

export function promiseCatchWithACallbackThatTakesNoError(job: Promise<string>): Promise<string | null> {
  return job.catch(() => null);
}

export function promiseCatchWithACallbackThatTakesTheError(job: Promise<string>): Promise<string> {
  return job.catch((e) => String(e));
}

// A comment that holds the words try { run(); } catch { return null; } is not code.
export const theWordsInAString = "try { run(); } catch { return null; }";

export const theWordsInATemplate = `try { run(); } catch { return null; }`;
