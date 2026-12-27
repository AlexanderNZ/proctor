// Code that D3 no-unbounded-variable-length-path must not flag in a TSX file. This file is test
// data: it is not compiled.

import { Driver } from "neo4j-driver";

export const QUERY = "MATCH (a)-[:KNOWS*1..4]->(b) RETURN b";

export function Friends({ driver, id, depth }: { driver: Driver; id: string; depth: number }) {
  const rows = driver.session().run(`MATCH (a {id: '${id}'})-[:KNOWS*1..${depth}]->(b) RETURN b`);
  const shortest = driver.session().run("MATCH p = shortestPath((a)-[*]->(b)) RETURN p");
  return <ul title="MATCH (a)-[*3]->(b) RETURN b">{rows}{shortest}</ul>;
}
