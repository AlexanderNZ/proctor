// A file of the layer `domain`, which imports through the aliases of the top `tsconfig.json`:
// `@/*` is `src/*`, and `@vendor/*` is a folder of `node_modules`.

// A layer on the list, and a file of the same layer.
import { Money } from "@/shared/money";
import { Customer } from "@/domain/customer";

// A layer that is not on the list, and a file in no layer.
import { Session } from "@/web/session"; // proctor: expect
import { bridge } from "@/bridge/session"; // proctor: expect

// An alias into `node_modules` is a library, and an alias that names no file has no target.
import { tool } from "@vendor/tool";
import { gone } from "@/nowhere/missing";

// The same words in a comment: import { Session } from "@/web/session";
const text = 'import { Session } from "@/web/session"';

export class Aliased {}
