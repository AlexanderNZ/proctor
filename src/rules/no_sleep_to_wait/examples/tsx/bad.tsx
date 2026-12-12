// Code that F7 no-sleep-to-wait must flag, in a file with JSX. Each line that it
// must flag ends with the expect marker. This file is test data: it is not
// compiled.
//
// `setTimeout` below is the one of `node:timers/promises`, so a call of it is a
// wait.

import { useState } from "react";
import { setTimeout } from "node:timers/promises";

export function Saver({ save }: { save: () => Promise<void> }) {
  const [saved, setSaved] = useState(false);

  async function saveAndShow() {
    await save();
    await setTimeout(500); // proctor: expect
    setSaved(true);
  }

  return (
    <button onClick={saveAndShow}>
      {saved ? <p>saved</p> : <p>save</p>}
    </button>
  );
}

export async function waitsInBrowserTests(page: Page) {
  const view = <p>hi</p>;
  await page.waitForTimeout(500); // proctor: expect
  return view;
}
