// Code that R7b no-call-without-timeout must leave alone, in a file with JSX.
// This file is test data: it is not compiled.

import axios from "axios";
import { useEffect, useState } from "react";

const timeout = 5000;
const api = axios.create({ timeout: 5000 });
// The shorthand key is a timeout too.
const shortApi = axios.create({ timeout });

export function Profile({ id }: { id: string }) {
  const [name, setName] = useState<string>("");

  useEffect(() => {
    api.get(`/api/people/${id}`).then((response) => setName(response.data.name));
  }, [id]);

  async function save() {
    await axios.put(`/api/people/${id}`, { name }, { timeout: 5000 });
  }

  async function reload() {
    await axios.get(`/api/people/${id}`, { timeout: 5000 });
    // fetch's limits depend on where the code runs, so it is left out.
    await fetch(`/api/people/${id}`);
    await shortApi.get(`/api/people/${id}`);
  }

  return <button onClick={save}>{name}</button>;
}
