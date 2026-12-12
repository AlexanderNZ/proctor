// Code that R7b no-call-without-timeout must leave alone. This file is test
// data: it is not compiled.

import axios from "axios";

const body = { name: "example" };
const timeout = 5000;

export async function withATimeout(url: string): Promise<void> {
  await axios.get(url, { timeout: 5000 });
  axios.create({ timeout });
  await axios.request({ url, "timeout": 5000 });
  await axios.delete(url, { headers: {}, 'timeout': 5000 });
  await axios.post(url, body, { timeout: 5000 });
  await axios(url, { timeout: 5000 });
  await axios({ url, timeout: 5000 });
}

// `fetch` has its own limits, and they depend on where the code runs.
export async function withFetch(url: string): Promise<void> {
  await fetch(url);
}

// A config in a variable, or with a spread, cannot be read, so it is not
// flagged.
export async function configTheRuleCannotRead(url: string, options: object): Promise<void> {
  axios.create(options);
  await axios.request(options);
  await axios.get(url, options);
  await axios.get(url, { ...options });
  await axios.post(url, body, options);
  await axios(url, options);
}

// A spread argument may hold a config, so it cannot be read either.
export async function spreadArguments(url: string, args: [string], rest: [object]): Promise<void> {
  await axios(...args);
  await axios.get(...args);
  await axios.post(...args);
  await axios.post(url, ...rest);
  axios.create(...rest);
}

// Calls on an instance from `axios.create` are not flagged: the `create` call
// is checked instead.
export async function onAnInstance(url: string): Promise<void> {
  const api = axios.create({ timeout: 5000 });
  await api.get(url);
  await api.post(url, body);
}

// Other objects with the same method names.
export async function otherObjects(url: string, client: Client): Promise<void> {
  await client.get(url);
  await client.post(url, body);
  client.create();
  await axios.getUri({ url });
}
