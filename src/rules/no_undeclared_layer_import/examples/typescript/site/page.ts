// A file of the layer `site`, a package of its own. Its `tsconfig.json` maps `@/*` to the
// `src/` folder of the other package, so an alias leads across packages.

// A layer on the list.
import { Money } from "@/shared/money";
// A layer that is not on the list, reached through the alias.
import { View } from "@/web/view"; // proctor: expect
