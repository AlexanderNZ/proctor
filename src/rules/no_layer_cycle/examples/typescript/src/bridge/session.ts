// A file in no layer. A circle that passes through it is missed, by design: this file is
// the source of no arrow, and the import of it from `api` has a target in no layer.

import { Reply } from "../api/handler";

export class Bridge {}
