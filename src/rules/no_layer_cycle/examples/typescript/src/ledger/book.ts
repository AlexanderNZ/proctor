// A file of the layer `ledger`.

// A one-way arrow, from `ledger` to `audit`. The file of `audit` that imports `ledger` is
// skipped by `check.exclude`, so it makes no arrow and there is no circle.
import { Entry } from "../audit/trail";

export class Book {}
