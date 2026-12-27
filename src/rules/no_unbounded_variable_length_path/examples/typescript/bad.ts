// Code that D3 no-unbounded-variable-length-path must flag. Each flagged line ends with the
// expect marker, and a finding starts where the string or template literal starts. This file is
// test data: it is not compiled.

import { Driver } from "neo4j-driver";

// One marked line for each unbounded form of the shape table.
export const ANY_TYPE = "MATCH (a)-[*]->(b) RETURN b"; // proctor: expect
export const ONE_TYPE = "MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
export const WITH_VARIABLE = "MATCH (a)-[r:KNOWS*]->(b) RETURN r"; // proctor: expect
export const WITH_PROPERTIES = "MATCH (a)-[:KNOWS* {since: 2020}]->(b) RETURN b"; // proctor: expect
export const OPEN_RANGE = "MATCH (a)-[*2..]->(b) RETURN b"; // proctor: expect
export const TYPED_OPEN_RANGE = "MATCH (a)-[:KNOWS*1..]->(b) RETURN b"; // proctor: expect
export const EMPTY_RANGE = "MATCH (a)-[*..]->(b) RETURN b"; // proctor: expect
export const WITH_SPACES = "MATCH (a) -[:KNOWS*]-> (b) RETURN b"; // proctor: expect
export const INCOMING = "MATCH (a)<-[:KNOWS*]-(b) RETURN b"; // proctor: expect

// The other kinds of literal: a single-quoted string, a template, a template with holes, and a
// tagged template.
export const SINGLE = 'MATCH (a)-[:KNOWS*]->(b) RETURN b'; // proctor: expect
export const TEMPLATE = `MATCH (a)-[:KNOWS*]->(b) RETURN b`; // proctor: expect
export const withId = (id: string) => `MATCH (a {id: '${id}'})-[:KNOWS*]->(b) RETURN b`; // proctor: expect
export const withProperties = () => `MATCH (a)-[:KNOWS* {since: 2020}]->(b) RETURN b`; // proctor: expect
export const tagged = cypher`MATCH (a)-[:KNOWS*]->(b) RETURN b`; // proctor: expect

// A Cypher text in the call that runs it, and a path next to a bounded one.
export async function run(driver: Driver) {
  const session = driver.session();
  await session.run("MATCH (a)-[:KNOWS*]->(b) RETURN b"); // proctor: expect
  await session.run("MATCH (a)-[:KNOWS*1..3]->(b), (b)-[:KNOWS*]->(c) RETURN c"); // proctor: expect
}
