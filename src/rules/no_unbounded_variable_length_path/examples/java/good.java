// Code that D3 no-unbounded-variable-length-path must not flag. This file is test data: it is not
// compiled.

package com.example.graph;

import org.neo4j.driver.Session;
import org.springframework.data.neo4j.repository.query.Query;

class FriendQueries {
    // A path with a bound: exactly three, or an upper bound.
    static final String EXACT = "MATCH (a)-[*3]->(b) RETURN b";
    static final String TYPED_EXACT = "MATCH (a)-[:KNOWS*3]->(b) RETURN b";
    static final String BOUNDED = "MATCH (a)-[*1..5]->(b) RETURN b";
    static final String FROM_ZERO = "MATCH (a)-[:CHILD_OF*0..3]->(b) RETURN b";
    static final String UPPER_ONLY = "MATCH (a)-[*..4]->(b) RETURN b";
    static final String BOUNDED_WITH_PROPERTIES = "MATCH (a)-[:KNOWS*1..4 {since: 2020}]->(b) RETURN b";
    static final String BOUNDED_INCOMING = "MATCH (a)<-[:KNOWS*1..4]-(b) RETURN b";

    // A relationship with no `*`.
    static final String ONE_STEP = "MATCH (a)-[:KNOWS]->(b) RETURN b";
    static final String ONE_STEP_WITH_PROPERTIES = "MATCH (a)-[:KNOWS {since: 2020}]->(b) RETURN b";

    // A path inside a call that stops at the first match.
    static final String SHORTEST = "MATCH p = shortestPath((a)-[:KNOWS*]->(b)) RETURN p";
    static final String ALL_SHORTEST = "MATCH p = allShortestPaths((a)-[*]-(b)) RETURN p";

    // A Cypher parameter is not a range of the shape.
    static final String PARAMETER = "MATCH (a)-[*1..$depth]->(b) RETURN b";

    // Text that holds `*` and `]` and is not a Cypher path.
    static final String REGEX = "(\\d+)-[*+]";
    static final String GLOB = "src/[*]/main";
    static final String NO_NODE_BEFORE = "a-[:KNOWS*]->b";

    // A text block with a bounded path.
    static final String BLOCK = """
        MATCH (a)-[:KNOWS*1..4]->(b)
        RETURN b
        """;

    // Missed by design: a path built from parts, and a literal with a path in `shortestPath(..)`
    // and a second, unbounded path. A change that starts to flag them is noticed here.
    static String built(String range) {
        return "MATCH (a)-[:KNOWS*" + range + "]->(b) RETURN b";
    }

    static final String SHORTEST_AND_ANY = "MATCH p = shortestPath((a)-[*]->(b)), (b)-[*]->(c) RETURN p";

    // A path in a comment is not a string: (a)-[:KNOWS*]->(b).
    @Query("MATCH (a:Person {id: $id})-[:KNOWS*1..4]->(b:Person) RETURN b")
    List<Person> reachable(String id);

    void run(Session session) {
        session.run("MATCH (a)-[:KNOWS*1..3]->(b) RETURN b");
    }
}
