// Code that C13 no-object-literal-assertion must leave alone. This file is test data: it is not
// compiled.

export const modes = { fast: 1, slow: 2 } as const;
export const hidden = { id: 1 } as unknown;
export const none = [] as string[];
export const order: Order = { id: 1 };
export const checked = { id: 1 } satisfies Order;
export const parsed = JSON.parse(text) as Order;
export const fallback = (cached ?? {}) as Order;
export const doubled = { id: 1 } as unknown as Order;

// A literal in JSX that nothing asserts.
export function Tip() {
  const style = { "--tip-width": "2px" } satisfies CSSProperties;
  return <div style={{ width: "1px" }}>{label as string} as text</div>;
}

export function Table() {
  return <Rows rows={[{ id: 1 }]} flags={["a"] as const} />;
}

// An `as` that is not an assertion.
import * as path from "node:path";
