// Code that R7b no-call-without-timeout must catch: an axios call or client
// with no time limit. Its default `timeout` is 0, which means none. Each line
// that it must flag ends with the expect marker. This file is test data: it is
// not compiled.

import axios from "axios";

const body = { name: "example" };

// Calls with no config. The grammar reads `await axios.get<string>(url)` as a
// call of `await axios.get`, so that finding starts at `await`.
export async function noConfig(url: string): Promise<void> {
  axios.create(); // proctor: expect
  await axios(url); // proctor: expect
  await axios.get(url); // proctor: expect
  await axios.get<string>(url); // proctor: expect
  await axios.delete(url); // proctor: expect
  await axios.head(url); // proctor: expect
  await axios.options(url); // proctor: expect
  await axios.post(url); // proctor: expect
  await axios.put(url, body); // proctor: expect
  await axios.patch(url, body); // proctor: expect
}

// Calls whose config is written in place, with no `timeout` key.
export async function configWithNoTimeout(url: string): Promise<void> {
  axios.create({ baseURL: url }); // proctor: expect
  await axios({ url, method: "get" }); // proctor: expect
  await axios(url, { method: "get" }); // proctor: expect
  await axios.request({ url }); // proctor: expect
  await axios.get(url, { headers: {} }); // proctor: expect
  await axios.delete(url, { headers: {} }); // proctor: expect
  await axios.head(url, { headers: {} }); // proctor: expect
  await axios.options(url, { headers: {} }); // proctor: expect
  await axios.post(url, body, { headers: {} }); // proctor: expect
  await axios.put(url, body, { headers: {} }); // proctor: expect
  await axios.patch(url, body, { headers: {} }); // proctor: expect
}

// The second argument of `post` is the request body, not a config.
export async function timeoutInTheBody(url: string): Promise<void> {
  await axios.post(url, { timeout: 5 }); // proctor: expect
}

// A `timeout` key in a nested object is not the timeout of the request.
export async function timeoutInANestedObject(url: string): Promise<void> {
  await axios.get(url, { params: { timeout: 5 } }); // proctor: expect
}

// A call over many lines is flagged where it starts.
export async function callOverManyLines(url: string): Promise<void> {
  await axios.get( // proctor: expect
    url,
    { headers: {} },
  );
}
