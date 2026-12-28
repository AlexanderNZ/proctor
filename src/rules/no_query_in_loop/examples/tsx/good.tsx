// Code that D1 no-query-in-loop must not flag in a TSX file: near misses. This file is test data:
// it is not compiled.

import { Repository } from "typeorm";

export class OrderList {
  private orders: OrderRepository;
  private repository: Repository;

  // A read in the iterable of a `for…of` runs once.
  async load() {
    for (const order of await this.orders.find()) {
      handle(order);
    }
  }

  // A page at a time is the right way to walk a large table.
  async pages(count: number) {
    for (let page = 0; page < count; page++) {
      await this.orders.find({ skip: page * 100, take: 100 });
    }
  }

  // A property of the bare type `Repository` is a git or a code-hosting repository.
  render(refs: string[]) {
    return (
      <ul>
        {refs.map((ref) => (
          <li key={ref}>{this.repository.findRef(ref)}</li>
        ))}
      </ul>
    );
  }
}
