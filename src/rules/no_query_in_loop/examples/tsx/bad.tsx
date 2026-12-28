// Code that D1 no-query-in-loop must flag in a TSX file. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

import { Repository } from "typeorm";

export class OrderList {
  private orders: OrderRepository;

  constructor(private readonly lines: Repository<Line>) {}

  async load(ids: number[]) {
    for (const id of ids) {
      await this.orders.findOne(id); // proctor: expect
    }
  }

  async rows(ids: number[]) {
    return Promise.all(ids.map(async (id) => this.lines.findOneBy({ id }))); // proctor: expect
  }

  render(ids: number[]) {
    const items = ids.map((id) => <li key={id}>{this.orders.findOne(id)}</li>); // proctor: expect
    return <ul>{items}</ul>;
  }
}
