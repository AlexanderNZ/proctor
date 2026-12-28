// Code that D3 no-unbounded-variable-length-path must flag in a TSX file. Each flagged line ends
// with the expect marker. This file is test data: it is not compiled.

import { Driver } from "neo4j-driver";

export const QUERY = "MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect

export function Friends({ driver, id }: { driver: Driver; id: string }) {
  const rows = driver.session().run(`MATCH (a {id: '${id}'})-[:KNOWS*2..]->(b) RETURN b`); // proctor: expect
  return <ul title="MATCH (a)-[*]->(b) RETURN b">{rows}</ul>; // proctor: expect
}
