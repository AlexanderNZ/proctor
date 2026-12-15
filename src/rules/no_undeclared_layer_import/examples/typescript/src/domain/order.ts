// A file of the layer `domain`, which may import `shared`.

// A layer on the list, a file of the same layer and a package.
import { Money } from "../shared/money";
import { Customer } from "./customer";
import { z } from "zod";
// `price.js` names `price.ts`, in `shared`, a layer on the list.
import { price } from "../shared/price.js";
// A stylesheet is never a target.
import "../styles/order.css";

// Each form of import, of the layer `web`, which is not on the list.
import { Session } from "../web/session"; // proctor: expect
import "../web/polyfill"; // proctor: expect
export { Page } from "../web/page"; // proctor: expect
import type { View } from "../web/view"; // proctor: expect
import legacy = require("../web/legacy"); // proctor: expect
const lazy = import("../web/lazy"); // proctor: expect
const old = require("../web/old"); // proctor: expect
// The target is `src/web/menu/index.mts`.
import { menu } from "../web/menu"; // proctor: expect

// A file in no layer, and a file in no layer that `check.exclude` skips.
import { bridge } from "../bridge/session"; // proctor: expect
import { Row } from "../generated/schema"; // proctor: expect
// A JavaScript file in no layer.
import { tool } from "../vendor/tool.js"; // proctor: expect
// An `except` glob takes `legacy` out of this layer, so it is in no layer.
import { ledger } from "./legacy/ledger"; // proctor: expect

// The same words in a comment: import { Session } from "../web/session";
const text = 'import { Session } from "../web/session"';

export class Order {}
