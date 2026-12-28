// Code that D1 no-query-in-loop must not flag: near misses. This file is test data: it is not
// compiled.

import { when } from "ts-mockito";
import Database from "better-sqlite3";
import { Pool } from "pg";
import { PrismaClient } from "@prisma/client";
import { Repository } from "./repository";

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

// Mark 2: the read calls of the database libraries. This file imports `pg`, `better-sqlite3` and
// Prisma, and does not import `mysql2`, `knex`, TypeORM, Sequelize or `neo4j-driver`.
export class LibraryReads {
  // A read in the iterable of a `for…of` runs once.
  async readInTheIterable(pool: Pool) {
    for (const row of (await pool.query("SELECT * FROM orders")).rows) {
      handle(row);
    }
  }

  // A prepare call in a loop is not a read: the call that runs it is outside the loop.
  prepareInTheLoop(ids: number[], db: Database) {
    let statement;
    for (const id of ids) {
      statement = db.prepare("SELECT * FROM orders WHERE id = ?");
    }
    statement.get(1);
  }

  // `get` on anything but a prepared statement is not a read: a map, a cache.
  getOnAMap(ids: number[], cache: Map<number, Order>, db: Database) {
    for (const id of ids) {
      cache.get(id);
      db.get(id);
    }
  }

  // Writes in a loop are not reads, whatever the name of the call.
  async writesInALoop(ids: number[], pool: Pool, db: Database, prisma: PrismaClient) {
    for (const id of ids) {
      await pool.query("INSERT INTO orders VALUES ($1)", [id]);
      await pool.query("UPDATE orders SET seen = true");
      await pool.query("WITH t AS (SELECT 1) DELETE FROM orders");
      await pool.query("CALL refresh_orders()");
      db.prepare("INSERT INTO orders VALUES (?) RETURNING id").get(id);
      await prisma.order.create({ data: { id } });
      await prisma.$queryRawUnsafe("UPDATE orders SET seen = true RETURNING id");
    }
  }

  // A page at a time is the right way to walk a large table.
  async pageForms(pool: Pool, db: Database, prisma: PrismaClient, size: number) {
    for (let page = 0; page < 10; page++) {
      await pool.query("SELECT * FROM orders LIMIT $1 OFFSET $2", [size, page * size]);
      await pool.query("SELECT * FROM orders LIMIT :size");
      await pool.query("SELECT * FROM orders ORDER BY id OFFSET $1 ROWS FETCH NEXT $2 ROWS ONLY", [page * size, size]);
      db.prepare("SELECT * FROM orders LIMIT ? OFFSET ?").all(size, page * size);
      await prisma.order.findMany({ skip: page * size, take: size });
      await prisma.order.findMany({ where: { open: true }, offset: page * size });
    }
  }

  // A ts-mockito stub reads nothing.
  stubsInALoop(ids: number[], pool: Pool) {
    for (const id of ids) {
      when(pool.query("SELECT * FROM orders")).thenResolve(rows);
    }
  }

  // Prisma's names on something that is not a model: `Object.groupBy(..)`, lodash, a client.
  notAModel(groups: Order[][], prisma: PrismaClient) {
    for (const group of groups) {
      Object.groupBy(group, (order) => order.status);
      _.groupBy(group, "status");
      prisma.count(group);
    }
  }

  // A text that is not a literal is not a read text, and the name `query` also writes.
  async textInAConstant(ids: number[], pool: Pool) {
    for (const id of ids) {
      await pool.query(FIND_ORDER, [id]);
    }
  }

  // The other libraries are not imported in this file, so their names are any other method.
  async noImportNoRead(ids: number[], conn: Connection, session: Session, manager: Manager) {
    for (const id of ids) {
      await conn.execute("SELECT * FROM orders WHERE id = ?", [id]);
      await db.raw("SELECT * FROM orders");
      await session.run("MATCH (o:Order) RETURN o");
      await manager.findOneBy(Order, { id });
      await manager.createQueryBuilder().getOne();
      await Order.findAll({ where: { id } });
      await Order.findByPk(id);
    }
  }

  // A read before the loop, and its result used inside it.
  async readBeforeTheLoop(ids: number[], pool: Pool) {
    const found = await pool.query("SELECT * FROM orders WHERE id = ANY($1)", [ids]);
    for (const id of ids) {
      handle(found.rows[id]);
    }
  }

  // A read outside any loop.
  async one(id: number, pool: Pool) {
    return pool.query("SELECT * FROM orders WHERE id = $1", [id]);
  }
}
