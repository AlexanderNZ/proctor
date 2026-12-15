// Code that C1 no-catch-all must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

export function parseOrFallback(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch { // proctor: expect
    return null;
  }
}

export function bareCatchOnOneLine(text: string): unknown {
  try { return JSON.parse(text); } catch { return null; } // proctor: expect
}

export async function bareCatchThatLogsOnly(url: string): Promise<void> {
  try {
    await fetch(url);
  } catch { // proctor: expect
    console.error("the request failed");
  }
}

export function bareCatchThatSetsAnErrorState(setError: (message: string) => void): void {
  try {
    run();
  } catch { // proctor: expect
    setError("That didn't go through");
  }
}

export function bareCatchWithAFinally(): void {
  try {
    run();
  } catch { // proctor: expect
    recover();
  } finally {
    cleanUp();
  }
}

export function bareCatchInsideACatchThatRethrows(): void {
  try {
    run();
  } catch (e) {
    try {
      cleanUp();
    } catch { // proctor: expect
      recover();
    }
    throw e;
  }
}

export class Settings {
  load(): string {
    try {
      return localStorage.getItem("settings") ?? "";
    } catch { // proctor: expect
      return "";
    }
  }
}
