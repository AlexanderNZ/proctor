// Code that C1 no-catch-all must catch. Each line that it must flag ends with
// the expect marker. This file is test data: it is not compiled.

import { useState } from "react";

export function SaveButton({ save }: { save: () => Promise<void> }) {
  const [failed, setFailed] = useState(false);

  async function onClick() {
    try {
      await save();
    } catch { // proctor: expect
      setFailed(true);
    }
  }

  return <button onClick={onClick}>{failed ? "That didn't go through" : "Save"}</button>;
}
