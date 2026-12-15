// Code that C1 no-catch-all must leave alone. This file is test data: it is
// not compiled.

import { useState } from "react";

export function SaveButton({ save }: { save: () => Promise<void> }) {
  const [message, setMessage] = useState("");

  async function onClick() {
    try {
      await save();
    } catch (e) {
      setMessage(String(e));
    }
  }

  function onRetry() {
    save().catch(() => setMessage("That didn't go through"));
  }

  return (
    <button onClick={onClick} onDoubleClick={onRetry}>
      {message || "Save"}
    </button>
  );
}

export function RethrowingButton({ save }: { save: () => Promise<void> }) {
  async function onClick() {
    try {
      await save();
    } catch {
      throw new Error("the save failed");
    }
  }

  // A comment that holds the words try { save(); } catch { return; } is not code.
  return <button onClick={onClick}>try {"{ save(); } catch { return; }"}</button>;
}
