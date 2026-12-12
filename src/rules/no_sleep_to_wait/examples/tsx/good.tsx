// Code that F7 no-sleep-to-wait must leave alone, in a file with JSX. This file
// is test data: it is not compiled.

import { useEffect, useState } from "react";

export function Clock() {
  const [now, setNow] = useState(Date.now());

  useEffect(() => {
    const id = setTimeout(() => setNow(Date.now()), 1000);
    return () => clearTimeout(id);
  }, [now]);

  return <p>{now}</p>;
}

export async function givesUpAfterALimit(work: Promise<Reply>) {
  const view = <p>waiting</p>;
  await Promise.race([work, new Promise((r) => setTimeout(r, 5000))]);
  return view;
}

export function waitsForNamedRequestsInCypressTests() {
  const view = <p>hi</p>;
  cy.wait("@getUsers");
  return view;
}
