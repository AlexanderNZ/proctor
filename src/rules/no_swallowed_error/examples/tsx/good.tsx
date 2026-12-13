// Code that R1 no-swallowed-error must leave alone, in a file with JSX. No line
// in this file is flagged. This file is test data: it is not compiled.

import { useEffect, useState } from "react";

export function Profile({ id }: { id: string }) {
  const [name, setName] = useState<string>("");
  const [failed, setFailed] = useState<boolean>(false);

  useEffect(() => {
    fetch("/api/people/" + id)
      .then((response) => response.json())
      .then((person) => setName(person.name))
      .catch(() => setFailed(true));
  }, [id]);

  async function save() {
    try {
      await fetch("/api/people/" + id, { method: "PUT", body: name });
    } catch (e) {
      setFailed(true);
      throw e;
    }
  }

  async function load() {
    try {
      setName(await (await fetch("/api/people/" + id)).text());
    } catch (e) {
      setFailed(true);
    }
  }

  async function reset() {
    try {
      setName(await (await fetch("/api/people/" + id)).text());
    } catch {
      setName("unknown");
    }
  }

  return (
    <div>
      <h1>{failed ? "Something went wrong" : name}</h1>
      <button onClick={save}>Save</button>
      <button onClick={load}>Load</button>
      <button onClick={reset}>Reset</button>
      <p>{"catch (e) {}"}</p>
    </div>
  );
}
