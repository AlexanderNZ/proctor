// Code that D2 no-sql-string-concatenation must not flag: near misses. This file is test data: it
// is not compiled.

import Database from "better-sqlite3";
import mysql from "mysql2/promise";
import { Pool } from "pg";
import { DataSource } from "typeorm";
import * as child_process from "node:child_process";

const TABLE = "orders";
const MAX_ROWS = 100;

export class OrderReport {
  // A literal, and a literal with a parameter: the value goes in as a parameter.
  async parameters(pool: Pool, id: string) {
    await pool.query("SELECT * FROM orders WHERE id = 1");
    await pool.query("SELECT * FROM orders WHERE id = $1", [id]);
    await pool.query(`SELECT * FROM orders WHERE open = true`);
  }

  // Each part is a constant: a literal, or a name in capitals alone or after a qualifier.
  async constants(pool: Pool) {
    await pool.query("SELECT * FROM " + TABLE + " LIMIT " + MAX_ROWS);
    await pool.query("SELECT * FROM " + Orders.TABLE);
    await pool.query("SELECT * FROM orders LIMIT " + 10);
    await pool.query("SELECT * FROM orders WHERE open = " + true);
    await pool.query("SELECT * FROM orders " + "WHERE open = 1");
    await pool.query(`SELECT * FROM orders LIMIT ${MAX_ROWS}`);
    await pool.query(`SELECT * FROM ${TABLE} LIMIT ${10}`);
    await pool.query(`SELECT * FROM ${Orders.TABLE}`);
  }

  // A value straight after `FROM`, `JOIN`, `INTO`, `UPDATE` or `TABLE` stands where SQL wants a
  // name, and a parameter cannot go there.
  async names(pool: Pool, table: string, other: string) {
    await pool.query("SELECT count(*) FROM " + table);
    await pool.query("SELECT * FROM orders o JOIN " + other + " ON o.id = 1");
    await pool.query("select * from " + table + " where open = 1");
    await pool.query("INSERT INTO " + table + " (id) VALUES (1)");
    await pool.query("UPDATE " + table + " SET open = 0");
    await pool.query("CREATE TABLE " + table + " (id int)");
    await pool.query(`SELECT * FROM ${table}`);
    await pool.query(`SELECT * FROM ${table} JOIN ${other} ON 1 = 1`);
    await pool.query(`INSERT INTO ${table} (id) VALUES (1)`);
  }

  // A template tagged `sql` or `SQL`, also as a member, gets the values apart from the text, and
  // its library sends them as parameters. Prisma's `$queryRaw` is a tagged template too.
  async tagged(pool: Pool, prisma: PrismaClient, id: string) {
    await pool.query(sql`SELECT * FROM orders WHERE id = ${id}`);
    await pool.query(SQL`SELECT * FROM orders WHERE id = ${id}`);
    await pool.query(Prisma.sql`SELECT * FROM orders WHERE id = ${id}`);
    await prisma.$queryRaw`SELECT * FROM orders WHERE id = ${id}`;
    await prisma.$executeRaw`DELETE FROM orders WHERE id = ${id}`;
  }

  // The text does not start with a statement keyword, or the call is not on the list.
  async notAQuery(pool: Pool, name: string, key: string, cache: Cache) {
    logger.info("Select " + name);
    child_process.exec(`create-react-app ${name}`);
    cache.update("Updated " + key);
    await pool.query("Selected " + name);
    await pool.query(`Updated rows of ${name}`);
    await pool.query("Order " + name + " found");
    await pool.query("SELECT * FROM orders", ["SELECT " + name]);
    await pool.query("SELECT * FROM orders", "SELECT " + name);
    await pool.connect("SELECT * FROM orders WHERE id = " + name);
  }

  // Text built in a variable first is missed, by design: the call sees a name.
  async builtInAVariable(pool: Pool, id: string, status: string) {
    let text = "SELECT * FROM orders WHERE id = " + id;
    await pool.query(text);
    text += " AND status = '" + status + "'";
    const parts = ["SELECT * FROM orders WHERE id = ", id];
    await pool.query(parts.join(""));
  }

  // A text whose first part is not a literal is missed, by design.
  async firstPartIsNotALiteral(pool: Pool, columns: string) {
    await pool.query(columns + " FROM orders");
    await pool.query(`${columns} FROM orders`);
  }

  // Cypher, with a parameter.
  async cypher(session: neo4j.Session, name: string) {
    await session.run("MATCH (p:Person {name: $name}) RETURN p", { name });
  }
}
