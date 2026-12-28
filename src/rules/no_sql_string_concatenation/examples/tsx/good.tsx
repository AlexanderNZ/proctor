// Code that D2 no-sql-string-concatenation must not flag in a TSX file: near misses. This file is
// test data: it is not compiled.

import { Pool } from "pg";

const TABLE = "orders";

export class OrderList {
  constructor(private readonly pool: Pool) {}

  // A literal with a parameter, a name after `FROM`, and a constant.
  async load(id: string, table: string) {
    await this.pool.query("SELECT * FROM orders WHERE id = $1", [id]);
    await this.pool.query("SELECT * FROM " + table);
    await this.pool.query(`SELECT * FROM ${TABLE}`);
  }

  // The same words in a call that is not a database call, in JSX.
  render(name: string) {
    return <p title={"Select " + name}>{`Select ${name}`}</p>;
  }
}
