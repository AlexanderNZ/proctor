// Code that D2 no-sql-string-concatenation must flag in a TSX file. Each flagged line ends with
// the expect marker. This file is test data: it is not compiled.

import { Pool } from "pg";

export class OrderList {
  constructor(private readonly pool: Pool) {}

  async load(id: string) {
    return this.pool.query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
  }

  async rows(ids: string[]) {
    return Promise.all(ids.map(async (id) => this.pool.query(`SELECT * FROM orders WHERE id = ${id}`))); // proctor: expect
  }

  render(id: string) {
    const rows = this.pool.query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    return <ul>{rows}</ul>;
  }
}
