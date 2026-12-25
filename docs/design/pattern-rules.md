# Design: pattern rules

Status: **accepted** 2026-12-10, with the `ast-grep-core`, `ast-grep-config` and `ast-grep-language` dependencies, pinned to one exact version. A change to the design is a change to this document first.

Most of our rules are about the shape of code, and the shape of code can be checked exactly. This design is how proctor looks for those shapes, in every language it supports.

## The problem

Take the rule "never swallow an error". In Rust, a swallowed error looks like this:

```rust
match charge.refund() {
    Ok(receipt) => send(receipt),
    Err(_) => {}          // the refund failed, and nobody will ever know
}
```

In Java it looks like this:

```java
try {
    charge.refund();
} catch (Exception e) {
    // TODO
}
```

Different syntax, same crime. A 2014 study of production failures in distributed systems (Yuan et al., OSDI) found that 92% of catastrophic failures came from errors that were signalled and then handled badly, and 35% came from patterns this trivial: an empty handler, a handler that only logs, a TODO where the handling should be.

Searching the text won't find these reliably. `Err(_) => {}` can be spread over three lines, have a comment in it, or be one arm among many. We need to look at the code the way the compiler does.

## Before and after

**Before.** A reviewer, human or agent, has to notice the empty handler. Sometimes they do.

**After.** The rule finds every one, every time:

```
src/billing/refund.rs:212:9: required R1[no-swallowed-error] the error from `charge.refund()` is dropped, not handled: `Err(_) => {}`
  help: handle the error, pass it to the caller, or say in code why it's safe to ignore
```

## How proctor looks at code

proctor turns each source file into a **syntax tree**, the same structure a compiler builds: this is a `match`, this is one of its arms, this arm's pattern is `Err(_)` and its body is empty. A **pattern rule** describes a shape in that tree. If the shape appears, that's a finding.

We don't write the parser or the pattern language ourselves. proctor embeds **ast-grep**, an open-source tool built on the tree-sitter parsers that most editors use. ast-grep describes shapes in short YAML files: "a match arm whose pattern is `Err(...)` and whose body has no statements". Each supported language gets its own YAML file for each rule, because the syntax differs, but it's the same rule.

## Languages

| Language | Files | When |
|---|---|---|
| Rust | `.rs` | First. proctor is written in Rust, so it can check itself from day one. |
| Java | `.java` | Second, with #18 |
| TypeScript | `.ts`, `.mts`, `.cts`, `.tsx` | Third, with #19 |
| C# | `.cs` | Fourth, with #20 |

The rule is the unit of work and a language is a translation of it. A ticket that adds a **rule** adds it for every supported language. A ticket that adds a **language** brings every existing rule to it. A rule leaves a language out for one of four reasons, and has no pattern there; its explanation gives the reason (2026-12-26, [rules for one language](language-rules.md)):

1. The problem the rule checks for doesn't exist there, as for R7b in C# ([limits, flags and sleeps](limits-flags-and-sleeps.md)), C1 and M1 in Rust ([a catch of every error](catch-all.md), [a layer's role](layer-keyed-rules.md)), V1 in Rust and V3 in TypeScript ([values and secrets](values-and-secrets.md)).
2. The language's compiler checks it by default.
3. No source backs it there yet. The language is then a candidate for a later language edition.
4. A pattern there needs types, as for V3 in Rust ([values and secrets](values-and-secrets.md)).

The boundary rules L1 and L2 are an exception of another kind. They cover Rust, TypeScript and Java only, because only there does an import lead to a file ([layers](layers.md), [Java imports](java-imports.md)).

## What a rule is made of

Each rule lives in one folder:

```
src/rules/no_swallowed_error/
├── rule.rs          # the rule's name, short code, one-line summary, and the words of its message and fix
├── explain.md       # the long explanation that `proctor explain` prints
├── rust.yml         # the shape, in Rust
├── java.yml         # the shape, in Java (added with Java)
├── typescript.yml   # the shape, in TypeScript and TSX (added with TypeScript)
├── csharp.yml       # the shape, in C# (added with C#)
└── examples/
    ├── rust/bad.rs  # code the rule must catch; each line it must flag ends with `// proctor: expect`
    └── rust/good.rs # code the rule must leave alone
```

A boundary rule ([layers](layers.md)) is the exception: its folder holds no YAML, because its code is Rust, and its examples are a small example repository for each language, with a `config.toml` that holds the layer map.

A measure rule ([size limits](size-limits.md)) holds no YAML either, because it counts to a number that a repository can set. Its `rule.rs` holds the node kinds it counts, for each language, and the function that counts them. Its examples are a pattern rule's: a `bad` and a `good` file for each language, checked by the same test at the rule's default.

A pattern rule may name a role of a layer ([a layer's role](layer-keyed-rules.md)). It then runs only on the files of the layers that have that role. Its examples are a `bad` and a `good` file as usual, and a test through `proctor check` proves the layer.

**The YAML is the rule. The example files are its tests.**

- `bad.rs` is code the rule must catch. Each line it must flag ends with the comment `// proctor: expect`.
- `good.rs` is code the rule must leave alone.

The marker doesn't teach proctor anything. Only the YAML finds problems, in the examples and in real code alike. The marker is the expected answer that the test checks the YAML against.

One test runs every rule's YAML on its examples, in every language, and checks three things:

1. The `bad` and `good` files exist. A rule can't claim a language it has no tests for.
2. The lines the YAML flags in `bad` are exactly the marked lines. A marked line with no finding means the rule misses something. A finding on an unmarked line means the rule fires too widely.
3. The YAML flags nothing in `good`.

Put the marker on the line where the finding starts, outside the code being matched. A marker inside an empty handler would make the handler no longer empty. In TypeScript the grammar reads a comment straight after the `}` of a `catch` body as a comment inside the body, so an empty `catch` in the examples ends with `{};` and the marker comes after the `;`. A test cuts the YAML down to empty bodies only and checks that these examples are still flagged.

These tests matter more than they look. Our mutation testing proves that Rust tests can fail by breaking the Rust code and checking a test notices, but it can't break a YAML file. So for pattern rules, the example files are what prove the rule works. A change to a pattern starts with a new example that fails.

**A name that the file gives.** A shape can depend on a name that the file itself gives, such as the local name of an import: `import { setTimeout as sleep } from "node:timers/promises"` makes a call of `sleep(..)` a wait. A search for the import from each call costs the size of the file for each call, so the cost grows with calls times file size. A YAML holds the import part in an optional `imported` key instead, with two rules: `names` matches the nodes whose text is a name that the file gives, and `uses` matches a use of a name and captures it as `$NAME`. `names` runs once for each file. A use counts when the text of `$NAME` is one of the names found. A file with no name found has no use. The cost grows with the size of the file. `imported` does not replace `rule`: a node that `rule` or `uses` matches is one match, and `utils` serve both rules. F7 in TypeScript and TSX uses it ([limits, flags and sleeps](limits-flags-and-sleeps.md#f7-no-sleep-to-wait)). Other rules that look at imports (R7b, and the bare `sleep` of F7 in Rust) still search the file for each call.

The words of a finding live in `rule.rs`, not in the YAML, so each rule says things one way, in one place. They hold in every language that the rule runs on: R1's words say "handle the error, pass it to the caller, or say in code why it's safe to ignore", not "return it with `?`", which only Rust has. The explanation (`explain.md`) is a Markdown file that includes the rule's summary and fix, so it repeats them; a test (`tests/explain.rs`) fails when the explanation and `rule.rs` differ. The build has no way to put one text into the other without a new dependency or a change of the type of `explain`. A pattern can capture a name to slot into the message, for example "`get_current_profile` says *current* but takes any `person_id`".

## The first rule: never swallow an error (R1)

**In Rust**, it finds:

- a `match` arm `Err(..) => {}` or `Err(..) => ()`;
- `if let Err(..) = … {}` with an empty body;
- an `Err` arm, or `if let Err` body, that only logs: `println!`, `eprintln!`, `log::…!`, `tracing::…!`;
- `.ok();` on its own line, which turns a failure into nothing and throws it away.

It deliberately does **not** flag `let _ = something();`. That's Rust's way of saying "I'm ignoring this on purpose", and whether you're allowed to is a different rule (R2: use every result), which needs a design of its own ([limits, flags and sleeps](limits-flags-and-sleeps.md#r2-a-different-kind-of-rule) says why).

**In Java, TypeScript and C#**, each language's ticket makes the same sentence precise:
- an empty `catch`, or one that only logs;
- a handler whose only content is a TODO or FIXME;
- TypeScript's `.catch(() => {})`.

**A `catch` is a finding only when it drops the error (2026-12-12).** The first version of these three languages also flagged a `catch` of every error (`Exception` or `Throwable` in Java, `Exception` or a bare `catch` in C#, a bare `catch` in TypeScript) that has no `throw`, whatever else its body does. On a 2,000-file Java and TypeScript monorepo, about 43 of 78 R1 findings were handlers that do handle the error: they set an error state that the user sees, return a fallback value or a failure result, or record the failure in a job report. Each got the message that the error is dropped, which is false. That is far above the maintainer's bar of fewer than one false alarm in ten findings. The maintainer ruled on 2026-12-12 that R1 says what its words say: the handler drops the error. A `catch` of any type is a finding when its body is empty, holds only comments, or holds only logging. A `catch` of every error that does anything else is not a finding. Each language's sections below hold the detail, and Rust is unchanged. A catch of every error is C1's question ([a catch of every error](catch-all.md)).

**How Java does it (#18).** A finding starts at the `catch` keyword, so a marker goes at the end of the line that holds `catch`.

- *Only logs* means that the body holds nothing but comments and calls that log: `System.out.…`, `System.err.…`, `e.printStackTrace()`, or a call on an object named `log`, `logger`, `LOG` or `LOGGER`.
- A comment never counts as handling. So a `catch` whose only content is a `TODO` or `FIXME` comment is caught by the same shape as an empty one; the examples have a case for each.
- *The type of the `catch` does not matter.* A `catch` of `Exception` or `Throwable` (alone, in a multi-catch or with the `java.lang.` prefix) that does real work, such as setting a value or returning a fallback, is not a finding. Until 2026-12-12 a catch of every error with no `throw` was a finding whatever else the body did; the false-alarm rate above ended that. The examples keep these forms in `good.java` as near misses.
- *Limits, on record.* R1 in Java reads the shape of the body, not what the code does. It does not flag a `catch` whose body is only `;`, because the `;` counts as something the body does. It does not flag a log call inside an `if` (or any other statement), because only a body of bare log calls and comments counts as only logging. It does not flag a fluent logger such as `logger.atWarn().log(..)`, because the receiver of `log` is the call `logger.atWarn()`, not a name in the list. Each of these is a missed finding, not a false one.

**How TypeScript does it (#19).** `.ts`, `.mts` and `.cts` files are read with the TypeScript grammar, and `.tsx` files with the TSX grammar, because the first cannot read JSX. They are two languages (`typescript` and `tsx`) with their own examples. They share one YAML, `typescript.yml`, because the two grammars give the same node kinds for what the rule matches. A finding of a `catch` starts at the `catch` keyword, so a marker goes at the end of the line that holds `catch`.

- *Only logs* means that the body holds nothing but comments and calls that log: any call on `console`, or a call on an object named `log`, `logger`, `LOG` or `LOGGER` (also `this.logger`).
- A comment never counts as handling, so a `catch` whose only content is a `TODO` or `FIXME` comment is caught by the same shape as an empty one.
- *A bare `catch`* is a `catch { … }` with no name for the error. It is a finding only when its body is empty, holds only comments, or holds only logging, like a `catch (e)`. A bare `catch` that does real work, such as setting an error state or returning a fallback value, is not a finding. Until 2026-12-12 a bare `catch` with no `throw` was a finding whatever else its body did; the false-alarm rate above ended that. TypeScript has no exception types in a `catch`, so there is no `Exception` or `Throwable` case.
- *A promise `.catch`* is a call `.catch(callback)` whose callback is an arrow function or a function expression with an empty body, a body that holds only comments and logging, or (for an arrow function) a call that only logs. The finding starts at the word `catch`, not at the start of the call chain, so a chain over many lines gives the line of its `catch`, and an `allow` comment goes on the line before it. The fingerprint does not use the word `catch` alone: it holds the whole call, with its receiver and its callback, so two promise catches in one function have two fingerprints. The rule decides this, not the language: the rule's TypeScript and TSX patterns set `offending_code: OffendingCode::EnclosingCall` in `LanguagePattern`, and a pattern that does not set it fingerprints the text it matched, also when that text is the method word of a call. `.then(a, b)` and `.catch(handler)` with a named handler are not findings.

**How C# does it (#20).** `.cs` files are read with the C# grammar (`tree-sitter-c-sharp` 0.23, through ast-grep's `tree-sitter-c-sharp` feature). The language is `csharp`, with its own examples and `csharp.yml`. A finding starts at the `catch` keyword, so a marker goes at the end of the line that holds `catch`.

- *Only logs* means that the body holds nothing but comments and calls that log: any call on `Console`, `Console.Error`, `Console.Out`, `Debug` or `Trace` (these five in this letter case), or a call on a receiver whose last name is `log` or `logger`, in any letter case and with or without a leading `_` (so `log`, `Log`, `_logger` and `this.logger` count). A name that only ends in those letters, such as `auditLogger`, does not. A call after `await` counts too.
- A comment never counts as handling, so a `catch` whose only content is a `TODO` or `FIXME` comment is caught by the same shape as an empty one.
- *The type of the `catch` does not matter.* A `catch` of `Exception` (also `System.Exception` and `global::System.Exception`) and a bare `catch` that do real work, such as setting a value or returning a fallback, are not findings. Until 2026-12-12 they were findings when the body had no `throw`, whatever else it did; the false-alarm rate above ended that. The examples keep these forms in `good.cs` as near misses.
- *A `when` filter makes no difference.* The rule no longer asks whether a `catch` is broad, so `catch (Exception e) when (e is IOException)` is judged by its body like any other `catch`: it is a finding when its body is empty or only logs, and not otherwise.

## A deliberate exception, said in code

R1's fix says "or say in code why it's safe to ignore", so there has to be a way to say it. Without one, a single wrong finding on a required rule blocks the build for good, and people switch the whole rule off instead.

The way is a comment on the line before the finding, or at the end of its line, that names the rule and gives a reason:

```rust
// proctor: allow no-swallowed-error: a missing cache entry is the normal case
if let Err(_) = cache.remove(key) {}
```

- The reason is required. An `allow` with no reason doesn't suppress anything, and it's a finding of its own.
- An `allow` names one rule by its slug. There's no "allow everything".
- An `allow` that suppresses nothing is a finding too, so stale exceptions don't pile up.
- Suppressed findings still count. `check` reports them in its summary ("2 findings, 3 allowed"), and `jsonl` writes them with `"allowed": true` and the reason. An exception is visible and argued, never silent.
- The `agent` format never mentions `allow`, as the agent format's design rules. Choosing an exception is a person's call.

How it works in the first slice:

- **The comment.** `// proctor: allow <rule slug>: <reason>`, a `//` line comment that proctor finds in the syntax tree, so the same text in a string is not a comment. A doc comment (`///`) is not an `allow`. A block comment is not one either. The slug ends at the first `:` or space, and the reason is the text after the `:`.
- **The line it covers.** A comment that stands alone on its line covers the next line. A comment that follows code covers its own line. It suppresses every finding of the named rule that *starts* on that line. A blank line between the comment and the finding is too far.
- **Three findings of its own.** Each is a finding of the rule `allow-needs-reason` (A1), `allow-names-unknown-rule` (A2) or `allow-suppresses-nothing` (A3), at the place of the comment. They are always `required`: an exception that nobody argued must not pass. They are not in the rule registry, so a repository cannot turn them off, and no `allow` can name them. A comment gets at most one of them: an unknown rule first, then no reason, then nothing to suppress.
- **A rule that does not run.** A comment that names a rule that doesn't run (off by `[rules]`, or in no pack that is on) suppresses nothing, so it is a finding of its own (A3) like any stale comment. There is one exception: when no rule runs, no comment is read at all, because a repository that turns no rule on is not affected by proctor (`docs/foundations.md`, Scope rule 4). While any rule runs (in the meaning of [packs](packs.md)), a rule that proctor has no entry for is an error (A2), so a typo shows at once.
- **Two comments for one finding.** The first comment gives the reason, and neither comment is stale.
- **What an allowed finding does.** It never fails the check, whatever its level or `--strict`. `concise` prints no line for it. The summary counts it apart from the findings: `1 finding (1 required, 0 flagged, 0 report-only) in 2 files, 1 allowed, 0.21s`. `jsonl` writes it with `"allowed": true` and `"reason"` after the other fields. A line of a finding that is not allowed has neither field, so the line of a finding is the same as before. An allowed report-only finding is written to the findings log in the same way.

## Size and speed

Every language proctor parses makes the binary bigger. The generated parser for C# alone is about 40 MB of C source. The hook runs on every tool call, so if proctor gets slow to start, every agent action gets slower.

So the first slice, with Rust alone, measures three things on the release build, and every ticket that adds a language measures them again:
- the binary's size;
- how long `proctor --version` takes;
- how long one hook call takes.

The results go in this document, one row per ticket, so a jump shows which language caused it. The budget for a hook call is 50 milliseconds. If we blow it, the hook gets split from the parsers in a later design.

| Ticket | Languages | Release binary | `proctor --version` | One hook call |
|---|---|---|---|---|
| #13 `proctor check` reports R1 | Rust | 6.5 MiB (6,783,168 bytes) | 29.8 ms ± 4.3 ms | 27.2 ms ± 18.3 ms |
| #18 Java joins proctor and brings R1 | Rust, Java | 7.1 MiB (7,492,880 bytes) | 30.2 ms ± 3.9 ms | 23.1 ms ± 3.0 ms |
| #19 TypeScript joins proctor and brings R1 | Rust, Java, TypeScript, TSX | 9.9 MiB (10,398,064 bytes) | 29.8 ms ± 6.1 ms | 21.8 ms ± 5.0 ms |
| #20 C# joins proctor and brings R1 | Rust, Java, TypeScript, TSX, C# | 15.1 MiB (15,783,536 bytes) | 24.7 ms ± 10.1 ms | 24.1 ms ± 9.6 ms |

How the rows were measured: `cargo build --release` on macOS (arm64) with the default release profile, then `hyperfine -N --warmup 10 --runs 200` (mean ± standard deviation). The hook call is `proctor hook pre-tool` with a code-search call on stdin, in a repository whose `.proctor/config.toml` holds one gate that denies the call, so the call reads the configuration and prints a refusal. In every row, both times are inside the 50 millisecond budget. The Java grammar adds about 0.6 MiB and no measurable start-up time. The TypeScript and TSX grammars add about 2.8 MiB, and no measurable start-up time or hook-call time. The C# grammar adds about 5.2 MiB, the most of any language so far, and no measurable start-up time or hook-call time: the hook call stays at about half of the 50 millisecond budget, and the larger standard deviation of the #20 row comes from a few slow outliers (the slowest run was 157.7 ms), not from a slower typical call. A start-up time on macOS includes the system's check of a new binary, so a Linux time can be lower.

## For the implementer

```diff
 src
+├── language.rs     # the Language enum, which file extensions map to which language, and each grammar
+├── pattern.rs      # load each YAML once, then find its matches in a file and turn them into findings
+├── allow.rs        # read the `allow` comments, mark the findings they cover, and add the findings about the comments
+└── rules/no_swallowed_error/…
```

```rust
pub enum Language { Rust, Java, TypeScript, Tsx, CSharp }
pub struct LanguagePattern { pub language: Language, pub yaml: &'static str, pub offending_code: OffendingCode }
pub enum OffendingCode { Matched, EnclosingCall }   // what a fingerprint holds: the matched text, or the whole call of a matched method word
```

- The YAML files and `explain.md` are built into the binary with `include_str!`, so a missing file stops the build.
- Each pattern is parsed once per run and reused for every file.
- A pattern that ast-grep can't parse is a bug in proctor, not a mistake by the user. The example test catches it before release, and if one ever slips through, `check` exits 2 instead of quietly skipping the rule.
- ast-grep's crates are version 0.x, and their Rust interface is thinly documented. We pin one exact version and move it on purpose, with the examples and the output tests as the safety net. The C# parser is the one that version requires.

## How we'll know it works (first slice: the engine plus R1 for Rust)

1. The example test passes for R1 in Rust, and fails when a pattern line is removed from the YAML. The report shows that failure.
2. `proctor check` on a repository with R1 set to `required` and a copy of `bad.rs` reports every marked case with the rule's message and fix, and exits 1.
3. proctor's own code passes R1. Either it already has no swallowed errors, or this change fixes the ones it finds.
4. cargo-deny passes with the new dependencies.
5. An `allow` with a reason suppresses its finding, and the summary counts it. An `allow` with no reason, one naming an unknown rule, and one that suppresses nothing are each a finding.
6. The size, startup and hook-call measurements for Rust alone are recorded in this document.

## Dependencies

**`ast-grep-core`, `ast-grep-config` and `ast-grep-language`**, pinned to one exact version, plus the language parsers they bring in for the languages we turn on. The research recommended this: it's the only fast library with parsers for all four languages and a pattern language we don't have to write ourselves. It's your call.
