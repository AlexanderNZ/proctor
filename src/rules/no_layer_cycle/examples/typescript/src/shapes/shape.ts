// A file of the layer `shapes`.

// A circle closed only by `import type` and `export type … from` is no circle: a type is no
// dependency at run time. `views` imports `shapes` for a value, and `shapes` imports `views`
// for types only.
import type { View } from "../views/view";
export type { Panel } from "../views/panel";

export class Shape {}
