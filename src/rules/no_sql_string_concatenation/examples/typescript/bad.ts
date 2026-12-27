// Code that D2 no-sql-string-concatenation must flag. Each flagged line ends with the expect
// marker, and a finding starts where the built text starts. This file is test data: it is not
// compiled.

import Database from "better-sqlite3";
import knex from "knex";
import mysql from "mysql2/promise";
import neo4j from "neo4j-driver";
import { Pool } from "pg";
import { PrismaClient } from "@prisma/client";
import { Sequelize } from "sequelize";
import { DataSource } from "typeorm";

export class OrderReport {
  // `pg`: the text call of the library.
  async pgCalls(pool: Pool, id: string) {
    await pool.query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    await pool.query(`SELECT * FROM orders WHERE id = ${id}`); // proctor: expect
  }

  // `mysql2`: each text call of the library.
  async mysqlCalls(conn: mysql.Connection, id: string) {
    await conn.query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    await conn.execute("DELETE FROM orders WHERE id = " + id); // proctor: expect
  }

  // `better-sqlite3`: each text call of the library.
  sqliteCalls(db: Database.Database, id: string) {
    db.prepare("SELECT * FROM orders WHERE id = " + id).get(); // proctor: expect
    db.exec("DELETE FROM orders WHERE id = " + id); // proctor: expect
  }

  // `knex`: the text call of the library.
  async knexCalls(db: knex.Knex, id: string) {
    await db.raw("SELECT * FROM orders WHERE id = " + id); // proctor: expect
  }

  // Prisma: each text call of the library.
  async prismaCalls(client: PrismaClient, id: string) {
    await client.$queryRawUnsafe("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    await client.$executeRawUnsafe("DELETE FROM orders WHERE id = " + id); // proctor: expect
  }

  // TypeORM and Sequelize: the text call of each library.
  async ormCalls(source: DataSource, sequelize: Sequelize, id: string) {
    await source.query("SELECT * FROM orders WHERE id = " + id); // proctor: expect
    await sequelize.query(`SELECT * FROM orders WHERE id = ${id}`); // proctor: expect
  }

  // `neo4j-driver`: each text call of the library, with a Cypher keyword.
  async neo4jCalls(session: neo4j.Session, driver: neo4j.Driver, name: string) {
    await session.run("MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
    await driver.executeQuery(`MERGE (p:Person {name: '${name}'})`); // proctor: expect
    await session.run("CREATE (p:Person {name: '" + name + "'})"); // proctor: expect
    await session.run("UNWIND " + name + " AS n RETURN n"); // proctor: expect
    await session.run("OPTIONAL MATCH (p:Person {name: '" + name + "'}) RETURN p"); // proctor: expect
  }

  // The other statement keywords of the list, in any letter case, and after white space and a
  // bracket.
  async statementKeywords(pool: Pool, id: string) {
    await pool.query("WITH t AS (SELECT 1) SELECT * FROM t WHERE id = " + id); // proctor: expect
    await pool.query("EXEC archive_order " + id); // proctor: expect
    await pool.query("EXECUTE archive_order " + id); // proctor: expect
    await pool.query("exec archive_order " + id); // proctor: expect
    await pool.query("  select * from orders where id = " + id); // proctor: expect
    await pool.query("(SELECT id FROM orders) UNION (SELECT id FROM old WHERE a = " + id + ")"); // proctor: expect
    await pool.query("SELECT*FROM orders WHERE id = " + id); // proctor: expect
    await pool.query("CALL archive(" + id + ")"); // proctor: expect
  }

  // The forms of built text: `+`, a template literal, and a template literal with a tag that is
  // not `sql` or `SQL`.
  async forms(pool: Pool, id: string, table: string) {
    await pool.query("SELECT * FROM orders WHERE id = " + id + " AND open = " + 1); // proctor: expect
    await pool.query('SELECT * FROM orders WHERE id = ' + id); // proctor: expect
    await pool.query(`SELECT * FROM orders WHERE id = ${id}`); // proctor: expect
    await pool.query(`SELECT * FROM ${table} WHERE id = ${id}`); // proctor: expect
    await pool.query(`SELECT * FROM orders WHERE id = ${id}` + " AND open = 1"); // proctor: expect
    await pool.query(String.raw`SELECT * FROM orders WHERE id = ${id}`); // proctor: expect
    await pool.query(raw`SELECT * FROM orders WHERE id = ${id}`); // proctor: expect
  }

  // A value that is not a name or a literal: a call, a member, brackets, a conversion.
  async kindsOfValue(pool: Pool, order: Order) {
    await pool.query("SELECT * FROM orders WHERE id = " + order.getId()); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE id = " + order.id); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE id = " + (order.id + 1)); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE id = " + Number(order.id)); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE id = " + (order.big ? "1" : "2")); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE id = " + ids[0]); // proctor: expect
    await pool.query(`SELECT * FROM orders WHERE id = ${order.id}`); // proctor: expect
    await pool.query(`SELECT * FROM orders WHERE id = ${order.id + 1}`); // proctor: expect
  }

  // A table name beside a value: the value is still a finding. A name in lower case is not a
  // constant, and a name after `WHERE` is not a name position.
  async valueBesideAName(pool: Pool, table: string, id: string) {
    await pool.query("SELECT * FROM " + table + " WHERE id = " + id); // proctor: expect
    await pool.query("SELECT * FROM orders WHERE " + table + " = 1"); // proctor: expect
    await pool.query(`SELECT * FROM ${table} WHERE ${table}.id = 1`); // proctor: expect
  }

  // A chain that starts at a name `prisma` counts with no import of Prisma.
  async prismaChain(id: string) {
    await this.prisma.$queryRawUnsafe("SELECT * FROM orders WHERE id = " + id); // proctor: expect
  }
}
