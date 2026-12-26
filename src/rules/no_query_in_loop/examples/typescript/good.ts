// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

import { when } from "ts-mockito";
import { Repository } from "typeorm";

export class OrderService {
  private orders: OrderRepository;
  private repository: Repository;
  private factories: OrderRepositoryFactory;

  constructor(plain: InvoiceRepository) {
    for (const id of [1, 2]) {
      plain.findOne(id);
    }
  }

  // A read in the iterable of a `for…of` runs once.
  async readInTheIterable() {
    for (const order of await this.orders.find()) {
      handle(order);
    }
  }

  // A read in a `while` condition is a cursor or a retry, and the header is out.
  async readInTheWhileCondition(token: string) {
    while (await this.orders.existsBy({ token })) {
      token = next(token);
    }
  }

  // A read in the condition or the update of a `for` is in the header too.
  async readInTheForHeader() {
    for (let n = await this.orders.count(); n > 0; n = await this.orders.count()) {
      shrink();
    }
  }

  // Writes in a loop are not reads.
  async writesInALoop(batch: Order[]) {
    for (const order of batch) {
      await this.orders.save(order);
      await this.orders.delete(order.id);
      await this.orders.update(order.id, order);
    }
  }

  // A page at a time is the right way to walk a large table.
  async pageLoops(pages: number) {
    for (let page = 0; page < pages; page++) {
      await this.orders.find({ skip: page * 100, take: 100 });
      await this.orders.findAll({ offset: page * 100, limit: 100 });
      const skip = page * 100;
      await this.orders.findMany({ skip, take: 100 });
      await this.orders.findMany({ "skip": skip, take: 100 });
    }
  }

  // A ts-mockito stub reads nothing.
  stubsInALoop(ids: number[]) {
    for (const id of ids) {
      when(this.orders.findOne(id)).thenResolve(undefined);
    }
  }

  // A property of the bare type `Repository` is a git or a code-hosting repository.
  async bareRepositoryType(refs: string[]) {
    for (const ref of refs) {
      await this.repository.findRef(ref);
    }
  }

  // A type that only starts like a repository's name is not one.
  async typeThatDoesNotEndWithTheWord(names: string[]) {
    for (const name of names) {
      await this.factories.findByName(name);
    }
  }

  // A local and a parameter with a repository's type are a test's fake or a value.
  async localAndParameter(ids: number[], invoices: InvoiceRepository) {
    const local: OrderRepository = make();
    for (const id of ids) {
      await local.findOne(id);
      await invoices.findOne(id);
    }
  }

  // `getReference..` returns a proxy with no query.
  async references(ids: number[]) {
    for (const id of ids) {
      this.orders.getReferenceById(id);
    }
  }

  // A method on the property that does not read.
  async notAReadMethod(ids: number[]) {
    for (const id of ids) {
      this.orders.create({ id });
      this.orders.merge(id);
    }
  }

  // A read before the loop, and its result used inside it.
  async readBeforeTheLoop(ids: number[]) {
    const found = await this.orders.findBy({ id: In(ids) });
    for (const id of ids) {
      handle(found.find((order) => order.id === id));
    }
  }

  // A function passed to a method that does not iterate.
  async notAnIteratingMethod(job: Promise<number>) {
    await job.then((id) => this.orders.findOne(id));
  }

  // `Object.groupBy(..)` is not a read of a repository property.
  groupInALoop(groups: Order[][]) {
    for (const group of groups) {
      Object.groupBy(group, (order) => order.status);
    }
  }

  // A read outside any loop.
  async one(id: number) {
    return this.orders.findOne(id);
  }
}
