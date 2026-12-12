// Code that F7 no-sleep-to-wait must flag. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.
//
// `sleep` below is `setTimeout` of `node:timers/promises` under another name.

import { setTimeout as sleep } from "node:timers/promises";

export async function waitsWithAShortPromise() {
  await new Promise((r) => setTimeout(r, 1000)); // proctor: expect
}

export async function waitsWithABarePromiseParameter() {
  await new Promise(r => setTimeout(r, 1000)); // proctor: expect
}

export async function waitsWithABlockBody() {
  await new Promise( // proctor: expect
    (r) => {
      setTimeout(r, 1000);
    },
  );
}

export async function waitsWithACallbackThatCallsResolve() {
  await new Promise((r) => setTimeout(() => r(), 1000)); // proctor: expect
}

export async function waitsWithATypedPromise(): Promise<void> {
  await new Promise<void>((resolve) => setTimeout(resolve, 1000)); // proctor: expect
}

export async function waitsWithTheReject(): Promise<void> {
  await new Promise<void>((resolve, reject) => setTimeout(resolve, 1000)); // proctor: expect
}

export async function waitsWithTheTimersModule() {
  await sleep(1000); // proctor: expect
}

export async function pollsUntilTheServerIsUp() {
  while (!(await serverIsUp())) {
    await sleep(100); // proctor: expect
  }
}

export async function waitsInBrowserTests(page: Page) {
  await page.waitForTimeout(500); // proctor: expect
}

export function waitsInCypressTests() {
  cy.get("#save").click();
  cy.wait(500); // proctor: expect
  cy.get("#saved").should("be.visible");
}

export async function startsOnTheFirstLineOfALongCall() {
  await new Promise( // proctor: expect
    (r) => setTimeout(r, 1000),
  );
}

describe("the server", () => {
  it("answers after it starts", async () => {
    startServer();
    await new Promise((r) => setTimeout(r, 3000)); // proctor: expect
    expect(await serverIsUp()).toBe(true);
  });
});
