// Code that D3 no-unbounded-variable-length-path must not flag. This file is test data: it is not
// compiled.

using Neo4j.Driver;

namespace Example.Graph;

public class FriendQueries
{
    // A path with a bound: exactly three, or an upper bound.
    private const string Exact = "MATCH (a)-[*3]->(b) RETURN b";
    private const string TypedExact = "MATCH (a)-[:KNOWS*3]->(b) RETURN b";
    private const string Bounded = "MATCH (a)-[*1..5]->(b) RETURN b";
    private const string FromZero = "MATCH (a)-[:CHILD_OF*0..3]->(b) RETURN b";
    private const string UpperOnly = "MATCH (a)-[*..4]->(b) RETURN b";

    // An interpolation in the range is a bound.
    private static string Depth(int depth) => $"MATCH (a)-[:KNOWS*1..{depth}]->(b) RETURN b";
    private static string OnlyDepth(int depth) => $"MATCH (a)-[:KNOWS*{depth}]->(b) RETURN b";
    private static string UpperDepth(int depth) => $"MATCH (a)-[:KNOWS*..{depth}]->(b) RETURN b";
    private static string RawDepth(int depth) => $"""MATCH (a)-[:KNOWS*1..{depth}]->(b) RETURN b""";

    // A relationship with no `*`.
    private const string OneStep = "MATCH (a)-[:KNOWS]->(b) RETURN b";

    // A path inside a call that stops at the first match.
    private const string Shortest = "MATCH p = shortestPath((a)-[:KNOWS*]->(b)) RETURN p";
    private const string AllShortest = @"MATCH p = allShortestPaths((a)-[*]-(b)) RETURN p";

    // A Cypher parameter is not a range of the shape.
    private const string Parameter = "MATCH (a)-[*1..$depth]->(b) RETURN b";

    // Text that holds `*` and `]` and is not a Cypher path.
    private const string Regex = @"(\d+)-[*+]";

    // Missed by design: a path built from parts, and a literal with a path in `shortestPath(..)`
    // and a second, unbounded path. A change that starts to flag them is noticed here.
    private static string Built(string range) => "MATCH (a)-[:KNOWS*" + range + "]->(b) RETURN b";
    private const string ShortestAndAny = "MATCH p = shortestPath((a)-[*]->(b)), (b)-[*]->(c) RETURN p";

    // A path in a comment is not a string: (a)-[:KNOWS*]->(b).
    public void Run(ISession session)
    {
        session.Run("MATCH (a)-[:KNOWS*1..3]->(b) RETURN b");
    }
}
