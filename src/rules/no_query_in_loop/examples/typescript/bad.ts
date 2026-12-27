// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

import { Injectable } from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import Database from "better-sqlite3";
import knex from "knex";
import mysql from "mysql2/promise";
import neo4j from "neo4j-driver";
import { Pool } from "pg";
import { PrismaClient } from "@prisma/client";
import { Sequelize } from "sequelize";
import { Repository } from "typeorm";

@Injectable()
export class OrderService {
  private orders: OrderRepository;
  readonly customers: CustomerRepo;
  lines: LineDao;
  #invoices: InvoiceRepository;

  constructor(
    @InjectRepository(Shipment) private readonly shipments: Repository<Shipment>,
    protected refunds: RefundRepository,
    public notes: NoteRepository,
    readonly tags: TagRepository,
    private optional?: OptionRepository,
  ) {}

  async forBody(ids: number[]) {
    for (let i = 0; i < ids.length; i++) {
      await this.orders.findOne(ids[i]); // proctor: expect
    }
  }

  async forOfBody(ids: number[]) {
    for (const id of ids) {
      await this.customers.findOneBy({ id }); // proctor: expect
    }
  }

  async forInBody(byId: Record<string, number>) {
    for (const key in byId) {
      await this.lines.findByOrder(byId[key]); // proctor: expect
    }
  }

  async whileBody(queue: number[]) {
    while (queue.length > 0) {
      await this.#invoices.findOne(queue.pop()); // proctor: expect
    }
  }

  async doBody(queue: number[]) {
    do {
      await this.shipments.findOneBy({ id: queue.pop() }); // proctor: expect
    } while (queue.length > 0);
  }

  async bodyWithNoBraces(ids: number[]) {
    for (const id of ids) await this.refunds.findOne(id); // proctor: expect
  }

  async eachParameterProperty(ids: number[]) {
    for (const id of ids) {
      await this.notes.findBy({ id }); // proctor: expect
      await this.tags.countBy({ id }); // proctor: expect
      await this.optional?.findOne(id); // proctor: expect
    }
  }

  async eachReadWord(ids: number[]) {
    for (const id of ids) {
      await this.orders.find({ where: { id } }); // proctor: expect
      await this.orders.fetchLines(id); // proctor: expect
      await this.orders.loadOne(id); // proctor: expect
      await this.orders.readTotals(id); // proctor: expect
      await this.orders.queryByStatus(id); // proctor: expect
      await this.orders.searchByText(id); // proctor: expect
      await this.orders.listForCustomer(id); // proctor: expect
      await this.orders.streamAll(id); // proctor: expect
      await this.orders.count({ where: { id } }); // proctor: expect
      await this.orders.exists({ where: { id } }); // proctor: expect
      await this.orders.getById(id); // proctor: expect
      await this.orders.getAll(id); // proctor: expect
      await this.orders.FindOne(id); // proctor: expect
    }
  }

  forEachArrow(ids: number[]) {
    ids.forEach((id) => this.orders.findOne(id)); // proctor: expect
  }

  forEachArrowWithABlock(ids: number[]) {
    ids.forEach((id) => {
      this.orders.findOne(id); // proctor: expect
    });
  }

  async mapArrow(ids: number[]) {
    return Promise.all(ids.map(async (id) => this.orders.findOne(id))); // proctor: expect
  }

  async flatMapFunction(ids: number[]) {
    return ids.flatMap(function (id) {
      return this.orders.findBy({ id }); // proctor: expect
    });
  }

  async lambdaInsideALoop(ids: number[]) {
    for (const id of ids) {
      await this.orders.findOne(id).then((order) => this.lines.findByOrder(order)); // proctor: expect
    }
  }

  async chainOverManyLines(ids: number[]) {
    for (const id of ids) {
      await this.orders
        .findOneBy({ id }) // proctor: expect
        .then((order) => order);
    }
  }

  async nestedLoops(groups: number[][]) {
    for (const group of groups) {
      for (const id of group) {
        await this.orders.findOne(id); // proctor: expect
      }
    }
  }

  async headerOfAnInnerLoop(customerIds: number[]) {
    for (const customer of customerIds) {
      for (const order of await this.orders.findBy({ customer })) { // proctor: expect
        handle(order);
      }
    }
  }

  async nameWithNoThis(ids: number[]) {
    for (const id of ids) {
      await orders.findOne(id); // proctor: expect
    }
  }
}

// Mark 2: the read calls of the database libraries. Each one counts because the file imports its
// library, and each runs once for each pass of a loop.
export class LibraryReads {
  async pgReads(ids: number[], pool: Pool) {
    for (const id of ids) {
      await pool.query("SELECT * FROM orders WHERE id = $1", [id]); // proctor: expect
    }
  }

  async mysql2Reads(ids: number[], conn: mysql.Connection) {
    for (const id of ids) {
      await conn.query("SELECT * FROM orders WHERE id = ?", [id]); // proctor: expect
      await conn.execute("SELECT * FROM orders WHERE id = ?", [id]); // proctor: expect
    }
  }

  sqliteReads(ids: number[], db: Database) {
    for (const id of ids) {
      db.prepare("SELECT * FROM orders WHERE id = ?").get(id); // proctor: expect
      db.prepare("SELECT * FROM orders WHERE id = ?").all(id); // proctor: expect
      db.prepare("SELECT * FROM orders WHERE id = ?").iterate(id); // proctor: expect
    }
  }

  async knexReads(ids: number[], db: knex.Knex) {
    for (const id of ids) {
      await db.raw("SELECT * FROM orders WHERE id = ?", [id]); // proctor: expect
    }
  }

  async prismaReads(ids: number[], prisma: PrismaClient) {
    for (const id of ids) {
      await prisma.order.findUnique({ where: { id } }); // proctor: expect
      await prisma.order.findUniqueOrThrow({ where: { id } }); // proctor: expect
      await prisma.order.findFirst({ where: { id } }); // proctor: expect
      await prisma.order.findFirstOrThrow({ where: { id } }); // proctor: expect
      await prisma.order.findMany({ where: { id } }); // proctor: expect
      await prisma.order.count({ where: { id } }); // proctor: expect
      await prisma.order.aggregate({ _sum: { total: true } }); // proctor: expect
      await prisma.order.groupBy({ by: ["status"] }); // proctor: expect
      await prisma.$queryRawUnsafe("SELECT * FROM orders"); // proctor: expect
    }
  }

  async typeormReads(ids: number[], manager: EntityManager) {
    for (const id of ids) {
      await manager.findOne(Order, { where: { id } }); // proctor: expect
      await manager.findOneBy(Order, { id }); // proctor: expect
      await manager.findOneOrFail(Order, { where: { id } }); // proctor: expect
      await manager.findOneByOrFail(Order, { id }); // proctor: expect
      await manager.findBy(Order, { id }); // proctor: expect
      await manager.findAndCount(Order, { where: { id } }); // proctor: expect
      await manager.findAndCountBy(Order, { id }); // proctor: expect
      await manager.countBy(Order, { id }); // proctor: expect
      await manager.createQueryBuilder().getOne(); // proctor: expect
      await manager.createQueryBuilder().getMany(); // proctor: expect
      await manager.createQueryBuilder().getRawOne(); // proctor: expect
      await manager.createQueryBuilder().getRawMany(); // proctor: expect
      await manager.createQueryBuilder().getManyAndCount(); // proctor: expect
      await manager.query("SELECT * FROM orders"); // proctor: expect
    }
  }

  async sequelizeReads(ids: number[], sequelize: Sequelize) {
    for (const id of ids) {
      await Order.findAll({ where: { id } }); // proctor: expect
      await Order.findOne({ where: { id } }); // proctor: expect
      await Order.findByPk(id); // proctor: expect
      await Order.findAndCountAll({ where: { id } }); // proctor: expect
      await sequelize.query("SELECT * FROM orders"); // proctor: expect
    }
  }

  async neo4jReads(ids: number[], session: neo4j.Session, driver: neo4j.Driver) {
    for (const id of ids) {
      await session.run("MATCH (o:Order) RETURN o"); // proctor: expect
      await driver.executeQuery("MATCH (o:Order) RETURN o"); // proctor: expect
    }
  }

  // A lock is a read, and `MATCH(..)` and `(SELECT ..)` start with a keyword.
  async textsThatAreReads(ids: number[], pool: Pool, session: neo4j.Session) {
    for (const id of ids) {
      await pool.query("SELECT * FROM orders WHERE id = 1 FOR UPDATE"); // proctor: expect
      await pool.query("SELECT * FROM orders WHERE id = 1 FOR NO KEY UPDATE"); // proctor: expect
      await pool.query("(SELECT id FROM a) UNION (SELECT id FROM b)"); // proctor: expect
      await pool.query(`with t as (select 1) select * from t`); // proctor: expect
      await session.run("MATCH(n:Person) RETURN n"); // proctor: expect
      await session.run("OPTIONAL MATCH (n:Person) RETURN n"); // proctor: expect
    }
  }

  async chainOverManyLines(ids: number[], manager: EntityManager) {
    for (const id of ids) {
      await manager
        .createQueryBuilder()
        .where("id = :id", { id })
        .getOne(); // proctor: expect
    }
  }

  async insideAFunctionOfAMap(ids: number[], pool: Pool) {
    return Promise.all(ids.map(async (id) => pool.query("SELECT * FROM orders WHERE id = $1", [id]))); // proctor: expect
  }

  async limitOfOneRowIsNotAPage(ids: number[], pool: Pool) {
    for (const id of ids) {
      await pool.query("SELECT * FROM orders LIMIT 1"); // proctor: expect
    }
  }
}
