// Code that D3 no-unbounded-variable-length-path must flag. Each flagged line ends with the
// expect marker, and a finding starts where the string literal starts: at the opening quote, or at
// `r` for a raw string. This file is test data: it is not compiled.

use neo4rs::{query, Graph};

// One marked line for each unbounded form of the shape table.
const ANY_TYPE: &str = "MATCH (a)-[*]->(b) RETURN b"; // proctor: expect
const ONE_TYPE: &str = "MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
const WITH_VARIABLE: &str = "MATCH (a)-[r:KNOWS*]->(b) RETURN r"; // proctor: expect
const WITH_PROPERTIES: &str = "MATCH (a)-[:KNOWS* {since: 2020}]->(b) RETURN b"; // proctor: expect
const OPEN_RANGE: &str = "MATCH (a)-[*2..]->(b) RETURN b"; // proctor: expect
const TYPED_OPEN_RANGE: &str = "MATCH (a)-[:KNOWS*1..]->(b) RETURN b"; // proctor: expect
const EMPTY_RANGE: &str = "MATCH (a)-[*..]->(b) RETURN b"; // proctor: expect
const WITH_SPACES: &str = "MATCH (a) -[:KNOWS*]-> (b) RETURN b"; // proctor: expect
const INCOMING: &str = "MATCH (a)<-[:KNOWS*]-(b) RETURN b"; // proctor: expect

// The other kinds of string literal: a raw string, and a literal in a macro call.
const RAW: &str = r"MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
const RAW_HASHES: &str = r#"MATCH (a {name: "Ada"})-[:KNOWS*]->(b) RETURN b"#; // proctor: expect

fn in_macros(id: i64) {
    let formatted = format!("MATCH (a {{id: {}}})-[:KNOWS*]->(b) RETURN b", id); // proctor: expect
    let properties = format!("MATCH (a)-[:KNOWS* {{since: {}}}]->(b) RETURN b", id); // proctor: expect
    let checked = query!("MATCH (a)-[:KNOWS*]->(b) RETURN b"); // proctor: expect
    println!("MATCH (a)-[:KNOWS*]->(b) RETURN b"); // proctor: expect
}

// A Cypher text in the call that runs it, and a path next to a bounded one.
async fn run(graph: &Graph) {
    graph.run(query("MATCH (a)-[:KNOWS*]->(b) RETURN b")).await; // proctor: expect
    graph.run(query("MATCH (a)-[:KNOWS*1..3]->(b), (b)-[:KNOWS*]->(c) RETURN c")).await; // proctor: expect
}
