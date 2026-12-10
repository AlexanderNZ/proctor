# Design: pattern rules

Status: **proposed**, waiting for maintainer approval.

## The problem

Most rules in proctor's rule set are about the shape of code: an error handler that does nothing, a method name that promises more than its signature gives, two adjacent parameters of the same raw type. A pattern over the syntax tree finds them deterministically. This design is how proctor parses source files and runs one rule's patterns in every supported language. It is the first `RuleKind` of `docs/design/check-engine.md`.

## Languages

| Language | Extensions | First supported by |
|---|---|---|
| Rust | `.rs` | the first slice, so proctor checks itself from day one |
| Java | `.java` | a ticket that adds the language |
| TypeScript | `.ts`, `.mts`, `.cts`, `.tsx` (the TSX grammar for `.tsx`) | a ticket that adds the language |
| C# | `.cs` | a ticket that adds the language |

A ticket that adds a language adds its grammar and the patterns of **every existing rule** for it, with their examples. A ticket that adds a rule adds the patterns for **every supported language**. The rule is the unit of work; a language is a translation of it.

## Parsing and matching

proctor embeds ast-grep as a library: `ast-grep-core`, `ast-grep-config` and `ast-grep-language`, each pinned to one exact version (`=0.51.3` today), with only the grammars of the supported languages enabled. ast-grep is tree-sitter based. Its YAML rule language expresses the patterns (kinds, `has`, `inside`, `not`, regex on text) without hand-written tree walks.

The crates are pre-1.0 and their Rust API is thinly documented. The version moves only by a deliberate change, with the snapshot tests and the rule examples as the guard. The C# grammar is the one ast-grep 0.51.3 requires (0.23).

## A rule's files

```
src/rules/<slug>/
├── rule.rs              # the RuleSpec: id, code, summary, explain, and the pattern table
├── explain.md           # the explain text (included at compile time)
├── rust.yml             # one ast-grep rule per supported language
├── java.yml
├── typescript.yml
├── csharp.yml
└── examples/
    ├── rust/bad.rs      # each line that must be found ends with the marker comment `proctor: expect`
    ├── rust/good.rs     # code that must produce no finding
    └── …                # the same pair for each supported language
```

- The YAML files and `explain.md` are compiled in with `include_str!`. A missing file is a compile error.
- A pattern carries no message text. The rule's message and fix come from `rule.rs`, so each rule's words live in one place. A pattern may capture a name (a metavariable), and the message template uses it: "`getCurrentProfile` says `current` but takes `personId: UUID`".
- The marker comment is the line comment of each language (`// proctor: expect` in Rust, Java, TypeScript and C#).

## The example test

One test runs over the whole registry. For each rule and each supported language:

1. The `bad` and `good` examples exist (a missing pair fails the test, so a rule cannot claim a language it does not cover).
2. Every finding in `bad` is on a line with the marker, and every marker line has a finding.
3. `good` has no finding.

The examples are the specification of each rule. cargo-mutants does not mutate YAML, so the examples, not the mutation gate, prove that a pattern can fail. A ticket that changes a pattern changes its examples first, and shows the new example failing before the pattern changes.

## The first rule: `no-swallowed-error` (R1)

**What it finds:** an error handler that hides the error. That is a handler that is empty, only logs, or only holds a TODO or FIXME comment, and a catch of the most general error type that does not rethrow. Sources: Yuan et al., OSDI 2014, found 92% of catastrophic failures came from mishandled non-fatal errors, and 35% from these trivial patterns.

**Rust** (the first slice):
- a `match` arm `Err(..) => {}` or `Err(..) => ()`;
- an `if let Err(..) = … {}` with an empty body;
- an `Err` arm or `if let Err` body whose only statements are logging macros (`println!`, `eprintln!`, `log::…!`, `tracing::…!`);
- `.ok();` as a whole statement, which turns a `Result` into an `Option` and drops it.

`let _ = <expression>;` is not R1. It is the explicit discard that R2 (check every result) allows, and R2 is a separate rule.

**Java, TypeScript and C#** come with their language tickets. Each is defined by the same sentence above, made precise by its examples: an empty or log-only `catch`; `catch (Exception | Throwable …)` (Java), `catch (Exception …)` (C#) or a bare `catch` (TypeScript, C#) that does not rethrow; a TODO or FIXME as the only content of a handler; and TypeScript's `.catch(() => {})`.

## Program design

```diff
 src
+├── language.rs        # Language (closed enum), the extension table, the ast-grep grammar for each
+├── pattern.rs         # LanguagePattern, compile once, find(spec, file) -> Vec<Finding>
+└── rules/no_swallowed_error/…   # the first rule, laid out as above
```

```rust
pub enum Language { Rust /* , Java, TypeScript, Tsx, CSharp: added by their tickets */ }
pub struct LanguagePattern { pub language: Language, pub yaml: &'static str }
```

- Each pattern is parsed once per process and reused for every file.
- A pattern that ast-grep cannot parse is a bug in proctor, not a user error. The example test fails on it, and at run time it is an internal error (exit 2), never a silent skip.

## Size and speed

Each grammar adds generated C code to the binary; the C# grammar alone is about 40 MB of C source. The ticket that adds the last of the four languages measures, on the release build:

- the binary size;
- the start-up time of `proctor --version`;
- the time of a `proctor hook pre-tool` round trip, with `hyperfine -N`.

The figures go into this document. If the hook's start-up rises above the budget (50 ms), the hook path is split from the grammars (a later design).

## Acceptance (first slice: the engine with `no-swallowed-error` for Rust)

1. The example test passes for `no-swallowed-error` in Rust, and fails when a marker line's pattern is removed from the YAML (a red proof in the report).
2. `proctor check` on a repository with `no-swallowed-error = "required"` and a `bad.rs` copy reports each case with the rule's message and fix, and exits 1.
3. proctor's own repository passes `proctor check` with the rule `required`. That means proctor's own code has no swallowed error, or the change fixes those that exist.
4. cargo-deny passes with the new dependencies: their licences, and no banned or unknown sources.

## Dependencies

**`ast-grep-core`, `ast-grep-config` and `ast-grep-language`**, pinned exactly, with the grammars they bring for the enabled languages. This is the decision that research recommended: it is the only fast library with grammars for all four languages and a rule language that needs no tree walks. It is a maintainer decision.
