// Code that D3 no-unbounded-variable-length-path must not flag. This file is test data: it is not
// compiled.

import { Driver } from "neo4j-driver";

// A path with a bound: exactly three, or an upper bound.
export const EXACT = "MATCH (a)-[*3]->(b) RETURN b";
export const TYPED_EXACT = "MATCH (a)-[:KNOWS*3]->(b) RETURN b";
export const BOUNDED = "MATCH (a)-[*1..5]->(b) RETURN b";
export const FROM_ZERO = "MATCH (a)-[:CHILD_OF*0..3]->(b) RETURN b";
export const UPPER_ONLY = "MATCH (a)-[*..4]->(b) RETURN b";

// An interpolation in the range is a bound.
export const depth = (depth: number) => `MATCH (a)-[:KNOWS*1..${depth}]->(b) RETURN b`;
export const onlyDepth = (depth: number) => `MATCH (a)-[:KNOWS*${depth}]->(b) RETURN b`;
export const upperDepth = (depth: number) => `MATCH (a)-[:KNOWS*..${depth}]->(b) RETURN b`;

// A relationship with no `*`.
export const ONE_STEP = "MATCH (a)-[:KNOWS]->(b) RETURN b";

// A path inside a call that stops at the first match.
export const SHORTEST = "MATCH p = shortestPath((a)-[:KNOWS*]->(b)) RETURN p";
export const ALL_SHORTEST = `MATCH p = allShortestPaths((a)-[*]-(b)) RETURN p`;

// A Cypher parameter is not a range of the shape.
export const PARAMETER = "MATCH (a)-[*1..$depth]->(b) RETURN b";

// Text that holds `*` and `]` and is not a Cypher path.
export const REGEX = "(\\d+)-[*+]";

// Missed by design: a path built from parts, and a literal with a path in `shortestPath(..)` and a
// second, unbounded path. A change that starts to flag them is noticed here.
export const built = (range: string) => "MATCH (a)-[:KNOWS*" + range + "]->(b) RETURN b";
export const SHORTEST_AND_ANY = "MATCH p = shortestPath((a)-[*]->(b)), (b)-[*]->(c) RETURN p";

// A path in a comment is not a string: (a)-[:KNOWS*]->(b).
export async function run(driver: Driver) {
  const session = driver.session();
  await session.run("MATCH (a)-[:KNOWS*1..3]->(b) RETURN b");
}
