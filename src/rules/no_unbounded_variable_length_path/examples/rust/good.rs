// Code that D3 no-unbounded-variable-length-path must not flag. This file is test data: it is not
// compiled.

use neo4rs::{query, Graph};

// A path with a bound: exactly three, or an upper bound.
const EXACT: &str = "MATCH (a)-[*3]->(b) RETURN b";
const TYPED_EXACT: &str = "MATCH (a)-[:KNOWS*3]->(b) RETURN b";
const BOUNDED: &str = "MATCH (a)-[*1..5]->(b) RETURN b";
const FROM_ZERO: &str = "MATCH (a)-[:CHILD_OF*0..3]->(b) RETURN b";
const UPPER_ONLY: &str = "MATCH (a)-[*..4]->(b) RETURN b";

// An interpolation in the range is a bound.
fn depth(depth: u32) -> String {
    format!("MATCH (a)-[:KNOWS*1..{}]->(b) RETURN b", depth)
}

fn only_depth(depth: u32) -> String {
    format!("MATCH (a)-[:KNOWS*{depth}]->(b) RETURN b")
}

fn upper_depth(depth: u32) -> String {
    format!("MATCH (a)-[:KNOWS*..{depth}]->(b) RETURN b")
}

// A relationship with no `*`.
const ONE_STEP: &str = "MATCH (a)-[:KNOWS]->(b) RETURN b";

// A path inside a call that stops at the first match.
const SHORTEST: &str = "MATCH p = shortestPath((a)-[:KNOWS*]->(b)) RETURN p";
const ALL_SHORTEST: &str = r"MATCH p = allShortestPaths((a)-[*]-(b)) RETURN p";

// A Cypher parameter is not a range of the shape.
const PARAMETER: &str = "MATCH (a)-[*1..$depth]->(b) RETURN b";

// Text that holds `*` and `]` and is not a Cypher path.
const REGEX: &str = "(\\d+)-[*+]";
const RAW_REGEX: &str = r"(\d+)-[*+]";

// Missed by design: a path built from parts, and a literal with a path in `shortestPath(..)` and a
// second, unbounded path. A change that starts to flag them is noticed here.
fn built(range: &str) -> String {
    "MATCH (a)-[:KNOWS*".to_owned() + range + "]->(b) RETURN b"
}
const SHORTEST_AND_ANY: &str = "MATCH p = shortestPath((a)-[*]->(b)), (b)-[*]->(c) RETURN p";

// A path in a comment is not a string: (a)-[:KNOWS*]->(b).
async fn run(graph: &Graph) {
    graph.run(query("MATCH (a)-[:KNOWS*1..3]->(b) RETURN b")).await;
}
