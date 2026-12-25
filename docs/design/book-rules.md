# Design: rules from the book library (overview)

Status: **accepted** 2026-12-26: the maintainer took the recommended answer to every question in the six designs, and named the new packs `database`, `complexity`, `http` and `domain-model`. This page ties six designs together. It holds no rule of its own: it states what the six share, settles their codes, and puts their questions in the order to rule them.

Seven research agents mined 30 books in the maintainer's library for rules that a tool can check from one file's syntax. They found 96 candidates, 37 of them strong. The strongest became these six designs. Each one had a blind review and then a scoped re-review, and each review's findings are resolved in the text.

## The six designs

| Design | Rules (working names) | Pack | Recommended levels |
|---|---|---|---|
| [Values and secrets](values-and-secrets.md) | S1 `no-hardcoded-secret`, V1 `no-return-null-collection`, V2 `no-float-literal-equality`, V3 `no-assertion-side-effects` | `core` | S1 and V1 `required`, V2 `flagged`, V3 `required` |
| [Rules for one language](language-rules.md) | J1 to J5 (Java), CS1 to CS4 (C#), TS1 to TS3 (TypeScript), RS1 (Rust); PY1 and PY2 wait for Python | `core` | mostly `required`, TS3 `report-only` |
| [Data access](data-access.md) | D1 `no-query-in-loop`, D2 `no-sql-string-concatenation`, D3 `no-unbounded-variable-length-path` | new `database` | all `flagged` |
| [A stack trace in a response](stack-trace-in-response.md) | H1 `no-stack-trace-in-response` | new `http` | `required` |
| [A layer's role, and M1](layer-keyed-rules.md) | M1 `no-public-setter-on-value-equal-class`, and the `role` key on a layer | new `domain-model` | `flagged` |
| [Size limits](size-limits.md) | X2 `no-deep-nesting`, X1 `no-long-parameter-list`, and `[thresholds]` | new `complexity` | `flagged`, if a measurement passes |

## What the six share

Three sentences are the same, word for word, in every design that needs them. A ruling on one is a ruling on all.

1. **The test for `core`:** "`core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack."
2. **Why a rule leaves a language out:** one of four reasons, which its explanation gives. The problem doesn't exist there; the language's compiler checks it by default; no source backs it there yet, and the language is then a candidate for a later language edition; or a pattern there needs types. The full sentence is in [rules for one language](language-rules.md) § The work.
3. **`docs/foundations.md` line 7:** "turns language-agnostic programming rules into deterministic checks" becomes "turns programming rules, each in the languages where it holds, into deterministic checks".

And one mechanism: **a trial note leaves out a rule whose languages have no checked file in the repository** ([rules for one language](language-rules.md) § The policy). Without it, a Rust-only repository would read twelve Java, C# and TypeScript rules in its trial note on every run.

## The codes

A code is a nickname, and [layers](layers.md) question 6 settled how a new one is made: the pack's letter, then a number.

| Pack | Letter | Codes |
|---|---|---|
| `core` | C (C1 is taken) | C2 onward, in the order the rule tickets land. Until then the designs use working names: S1, V1 to V3, J1 to J5, CS1 to CS4, TS1 to TS3, RS1 |
| `database` | D | D1 `no-query-in-loop`, D2 `no-sql-string-concatenation`, D3 `no-unbounded-variable-length-path` |
| `complexity` | X (C is `core`'s) | X1 `no-long-parameter-list` (edition 1), X2 `no-deep-nesting` (edition 2) |
| `http` | H | H1 `no-stack-trace-in-response` |
| `domain-model` | M | M1 `no-public-setter-on-value-equal-class` |

The codes of the four new packs are final, and the designs use them. The `core` rules keep their working names until each rule's ticket lands, because a ticket's text and its tests quote them. The ticket that lands a `core` rule writes its final code.

## The questions, in the order to rule them

**Ruled, 2026-12-26.** The maintainer took every recommendation below, and in every design, and named the new packs `database`, `complexity`, `http` and `domain-model`.

The six designs ask 62 questions, each with a recommendation and the other choices. Six of them shape the rest, so rule these first:

1. **The policy for a rule that holds in some languages only** ([rules for one language](language-rules.md) question 1). Recommended: (e), one rule per idea in a topical pack, naming its languages, with the three shared sentences above. Every other design is written to this answer.
2. **The trial-note filter by language** ([rules for one language](language-rules.md) question 8). Recommended: yes.
3. **The new packs:** `database`, `http` (not `api`), `domain-model` and `complexity` (the pack question in each design). Recommended: all four. A pack's name and needs are permanent.
4. **S1 at `required`, and what its trial means** ([values and secrets](values-and-secrets.md) questions 3 to 5). Recommended: `required`, only after S1 runs `report-only` on two more repositories and on proctor, with a stop for a new ruling if the counts are high.
5. **One repository list of test paths, `check.test-paths`** ([values and secrets](values-and-secrets.md) question 7). Recommended: yes. Later rules can use it too.
6. **The code of the domain pack** (above). Ruled: the pack is `domain-model`, so its letter is its own, M.

The rest are local: a shape, a slug, a level, a count. Each design's recommendation can be taken as it stands, or ruled one by one.

## The order of the work

Each design lists its own tickets. Across the six, the independent pieces can run side by side. The ones that change the engine come first:
- the languages line and the trial-note filter ([rules for one language](language-rules.md) ticket 1);
- `check.test-paths` ([values and secrets](values-and-secrets.md) ticket 1);
- the measure kind ([size limits](size-limits.md) ticket 1);
- the `role` key ([a layer's role](layer-keyed-rules.md) ticket 1);
- the fingerprint change and the shared import gates ([data access](data-access.md) tickets 1 and 2).

The candidates that weren't designed, the research's raw findings and the review files are outside this repository: they hold about 200 book quotes.
