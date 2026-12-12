// Code that R7b no-call-without-timeout must catch, in a file with JSX. Each
// line that it must flag ends with the expect marker. This file is test data:
// it is not compiled.

import axios from "axios";
import { useEffect, useState } from "react";

export function Profile({ id }: { id: string }) {
  const [name, setName] = useState<string>("");

  useEffect(() => {
    axios.get(`/api/people/${id}`).then((response) => setName(response.data.name)); // proctor: expect
  }, [id]);

  async function save() {
    await axios.put(`/api/people/${id}`, { name }, { headers: {} }); // proctor: expect
    // The second argument of post is the request body, not a config.
    await axios.post(`/api/people/${id}/settings`, { timeout: 5 }); // proctor: expect
  }

  return <button onClick={save}>{name}</button>;
}
