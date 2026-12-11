// Code that R1 no-swallowed-error must catch, in a file with JSX. Each line that
// it must flag ends with the expect marker. This file is test data: it is not
// compiled.
//
// A marker straight after the `}` of a `catch` body is read as a comment inside
// the body, and the body is then not empty. So an empty `catch` here ends with
// `{};` and the marker comes after the `;`.

import { useEffect, useState } from "react";

export function Profile({ id }: { id: string }) {
  const [name, setName] = useState<string>("");

  useEffect(() => {
    fetch("/api/people/" + id)
      .then((response) => response.json())
      .then((person) => setName(person.name))
      .catch(() => {}); // proctor: expect
  }, [id]);

  async function save() {
    try {
      await fetch("/api/people/" + id, { method: "PUT", body: name });
    } catch (e) {}; // proctor: expect
  }

  async function reload() {
    try {
      setName(await (await fetch("/api/people/" + id)).text());
    } catch (e) { // proctor: expect
      console.error(e);
    }
  }

  async function load() {
    try {
      setName(await (await fetch("/api/people/" + id)).text());
    } catch { // proctor: expect
      setName("unknown");
    }
  }

  return (
    <div>
      <h1>{name}</h1>
      <button onClick={save}>Save</button>
      <button onClick={reload}>Reload</button>
      <button onClick={load}>Load</button>
    </div>
  );
}
