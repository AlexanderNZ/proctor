// Code that D3 no-unbounded-variable-length-path must flag. Each flagged line ends with the
// expect marker, and a finding starts where the string literal starts. This file is test data: it
// is not compiled.

package com.example.graph;

import org.neo4j.driver.Session;
import org.springframework.data.neo4j.repository.query.Query;

class FriendQueries {
    // One marked line for each unbounded form of the shape table.
    static final String ANY_TYPE = "MATCH (a)-[*]->(b) RETURN b"; // proctor: expect
    static final String ONE_TYPE = "MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
    static final String WITH_VARIABLE = "MATCH (a)-[r:KNOWS*]->(b) RETURN r"; // proctor: expect
    static final String WITH_PROPERTIES = "MATCH (a)-[:KNOWS* {since: 2020}]->(b) RETURN b"; // proctor: expect
    static final String NO_PROPERTY_GAP = "MATCH (a)-[:KNOWS*{since: 2020}]->(b) RETURN b"; // proctor: expect
    static final String OPEN_RANGE = "MATCH (a)-[*2..]->(b) RETURN b"; // proctor: expect
    static final String TYPED_OPEN_RANGE = "MATCH (a)-[:KNOWS*1..]->(b) RETURN b"; // proctor: expect
    static final String EMPTY_RANGE = "MATCH (a)-[*..]->(b) RETURN b"; // proctor: expect
    static final String ZERO_OPEN_RANGE = "MATCH (a)-[:KNOWS*0..]->(b) RETURN b"; // proctor: expect
    static final String SPACED_RANGE = "MATCH (a)-[:KNOWS* 2 .. ]->(b) RETURN b"; // proctor: expect
    static final String SEVERAL_TYPES = "MATCH (a)-[r:KNOWS|LIKES*]->(b) RETURN b"; // proctor: expect
    static final String WITH_SPACES = "MATCH (a) -[:KNOWS*]-> (b) RETURN b"; // proctor: expect
    static final String INCOMING = "MATCH (a)<-[:KNOWS*]-(b) RETURN b"; // proctor: expect
    static final String SECOND_STEP = "MATCH (a)-[:LIVES_IN]->(c)-[:ROAD*]->(d) RETURN d"; // proctor: expect
    static final String LOWER_CASE = "match (a)-[:knows*]->(b) return b"; // proctor: expect

    // A Cypher text kept in an annotation, away from the call that runs it.
    @Query("MATCH (a:Person {id: $id})-[:KNOWS*]->(b:Person) RETURN b") // proctor: expect
    List<Person> reachable(String id);

    // A Cypher text in the call that runs it, and a path next to a bounded one.
    void run(Session session) {
        session.run("MATCH (a)-[:KNOWS*]->(b) RETURN b"); // proctor: expect
        session.run("MATCH (a)-[:KNOWS*1..3]->(b), (b)-[:KNOWS*]->(c) RETURN c"); // proctor: expect
    }
}
