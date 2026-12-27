// Code that D3 no-unbounded-variable-length-path must flag. Each flagged line ends with the
// expect marker, and a finding starts where the string literal starts. This file is test data: it
// is not compiled.

using Neo4j.Driver;

namespace Example.Graph;

public class FriendQueries
{
    // One marked line for each unbounded form of the shape table.
    private const string AnyType = "MATCH (a)-[*]->(b) RETURN b"; // proctor: expect
    private const string OneType = "MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
    private const string WithVariable = "MATCH (a)-[r:KNOWS*]->(b) RETURN r"; // proctor: expect
    private const string WithProperties = "MATCH (a)-[:KNOWS* {since: 2020}]->(b) RETURN b"; // proctor: expect
    private const string OpenRange = "MATCH (a)-[*2..]->(b) RETURN b"; // proctor: expect
    private const string TypedOpenRange = "MATCH (a)-[:KNOWS*1..]->(b) RETURN b"; // proctor: expect
    private const string EmptyRange = "MATCH (a)-[*..]->(b) RETURN b"; // proctor: expect
    private const string WithSpaces = "MATCH (a) -[:KNOWS*]-> (b) RETURN b"; // proctor: expect
    private const string Incoming = "MATCH (a)<-[:KNOWS*]-(b) RETURN b"; // proctor: expect

    // The other kinds of string literal: verbatim, raw, interpolated and their mixes.
    private const string Verbatim = @"MATCH (a)-[:KNOWS*]->(b) RETURN b"; // proctor: expect
    private const string Raw = """MATCH (a)-[:KNOWS*]->(b) RETURN b"""; // proctor: expect
    private static string Interpolated(string id) => $"MATCH (a {{id: '{id}'}})-[:KNOWS*]->(b) RETURN b"; // proctor: expect
    private static string VerbatimInterpolated(string id) => $@"MATCH (a)-[:KNOWS*]->(b) WHERE a.id = {id} RETURN b"; // proctor: expect
    private static string InterpolatedVerbatim(string id) => @$"MATCH (a)-[:KNOWS*]->(b) WHERE a.id = {id} RETURN b"; // proctor: expect
    private static string RawInterpolated(string id) => $"""MATCH (a)-[:KNOWS*]->(b) WHERE a.id = {id} RETURN b"""; // proctor: expect
    private static string InterpolatedProperties() => $"MATCH (a)-[:KNOWS* {{since: 2020}}]->(b) RETURN b"; // proctor: expect

    // A Cypher text in the call that runs it, and a path next to a bounded one.
    public void Run(ISession session)
    {
        session.Run("MATCH (a)-[:KNOWS*]->(b) RETURN b"); // proctor: expect
        session.Run("MATCH (a)-[:KNOWS*1..3]->(b), (b)-[:KNOWS*]->(c) RETURN c"); // proctor: expect
    }
}
