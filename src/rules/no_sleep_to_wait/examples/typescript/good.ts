// Code that F7 no-sleep-to-wait must leave alone. This file is test data: it is
// not compiled.
//
// `pause` is `setTimeout` of `node:timers/promises` under another name. `later`
// is `setTimeout` of `node:timers`, which takes a callback, so it is not a wait.

import { setTimeout as pause } from "node:timers/promises";
import { setTimeout as later } from "node:timers";
import { sleep } from "./helpers";

export async function givesUpAfterALimit(work: Promise<Reply>) {
  return Promise.race([work, new Promise((r) => setTimeout(r, 5000))]);
}

export async function givesUpAfterALimitWithABarePromiseParameter(work: Promise<Reply>) {
  return Promise.race([work, new Promise(r => setTimeout(r, 5000))]);
}

export async function givesUpAfterALimitWithABlockBody(work: Promise<Reply>) {
  return Promise.race([
    work,
    new Promise((r) => {
      setTimeout(r, 5000);
    }),
  ]);
}

export async function givesUpAfterALimitWithACallbackThatCallsResolve(work: Promise<Reply>) {
  return Promise.race([work, new Promise((r) => setTimeout(() => r(), 5000))]);
}

export async function givesUpAfterALimitWithTheTimersModule(work: Promise<Reply>) {
  return Promise.race([pause(5000), work]);
}

export async function rejectsAfterALimit() {
  return new Promise((_, reject) => setTimeout(() => reject(new Error("timed out")), 5000));
}

export async function rejectsAfterALimitWithBothCallbacks() {
  return new Promise((resolve, reject) => setTimeout(() => reject(new Error("timed out")), 5000));
}

export function schedulesWorkInsteadOfWaiting(tick: () => void) {
  setTimeout(tick, 1000);
  setTimeout(() => console.log("tick"), 1000);
  window.setTimeout(tick, 1000);
}

export function schedulesWorkWithTheCallbackTimers(tick: () => void) {
  later(tick, 1000);
}

export async function waitsForAHelperThatThisRuleDoesNotKnow() {
  await sleep(100);
}

export async function waitsForTheEventItself(emitter: Emitter) {
  await new Promise((resolve) => emitter.once("ready", resolve));
}

export async function waitsForAPageThing(page: Page) {
  await page.waitForSelector("#saved");
  await page.waitForLoadState("networkidle");
}

export function waitsForNamedRequestsInCypressTests() {
  cy.intercept("GET", "/api/users").as("getUsers");
  cy.wait("@getUsers");
  cy.wait(["@getUsers", "@getPosts"]);
}

export function mentionsAPauseInText() {
  // await new Promise((r) => setTimeout(r, 1000)) is only a comment here.
  return "await page.waitForTimeout(500) is only text here";
}
