// Code that R7b no-call-without-timeout must leave alone, in a file with JSX.
// This file is test data: it is not compiled.

import axios from "axios";
import { useEffect, useState } from "react";

const api = axios.create({ timeout: 5000 });

export function Profile({ id }: { id: string }) {
  const [name, setName] = useState<string>("");

  useEffect(() => {
    api.get(`/api/people/${id}`).then((response) => setName(response.data.name));
  }, [id]);

  async function save() {
    await axios.put(`/api/people/${id}`, { name }, { timeout: 5000 });
  }

  return <button onClick={save}>{name}</button>;
}
