# no-unbounded-variable-length-path (D3)

A variable-length path with no upper bound can walk the whole graph.

## What it catches

A string that holds a Cypher variable-length path with no upper bound, in Java, TypeScript, TSX, C# and Rust. In Cypher, `(a)-[:KNOWS*]->(b)` follows `KNOWS` relationships to any depth. On a small graph it returns at once. On a real one it walks the whole connected graph and times out.

The rule does not use the list of database calls that D1 and D2 use. A path like this is its own mark: little other text in a program looks like it. And Cypher is often kept in a constant, in an annotation (Spring Data Neo4j's `@Query`) or in a file of query strings, away from the call that runs it. So the rule reads every string literal:

| Language | The literals it reads |
|---|---|
| Java | strings and text blocks |
| C# | strings, verbatim strings (`@"…"`), raw strings (`"""…"""`) and interpolated strings (`$"…"`, `$@"…"`, a raw `$"""…"""`) |
| TypeScript and TSX | strings, and template literals with their text parts and their `${..}` holes |
| Rust | strings and raw strings, also in the arguments of a macro call such as `format!` and `query!` |

**The shape**, in the text of one literal: a relationship pattern after a node, which is `)`, then optional white space, `-` or `<-`, optional white space and `[`. Inside the brackets: an optional variable and types (`r`, `:KNOWS`, `r:KNOWS|LIKES`), then `*`, then a range, then `]` or a property map `{…}`. The path is unbounded when the range has no number at all, or has `..` with no number after it.

| Flagged | Not flagged |
|---|---|
| `[*]`, `[:KNOWS*]`, `[r:KNOWS*]`, `[:KNOWS* {since: 2020}]` | `[*3]`, `[:KNOWS*3]`: exactly three |
| `[*2..]`, `[:KNOWS*1..]` | `[*1..5]`, `[:CHILD_OF*0..3]`, `[*..4]`: an upper bound |
| `[*..]` | `*1..${depth}` and `*1..{depth}`: an interpolation is a bound |
| `(a) -[:KNOWS*]-> (b)`, with white space, and `(a)<-[:KNOWS*]-(b)` | a literal that holds `shortestPath(` or `allShortestPaths(`: the engine stops at the first match |
| | `[:KNOWS]`, a relationship with no `*` |

Text between `*` and `]` that is not a range is not a path, and is not flagged: `"(\\d+)-[*+]"`, a regex, is not Cypher. A Cypher parameter such as `[*1..$depth]` is not a range in this shape, so it is not flagged either. Cypher does not accept a parameter there, so such text never runs.

A literal that holds `shortestPath(` or `allShortestPaths(` is not flagged at all. That is simpler than finding which path stands inside the call.

A finding starts at the literal, so an `allow` goes on the line above the line where the literal starts. For a text block or a raw string over many lines, that is the line where the literal opens, not the line of the path. Its fingerprint holds the literal.

## Why it matters

*Graph Databases* (Ian Robinson, Jim Webber and Emil Eifrem), "Finding colleagues with particular interests": "However, long variable-length paths can be relatively inefficient. When writing such queries, it is advisable to restrict variable-length paths to as narrow a scope as possible." Its "Email reply example": "Cypher makes it easy to look for replies-to-replies-to-replies, and so on to an arbitrary depth (though we limit it to depth four here)". Every example in that book that uses the pattern has a bound.

*The Practitioner's Guide to Graph Data* (Denise Gosnell and Matthias Broecheler) is blunter: "we strongly advise teams not to create production platforms with unbounded and unlimited traversals."

The fix is an upper bound, such as `*1..4`. Use the smallest bound that the query needs.

## False alarms and what to do

- **A graph whose shape ends every path,** such as a tree walked from its leaves to a fixed root. *Graph Databases* calls this out in "Finding the shortest delivery route using Cypher", and still writes bounded patterns elsewhere. Answer: the tree's real depth as the bound, or an `allow` that names the shape.
- **Exploration in tests, notebooks and scripts.** Gosnell: "For developmental purposes, the ability to explore and discover makes sense." Answer: an `allow`, or `check.exclude` for a folder of scripts.
- **A Cypher path written as test data,** in a string of the test code of a tool like proctor itself. Answer: an `allow`, or test data read from a file that the repository excludes.
- **Text that looks like a Cypher path and is not one,** such as a diagram in a help string. Answer: an `allow`.
- **A C# or Rust interpolation with a format specifier in the range,** such as `*1..{depth:N}`. The rule can't tell `{depth:N}` from a property map, `{since: 2020}`: both are a brace, a name and a colon. Answer: format the number before it goes into the text, or an `allow`.

## What it misses, by design

- **A path built from parts:** `"MATCH (a)-[:KNOWS*" + range + "]->(b)"`. Neither literal holds the whole pattern.
- **A literal with `shortestPath(..)` and a second, unbounded path.**
- **Newer Cypher's quantified path patterns,** such as `((a)-[:KNOWS]->(b))+` and `{1,}`. The books are older than they are. They can join later as a new form.
- **Gremlin's `repeat()` with no `times(..)` or `limit(..)`,** which is the same mistake in another query language.
- **Cypher in its own files** (`.cypher`), which proctor does not read.
