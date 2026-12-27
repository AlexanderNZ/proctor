# Design: rules that hold in one language (J1 to J5, CS1 to CS4, TS1 to TS3, RS1)

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency.

The strongest rules in the language books are about one language. `async void` exists only in C#. `wait` and `notify` are Java's. `String` as a type is TypeScript's trap, and the `// SAFETY:` proof is Rust's. proctor's rule is that a rule covers every supported language. About half of these rules could join under its existing exception, a language where the problem doesn't exist; the rest can't. This design proposes a policy that lets them in: each rule names its languages, gives a reason for each supported language it leaves out, and is put on trial only in a repository that has a file in one of its languages. Under that policy it designs thirteen rules: five for Java, four for C#, three for TypeScript and one for Rust. Two more, for Python, wait for a design that adds Python as a fifth language.

The policy changes the first sentence of `docs/foundations.md`, which says proctor "turns language-agnostic programming rules into deterministic checks". The new words are "turns programming rules, each in the languages where it holds, into deterministic checks". Question 1 asks the maintainer to rule on that knowingly.

## The problem

Each rule below is a mistake that compiles, passes its tests, and that the book of its language warns against, most of them with "never", "must" or "always":

- *Effective Java* (Joshua Bloch), Item 81: "Always use the wait loop idiom to invoke the `wait` method; never invoke it outside of a loop."
- *Java Concurrency in Practice* (Brian Goetz and others; JCIP below), 13.1: "Failing to use finally to release a Lock is a ticking time bomb."
- *More Effective C#* (Bill Wagner), Item 28: "Don't write `async void` methods because errors are hidden from callers."
- *Effective TypeScript* (Dan Vanderkam), Item 43: "Never return an `any` type from a function. This will silently lead to the loss of type safety for code that calls the function."
- *Rust for Rustaceans* (Jon Gjengset), chapter 9: "you should also document all unsafe implementations and blocks—think of this as providing proof that you do indeed uphold the contract the operation in question requires."

Each has a linter that already checks it, named in its section. proctor still earns a place: it runs where those linters don't, on an agent's edit in a hook, with no build and no configuration of the language's own tools.

What they find is a separate question. These counts were made on a 2,000-file Java and TypeScript monorepo by the author, 2026-12-26, with `git grep`: a text search, not the rules.[^counts] The Java rules would find nothing there. A text search finds 12 `catch (InterruptedException …)`, each restoring the interrupt; 6 `equals(Object)`, each beside a `hashCode()`; 3 double-checked locks, each through a local copy of a field that is declared `volatile`; no `wait` call and no `.lock();` statement. In TypeScript, no `any` return type. 27 lines put `String`, `Number` or `Boolean` after a colon, and all 27 are value calls such as `id: String(i)`, which TS1 must leave alone. So most of these rules are a cheap guard: careful code doesn't trip them, and code that does is wrong. TS3 is the exception (§ TS3).

## Before and after

**Before.** None of these is a finding. A rule that holds in one language has no place in proctor.

**After.** A repository with `core` on gets each rule in a language it has, with the release that holds it, on trial at `report-only` until it moves `reviewed` on ([packs](packs.md)). Then `proctor check` reports:

```
src/main/java/com/example/orders/OrderQueue.java:57:13: required J1[no-wait-outside-loop] this `wait` isn't in a loop, so it can return before its condition holds; fix: call `wait` inside a `while` loop that tests the condition
src/Orders/OrderNotifier.cs:22:5: required CS1[no-async-void] this `async void` method hides its errors from every caller; fix: return `Task`, and await it
src/web/api.ts:14:17: required TS2[no-any-return-type] this function returns `any`, so its callers lose type checking; fix: declare the type it returns, or `unknown`
src/buffer.rs:88:5: required RS1[no-unsafe-without-safety-comment] this `unsafe` has no `SAFETY:` comment that says why it is sound; fix: write a `// SAFETY:` comment above it that names the invariant it relies on
```

and `proctor explain no-async-void` starts with `pack: core (edition 9); recommended level: required; languages: C#`.

## The policy: each rule names its languages

**Today.** `docs/foundations.md` says "A rule ticket covers every supported language", because "The rule is the unit of work and a language is a translation of it". A rule leaves a language out in these cases:

- **The problem doesn't exist there**: R7b `no-call-without-timeout` in C#, whose HTTP client has a default timeout, and C1 `no-catch-all` in Rust, where a bug is a panic, not an `Err`.
- **The boundary rules.** L1 and L2 cover Rust, TypeScript and, since 2026-12-21, Java ([Java imports](java-imports.md)). C# waits for a design of its own. The foundations bullet still says "Rust and TypeScript"; the edits below bring it up to date.
- **A language can join a rule later**, at a later edition of its pack, and run on trial there. `Membership::later_languages` in `src/rules/mod.rs` holds it. Java joined L1 and L2 that way.

The rules here are the other way round. The thing they check is a feature of one language, or of two. For about half, the problem doesn't exist anywhere else, and today's exception lets them in: CS1, CS3, J2, TS1, TS3, and arguably CS4. For the rest, the construct exists in another language, but no source backs a rule there yet, or the compiler already checks it: C# has `unsafe` blocks (RS1), `Monitor.Enter` (J4), `Monitor.Wait` (J1), `Thread.Interrupt` (J3) and `dynamic` (TS2), and warns about `Equals` without `GetHashCode` (J5).

**Proposed.** A rule covers every supported language, except those it leaves out for one of four reasons, which its explanation gives:

1. **The problem doesn't exist there.** Today's exception.
2. **The language's compiler checks it by default.** proctor would only repeat it. (R2 in [limits, flags and sleeps](limits-flags-and-sleeps.md) argued the same for a different case.)
3. **No source backs it there yet.** The problem may exist, but no source in the books mined for that language backs a rule, so a pattern would be written from guesswork. This reason does mean "not done yet", and it says so: the rule's design names the language as a candidate, and the rule can learn it later, by a language edition, once a source backs it. Its cost is a rule that could cover a language and doesn't yet. Where the language's idiom also differs, so a pattern would flag correct code, the explanation says that too, and the language isn't a candidate.
4. **A pattern there needs types.** The problem exists, but no syntax shape finds it without a type checker. ([Values and secrets](values-and-secrets.md) uses it for V3 in Rust.)

**Candidates for a later language edition** (reason 3, the trap the same): J1 in C# (`Monitor.Wait`) and Rust (`Condvar::wait`), J3 in C# (`Thread.Interrupt`), J4 in C# (`Monitor.Enter`), TS2 in C# (`dynamic`), RS1 in C# (`unsafe`). Each needs a source before its design.

**Which pack.** The test for `core`, which every book-rules design uses word for word: "`core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack." [Data access](data-access.md), [stack traces in responses](stack-trace-in-response.md) and [values and secrets](values-and-secrets.md) use it too. By that test, all thirteen rules here go to `core`. Each one's subject is a construct of its language that any program in it can hold (a `wait`, a lock, `equals`, a `catch`, an `async` method, a written type, an `unsafe` block), not one kind of system. The same test puts V3 of [values and secrets](values-and-secrets.md), which holds in Java and C#, in `core` as one rule for the two languages.

What follows from it:

- **A rule's languages are a fact the registry holds.** For a pattern rule they are the languages of its patterns, so there's no second list. `proctor explain <rule>` prints them at the end of the facts line: `pack: core (edition 9); recommended level: required; languages: C#`. `proctor explain <pack>` ends each pattern rule's line with them: `CS1 no-async-void: recommended level required, edition 9; languages: C#`. A boundary rule's languages aren't a list in the registry today, so its lines don't change; its explanation names them.
- **The explanation names each language a rule leaves out.** A test checks that, for each supported language a pattern rule has no pattern for, its `explain.md` names the language. R7b and C1 already do. The reason itself is prose, which a test can't judge; the design that adds the rule argues it, and the maintainer accepts it.
- **One idea is one rule.** A rule that holds in Java and C# is one rule with two patterns, as R1 is in four. A rule that later learns a language does it by a language edition, with a trial, as Java did for L1 and L2. No idea needs a second slug in a second pack.
- **Packs stay topical.** A rule goes to the pack whose concern it is, by the test above. Each of the thirteen takes the next free edition of `core` as its ticket lands.
- **A rule in a language the repository doesn't have finds nothing.** A `[rules]` line that names J1 in a repository with no Java file is no error and prints no note.
- **The trial note is filtered by language.** A rule on trial whose languages have no checked file in the repository doesn't run, and the trial note doesn't list it. A checked file is one that `proctor check` reads: a file git would commit (`git ls-files --cached --others --exclude-standard`), not under `check.exclude`, whose extension is one of the rule's languages. The test is made on each run that prints the note, from the files that run lists. So a Rust-only repository with `core` on meets RS1 on trial, and none of the twelve others.
- **When the first file of a language arrives.** The next run finds it. If the repository's `reviewed` is still below the rule's edition, the rule runs on trial, at `report-only`, and the note lists it, as any rule on trial. If `reviewed` has already passed the rule's edition, because the repository reviewed later rules while it had no file of that language, the rule runs at its level at once. That is what every older `core` rule does today when a repository adds its first file in a new language: R1 meets the first C# file at its level. Adding a language is a person's choice, and the changelog of each rule names it.
- **`proctor packs`** shows rules by slug, as today. Its `here` line's `; on trial:` list leaves out the same rules the note leaves out, so it lists the repository's files too, as the `layers` block already does. A rule's languages are one `proctor explain` away.

**The sentences that change** (§ The work lists the edits):

- `docs/foundations.md`, line 7, the definition of proctor: "turns language-agnostic programming rules into deterministic checks" becomes "turns programming rules, each in the languages where it holds, into deterministic checks". That stays true whichever book-rules designs land. The README doesn't hold the phrase.
- `docs/foundations.md`, the bullet "A rule ticket covers every supported language": it gains the four reasons, and the boundary rules as they are today.
- [Packs](packs.md): the trial note and the `; on trial:` list leave out a rule with no checked file in its languages.
- [Pattern rules](pattern-rules.md) § Languages: the same.

The other choices, among them a pack for each language, are in question 1.

## Where these rules meet R1 and C1

Two rules look at a `catch` that R1 `no-swallowed-error` or C1 `no-catch-all` also looks at. Each says a different true thing, and none copies another's shape, as catch-all.md ruled for R1 and C1.

| `catch` | R1 | C1 | J3 | CS3 |
|---|---|---|---|---|
| Java `catch (InterruptedException e) {}`, or one that only logs | yes: the error is dropped | no | yes: the interrupt is lost | — |
| Java `catch (InterruptedException e) { return false; }` | no: it does something | no | yes | — |
| Java `catch (InterruptedException e) { Thread.currentThread().interrupt(); }` | no | no | no | — |
| C# `catch (Exception e) { throw e; }`, also with logging first | no: it has more than logging | no: it has a `throw` | — | yes: the stack trace starts again |

So R1 and J3 meet only on an empty or log-only `catch` of `InterruptedException`, and give two findings. An `allow` for one doesn't cover the other. R1 and CS3 never meet: R1 flags a body that is empty or holds only logging, and CS3 needs a `throw` of the caught name. C1 never sees a `catch` with a `throw`, so it never meets CS3 either.

## How a pattern ties two names

Three rules tie one name in two places: J2 (an assigned field and its declaration), J4 (the receiver of `lock()` and of `unlock()`) and CS3 (the `catch`'s name and the thrown name). F2 `no-flag-argument` already does it in four languages, so it needs no new engine work. Its limit is the one F2's Java YAML names: "With the parameter first, ast-grep binds the first parameter and does not try the others."

In ast-grep 0.51.3, a metavariable keeps the first value it binds, and nothing backtracks. `has` and `inside` take the first node that matches. Inside one rule object, the relational keys run last, `inside` before `has`, whatever order the YAML writes them in. So a rule that ties two names writes an explicit `all:` whose first part binds the name from the place where the right node is certain:

- **J4 and CS3** bind the name by a `pattern` on the matched node itself, such as `$X.lock()` and `throw $E;`. An atomic `pattern` runs before every composite key (`all`, `any`, `not`) and every relational key (`inside`, `has`, `precedes`, `follows`), so the name is bound before anything else reads it. Bound through `has` instead, it would not be: CS3's `inside` would bind `$E` to the nearest `catch`'s name first, and J4's `not:` would run with `$X` unbound. Each has a `bad` case that a wrong binding misses.
- **J2** must bind `$F` from the assignment first, and only then look for the declaration. Written the other way, `inside` binds `$F` to the class's first field that isn't `volatile`, often `private static final Logger LOG`, and J2 misses nearly every real case (§ J2).

## J1 `no-wait-outside-loop`

**The rule in one line:** a call of `wait` that no loop in its method encloses. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java.

**Other languages.** C# (`Monitor.Wait`) and Rust (`Condvar::wait`) have the same trap, and no source backs a rule there yet (reason 3). Both are candidates for a later language edition; `Monitor.Wait` outside a loop has the same shape. TypeScript has no condition wait (reason 1).

| Flagged | Not flagged |
|---|---|
| `wait()`, `wait(ms)`, `wait(ms, ns)`, with no receiver, with `this`, or with any receiver, when no `while`, `do`, `for` or enhanced `for` encloses it inside its method | the same call inside a loop, also `do { wait(); } while (!ready);` |
| a `wait` in a lambda, when the loop is outside the lambda | `await()` of any kind, `notify()`, `notifyAll()` |

**The shape.** A `method_invocation` named `wait` with zero to two arguments, that is not inside a `while_statement`, `do_statement`, `for_statement` or `enhanced_for_statement`, searching up only as far as the nearest `method_declaration`, `constructor_declaration`, `lambda_expression` or `class_body`. The finding starts at the call's name.

A lambda stops the search because its body runs when someone calls it, not once for each turn of the loop around it. A `wait` in a lambda needs its own loop, inside the lambda.

**Why.** JCIP 14.2.2: "you must therefore always call wait from within a loop, testing the condition predicate in each iteration". A thread can wake with its condition still false, from a spurious wakeup or a `notifyAll` meant for another condition. JCIP 12.4.2 names three errors: "Calling Object.wait or Condition.await without the lock held, not in a loop, or without testing some state predicate is almost certainly an error."

**Words.**

- Summary: "a `wait` outside a loop can return before the condition it waits for holds".
- Message: "this `wait` isn't in a loop, so it can return before its condition holds". Fix: "call `wait` inside a `while` loop that tests the condition".
- Agent message: "this `wait` can return before its condition is true". Agent fix: "call `wait` in a `while` loop that tests the condition each time it wakes".

**Allowed by the book:** none.

**False alarms, named:** a method of another type that is named `wait` and takes up to two arguments. The answer is an `allow` that names the type.

**Missed, by design:**

- A `wait` with no lock held. It throws `IllegalMonitorStateException` the first time it runs, so a test finds it. A pattern that looked for `synchronized` would flag a helper that only a synchronized caller calls.
- `Condition.await()`. JCIP names it, but `CountDownLatch.await()` and `CyclicBarrier.await()` share the name and belong outside a loop.
- A loop that doesn't test the condition.

**Other tools** (from general knowledge): SpotBugs `WA_NOT_IN_LOOP`, SonarQube S2274.

## J2 `no-unsafe-double-checked-locking`

**The rule in one line:** double-checked locking that assigns a field the file declares without `volatile`. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java.

**Other languages.** C#'s memory model and its `Lazy<T>` idiom differ, TypeScript has no shared-memory threads, and safe Rust has no data race (`OnceLock`) (reason 1).

| Flagged | Not flagged |
|---|---|
| `if (f == null) { synchronized (..) { if (f == null) { f = …; } } }`, where the class declares `f` without `volatile` | the same, where `f` is `volatile` |
| the local-copy form, `T r = f; if (r == null) { synchronized (..) { r = f; if (r == null) { f = r = …; } } }`, where `f` isn't `volatile` | the holder-class idiom; a `synchronized` getter; one `null` check with no lock |

**The shape.** The match is a `synchronized_statement` that is in the body of an `if` whose condition compares something with `null` by `==`. Then, in this order, as one `all:`:

1. it `has` an `if` that compares with `null`, whose body holds an assignment to `$F` or `this.$F` (`F = r = …` included). This binds `$F`.
2. it is `inside` a `class_body` that `has` a `field_declaration` declaring `$F` with no `volatile` modifier.

The finding starts at `synchronized`. The order matters (§ How a pattern ties two names). The `bad` examples hold a class whose first field is a `private static final` logger, declared before the lazy field, so a YAML in the wrong order fails the test.

**Why.** JCIP 16.2.4: "Double-checked locking is a broken idiom for reducing synchronization overhead in lazy initialization". Without `volatile`, a second thread can see the field set before the object's constructor has run. *Effective Java*, Item 83: "Because there is no locking once the field is initialized, it is *critical* that the field be declared `volatile` (Item 78)."

**Words.**

- Summary: "double-checked locking on a field that isn't `volatile` can hand out an object before it's built".
- Message: "this double-checked lock reads a field that isn't `volatile`, so another thread can see an object before it's built". Fix: "declare the field `volatile`, or use a holder class".
- Agent message: "this double-checked lock is unsafe: the field isn't `volatile`". Agent fix: "declare the field `volatile`, or replace the lazy field with a holder class".

**Allowed by the book:** a `volatile` field, which isn't flagged.

**False alarms, named:**

- A local with the same name as a field that isn't `volatile`, where the inner `if` assigns the local. The rule sees a name, not which variable it means. The answer is to rename the local.
- A lazy object that is immutable, with every field `final`. Java's rules for final fields make the idiom safe without `volatile` (from general knowledge). The answer is `volatile` anyway: one word, and the next reader needn't check every field.

**Missed, by design:**

- An inner `if` whose first assignment isn't the field, as in `tmp = build(); f = tmp;`. The first assignment binds `$F` to `tmp`, which isn't a field, and nothing backtracks.
- A field that a superclass or another file declares. One file can't show its modifiers.
- Double-checked locking on a `boolean` flag, `if (!ready) { synchronized (..) { if (!ready) { init(); ready = true; } } }`, which is broken the same way. The rule looks for `null` checks only.
- A `static volatile` field. It's correct, though Item 83 says "While you can apply the double-check idiom to static fields as well, there is no reason to do so: the lazy initialization holder class idiom is a better choice." That's advice, not a defect.

**Other tools** (from general knowledge): SpotBugs `DC_DOUBLECHECK`, Error Prone `DoubleCheckedLocking`, SonarQube S2168.

## J3 `no-interrupt-swallow`

**The rule in one line:** a `catch` of `InterruptedException` that neither rethrows nor restores the interrupt. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java.

**Other languages.** C# has `Thread.Interrupt`, and a `catch` of `ThreadInterruptedException` can swallow it the same way. No source backs a rule there yet (reason 3), so it's a candidate, though C# code mostly stops work with a cancellation token. TypeScript and Rust have no thread interrupt (reason 1).

| Flagged | Not flagged |
|---|---|
| a `catch` of `InterruptedException` (alone, in a multi-catch, or as `java.lang.InterruptedException`) with no `throw` in its body, in a method with no call named `interrupt` | a body with any `throw`, also `throw new X(e)` |
| an empty one, or one that only logs (R1 flags it too) | a call named `interrupt` anywhere in the method, such as `Thread.currentThread().interrupt()` in the `catch` or in a later `finally` |
| | a `catch` whose nearest class body is that of a class that `extends Thread`, or of `new Thread() { … }` |

**The shape.** A `catch_clause` whose `catch_type` holds `InterruptedException`, whose body has no `throw_statement`, and whose nearest enclosing `method_declaration`, `constructor_declaration` or `lambda_expression` has no `method_invocation` named `interrupt`. Not flagged when the nearest enclosing `class_body` is that of a class whose superclass is `Thread` or `java.lang.Thread`, or of `new Thread() { … }`. Only the nearest class body counts: a nested class or an anonymous class inside a `Thread` subclass is judged by its own superclass, because its code can run on another thread, where the book's exception doesn't hold. The finding starts at `catch`, as R1's does.

**Why.** JCIP 5.4 and 7.1.3: "General-purpose task and library code should never swallow interruption requests." The interrupt is how the code above asks this thread to stop. Catching it clears the flag, so unless the `catch` sets it again, nobody above can see it: "you must catch InterruptedException and restore the interrupted status by calling interrupt on the current thread, so that code higher up the call stack can see that an interrupt was issued".

**Allowed by the book:** "The only situation in which it is acceptable to swallow an interrupt is when you are extending Thread and therefore control all the code higher up on the call stack." A class that `extends Thread` isn't flagged. JCIP's noncancelable task keeps a flag and restores the interrupt in a `finally`, which the method-wide `interrupt` search accepts.

**Words.**

- Summary: "a caught interrupt that isn't restored is lost, so the code that asked the thread to stop never learns it".
- Message: "this `catch` swallows the interrupt, so the code that asked this thread to stop can't see it". Fix: "call `Thread.currentThread().interrupt()` in the `catch`, or rethrow".
- Agent message: "this `catch` clears the thread's interrupt and doesn't restore it". Agent fix: "call `Thread.currentThread().interrupt()` in the `catch`, or rethrow it". The agent text can't hold the word "exception", which is one of the words that offer a way out (`tests/agent_and_sarif.rs`), so the agent fix says "rethrow it".

**False alarms, named:**

- A `Runnable` or loop that implements its thread's interruption policy without extending `Thread`. JCIP: "Only code that implements a thread's interruption policy may swallow an interruption request." The answer is to restore the interrupt anyway, which costs one line and is right on any thread.
- A `catch` that stores the exception and rethrows it later. Its body has no `throw`, so the rule flags it, though the interrupt isn't lost. The answer is to restore the interrupt too, or an `allow` that says where the rethrow is.

**Missed, by design:**

- A `catch (Exception e)` that takes an `InterruptedException` with everything else. That's C1's question.
- A call named `interrupt` on another thread, which counts as a restore. The rule sees names, not receivers.

**Other tools** (from general knowledge): SonarQube S2142, and an IntelliJ inspection.

## J4 `no-lock-without-finally-unlock`

**The rule in one line:** a `lock()` that no `try` with a `finally` that unlocks follows. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java.

**Other languages.** C#'s `Monitor.Enter` without a `finally` is the same trap, and no source backs a rule there yet (reason 3), so it's a candidate. C# code mostly uses the `lock` statement, which releases by itself. TypeScript has no lock, and a Rust guard releases its lock when it's dropped (reason 1).

| Flagged | Not flagged |
|---|---|
| `x.lock();` or `x.lockInterruptibly();` as a statement, where the next statement, after any comments, isn't a `try` whose `finally` calls `x.unlock()` | `x.lock(); try { … } finally { x.unlock(); }`, also with a comment between `lock()` and `try` |
| the same with an `unlock` in the `try` body, not in a `finally` | `x.lock()` inside a `try` whose `finally` calls `x.unlock()` |
| | `if (x.tryLock()) { … }`; any `lock()` in a file that imports nothing from `java.util.concurrent.locks` |

**The shape.** An `expression_statement` that is a `method_invocation` named `lock` or `lockInterruptibly`, with no arguments and a receiver `$X`, which binds on the matched node. It is a finding unless (a) it `precedes` a `try_statement` with a `finally_clause` that holds a call `$X.unlock()`, with a `stopBy` of "not a `line_comment` or `block_comment`", so the search passes comments and stops, inclusively, at the first statement; or (b) it is inside the body of such a `try`. And only in a file that imports `java.util.concurrent.locks` or a type from it. The finding starts at the call's name.

**The cost of the import condition.** It is a search of the file from each candidate, as R7b's axios import is, not the `imported` key of [pattern rules](pattern-rules.md), which reads names that the file gives and has no form for "the file imports this package". The YAML checks the `lock()` statement and the `try` first, and the import last, so the file search runs only for a `lock()` statement that already lacks its `finally`. Those are few in any file. The speed guard proves it (test 8).

**Why.** JCIP 13.1: "the lock must be released in a finally block. Otherwise, the lock would never be released if the guarded code were to throw an exception." The failure shows long after the bug: the next thread to take the lock waits forever.

**Words.**

- Summary: "a lock released outside a `finally` stays held when the code it guards throws".
- Message: "this lock isn't released in a `finally`, so an exception leaves it held". Fix: "follow `lock()` with `try { … } finally { unlock(); }`".
- Agent message: "a throw between `lock()` and `unlock()` leaves this lock held for good". Agent fix: "put the guarded code in a `try` right after `lock()`, and call `unlock()` in its `finally`; if another method releases this lock on purpose, say so in your report". The agent text can't hold the word "exception", which is one of the words that offer a way out (`tests/agent_and_sarif.rs`), so the agent message says "a throw".

**Allowed by the book:** a lock released in another method. Hand-over-hand and other non-block locking is what explicit locks are for. The answer is an `allow` that names the method that releases it.

**False alarms, named:** the receiver written two ways, `lock.lock()` and `this.lock.unlock()`. The answer is to write it one way.

**Missed, by design:**

- A file that names a lock type by its full name without importing it. The import condition is what keeps out `account.lock()` and other `lock()` methods of the domain.
- `lock()` inside the `try` it guards. If `lock()` fails, the `finally` unlocks a lock it doesn't hold, which throws and hides the first error. The lock is still released on every path, so it isn't this rule's defect.
- `tryLock()` with no `finally`.

**Other tools** (from general knowledge): SpotBugs `UL_UNRELEASED_LOCK` and `UL_UNRELEASED_LOCK_EXCEPTION_PATH`, SonarQube S2222.

## J5 `no-equals-without-hashcode`

**The rule in one line:** a class or record that overrides `equals` and not `hashCode`. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java.

**Other languages.** In C#, `Equals(object)` without `GetHashCode()` is compiler warning CS0659, on by default (reason 2, from general knowledge). TypeScript has no hash protocol (reason 1). In Rust, `PartialEq` without `Hash` is legal, so the problem as this rule states it doesn't exist (reason 1). The related trap, a hand-written `PartialEq` beside a derived `Hash`, is another rule.

| Flagged | Not flagged |
|---|---|
| a `class` or a `record` whose own body declares `equals` with one parameter of type `Object` (also `final Object`, `java.lang.Object`) and a body, and no `hashCode()` | a class or record with both |
| | a `record` that declares neither; an `abstract` `equals` with no body; an overload `equals(Order other)` |

**The shape.** A `class_declaration` or `record_declaration` whose body has a `method_declaration` named `equals`, with one formal parameter typed `Object` and a `block` body, and no `method_declaration` named `hashCode` with no parameters. Classes nested in it are judged by their own bodies. The finding starts at the `equals` method's name, so an `allow` sits on the line above it.

A record is flagged too. The findings note that records "do not need the pair", but that holds for a record that overrides neither. A record that writes its own `equals` compares something other than all its components, and its generated `hashCode` still uses all of them: the same defect.

**Why.** *Effective Java*, Item 11: "you *must* override `hashCode` every time you override `equals`, or your program will not run correctly." Two equal objects with different hash codes are two keys in a `HashMap` and two members of a `HashSet`.

**Words.**

- Summary: "a class that overrides `equals` without `hashCode` breaks every hash-based collection".
- Message: "this type overrides `equals` but not `hashCode`, so equal objects can have different hash codes". Fix: "override `hashCode` from the same fields that `equals` compares".
- Agent message: "this type overrides `equals` without `hashCode`". Agent fix: "add a `hashCode` that uses the same fields as `equals`".

**Allowed by the book:** none.

**False alarms, named:** a superclass whose `hashCode` already fits the new `equals`. The answer is to override `hashCode` and call `super.hashCode()`, which says so in code.

**Missed, by design:** an anonymous class with `equals`, and a `hashCode` that doesn't use the fields `equals` compares. The second needs to know what each method reads, which a pattern can't judge.

**Other tools** (from general knowledge): Error Prone `EqualsHashCode`, SpotBugs `HE_EQUALS_NO_HASHCODE`, SonarQube S1206. `javac` has no lint for it.

## CS1 `no-async-void`

**The rule in one line:** an `async` method that returns `void` and isn't an event handler. Recommended level: `required`. Pack: `core`, the next free edition. Languages: C#.

**Other languages.** Java and Rust have no `async void`, and a TypeScript `async` function always returns a `Promise` (reason 1). A promise nobody awaits is a different rule, and needs types.

| Flagged | Not flagged |
|---|---|
| a method or a local function with the `async` modifier and return type `void` | `async Task`, `async Task<T>`, `async ValueTask` |
| | an event handler: two parameters, the second of a type whose name ends in `EventArgs`, as in `(object sender, EventArgs e)` or `(object? sender, RoutedEventArgs e)` |
| | an `override async void`: the base class fixes the signature |

**The shape.** A `method_declaration` or `local_function_statement` with a `modifier` `async` and a return type `void`, unless it has the `override` modifier, or its parameter list has exactly two parameters and the second's type name ends in `EventArgs`. The finding starts at the method's name.

**Why.** *More Effective C#*, Item 28: "Don't write `async void` methods because errors are hidden from callers." A caller can't await it, so an exception inside it can't reach the caller: it goes to the synchronization context, and can end the process. The book keeps one place for it: "That point is why you should limit the use of `async void` methods to the locations where you must write them: in event handlers. Everywhere else, never write `async void` methods."

**Words.**

- Summary: "an `async void` method can't be awaited, so its errors reach no caller".
- Message: "this `async void` method hides its errors from every caller". Fix: "return `Task`, and await it".
- Agent message: "nobody can await this `async void` method or see its errors". Agent fix: "return `Task` and await the call; if a framework needs this exact signature, say so in your report".

**Allowed by the book:** event handlers, by their signature.

**False alarms, named:** a callback whose signature a framework fixes but that doesn't follow the `EventArgs` convention, such as a command handler. The answer is an `allow` that names the framework.

**Missed, by design:** an `async` lambda passed where an `Action` is expected, as in `button.Click += async (s, e) => …` or `list.ForEach(async x => …)`. A lambda has no written return type: its type comes from the delegate it's converted to, which a pattern can't see.

**Other tools** (from general knowledge): VSTHRD100 in Microsoft.VisualStudio.Threading.Analyzers, SonarQube S3168.

## CS2 `no-lock-on-public-object`

**The rule in one line:** a `lock` on `this`, on a `Type`, or on a string. Recommended level: `required`. Pack: `core`, the next free edition. Languages: C#.

**Other languages.** Java's `synchronized (this)` takes the same lock. No source backs a rule there (reason 3), and Java's idiom differs, so a pattern would flag correct code and Java isn't a candidate (below). TypeScript has no lock, and a Rust `Mutex` owns its data, so nothing else can lock it (reason 1).

| Flagged | Not flagged |
|---|---|
| `lock (this)`, `lock (typeof(X))`, `lock ("name")` | `lock (_gate)`, `lock (this._gate)`, any other identifier or member |

**The shape.** A `lock_statement` whose expression is `this`, a `typeof_expression`, or a string literal. The finding starts at `lock`.

**Why.** *More Effective C#*, chapter 4 "Parallel Processing": "`lock(this)` and `lock(typeof(MyType))` have the nasty effect of creating your lock object based on a publicly accessible instance." Any code that can reach the object can lock it too, and a deadlock between them is hard to trace. "When you decide what to lock, pick a private field that's not visible to any callers. Do not lock a publicly visible object." A string literal is the same case: the runtime shares one object for each literal across the process (from general knowledge; the book names `this` and `typeof`).

**Words.**

- Summary: "a `lock` on an object that other code can reach can deadlock with code you don't control".
- Message: "this `lock` uses an object that code outside the class can lock too". Fix: "lock a private `readonly` field that holds a new object".
- Agent message: "this `lock` uses an object that other code can also lock". Agent fix: "add a `private readonly object` field and lock that".

**Allowed by the book:** none. The book says the opposite: "It relies on all clients in the entire world knowing that they can never lock on anything except the current object or the current type. It will fail, because it can't be enforced."

**False alarms, named:** `lock (this)` in a `private` nested class that nothing outside can reach. The answer is the same private field, which costs one line.

**Missed, by design:** a `lock` on a `public` field or property. The book's "a publicly visible object" covers it, but seeing that a member is public needs its declaration. The rule keeps to the three forms that are public by construction.

**Java: no pattern.** A `synchronized` method locks `this`, and a `static synchronized` method locks the class. Both are the standard Java monitor pattern (from general knowledge), and the Java books mined back no rule against them. A pattern that flagged `synchronized (this)` and not the method would push code to the method, which locks the same object. On the monorepo, counted by the author, 2026-12-26, with `git grep`,[^counts] the 8 `synchronized` sites are 4 `synchronized` methods, 3 double-checked locks on `X.class`, and one lock on a local. A Java pattern would flag only the 3 locks on `X.class`, which are deliberate (question 3).

**Other tools** (from general knowledge): SonarQube S2551; CA2002 covers the `typeof` and string forms.

## CS3 `no-throw-ex`

**The rule in one line:** a `catch` that rethrows its exception by name. Recommended level: `required`. Pack: `core`, the next free edition. Languages: C#.

**Other languages.** Java and TypeScript keep the original stack trace when a caught exception is thrown again by name, and Rust has no `throw` (reason 1).

| Flagged | Not flagged |
|---|---|
| `catch (IOException e) { …; throw e; }`, the `throw` naming a `catch`'s own variable | `throw;` |
| an inner `catch` that throws the outer `catch`'s variable by name | `throw new StoreException("…", e)`; `throw other;`; `ExceptionDispatchInfo.Capture(e).Throw()` |

**The shape.** A `throw_statement` whose expression is an identifier `$E`, which binds on the matched node, `inside` a `catch_clause` whose `catch_declaration` names `$E`. The `inside` search passes any `catch_clause` with another name, and stops at a `lambda_expression`, an `anonymous_method_expression` or a `local_function_statement`. The finding starts at `throw`.

**Why.** *Effective C#* (Bill Wagner), chapter 5 "Exception Practices": "Don't throw the exception explicitly; that creates a new exception object and creates a new origin of the throw point." `throw e;` resets the stack trace to this line, so the frame where the error began is gone. `throw;` keeps it. This is where C# and Java differ: Java's `throw e` keeps the trace.

**Words.**

- Summary: "rethrowing a caught exception by name replaces its stack trace with this line".
- Message: "this `throw` starts the stack trace again here, so the place the error began is lost". Fix: "rethrow with `throw;`".
- Agent message: "rethrowing the caught error by name drops its original stack trace". Agent fix: "rethrow with `throw;`, or wrap it in a new error that takes this one as its inner error". The agent text can't hold the word "exception", which is one of the words that offer a way out (`tests/agent_and_sarif.rs`), so the agent words say "error".

**Allowed by the book:** none. The book's further advice, an exception filter in place of catch-and-rethrow, is a style and not a defect, so it's not in the rule.

**False alarms, named:** a `catch` variable that the body assigns a new exception before it throws it (`e = new X(…); throw e;`). A new exception has no trace to lose. It's rare. The answer is `throw new X(…)` directly.

**Missed, by design:** `throw ex;` where `ex` is a copy of the `catch`'s variable.

**Other tools** (from general knowledge): CA2200.

## CS4 `no-throw-in-dispose-or-finalizer`

**The rule in one line:** a `throw` that can leave `Dispose`, `DisposeAsync` or a finalizer. Recommended level: `required`. Pack: `core`, the next free edition. Languages: C#.

**Other languages.** Java's try-with-resources keeps a failure of `close()` as a suppressed exception, and TypeScript's `using` does the same with `SuppressedError` (reason 1). Rust's `drop` can't return an error, so the problem as this rule states it doesn't exist (reason 1); a panic in `drop` is another rule.

| Flagged | Not flagged |
|---|---|
| a `throw` statement or expression in `Dispose()`, `Dispose(bool)`, `DisposeAsync()` (also written `IDisposable.Dispose()`), or a finalizer `~T()` | a `throw` in the `try` block of a `try` that has a `catch` |
| a `throw;` in a `catch` there: it leaves the method | a `throw` in a lambda or a local function inside the method; `throw` in other members |

**The shape.** A `throw_statement` or `throw_expression` whose nearest enclosing member is a `method_declaration` named `Dispose` (no parameters, or one `bool`) or `DisposeAsync` (no parameters), or a `destructor_declaration`. It's not flagged when it is inside the `try` block of a `try_statement` that has a `catch_clause`, or when a `lambda_expression`, `anonymous_method_expression` or `local_function_statement` lies between it and the member. The finding starts at `throw`.

The findings name a `throw;` in a `catch` inside `Dispose` as a false alarm. This design flags it: it leaves `Dispose`, which is what the book forbids.

**Why.** *Effective C#*, chapter 5: "Finalizers and `Dispose` methods must not throw exceptions. In both cases, throwing an exception can cause more problems than any alternative." `Dispose` often runs in the `finally` of a `using`, while another exception is already on its way. A throw there replaces it: "The .NET environment loses the first exception and throws the new exception. You can't catch the initial exception anywhere in your program; it was eaten by the system."

**Words.**

- Summary: "an exception thrown from `Dispose` or a finalizer hides the error that was already on its way, or ends the process".
- Message: "this `throw` can leave a `Dispose` method or a finalizer, which hides the error that was already on its way". Fix: "catch the failure inside the method, and record it".
- Agent message: "this `throw` can escape `Dispose` or a finalizer". Agent fix: "handle the failure inside the method and record it, without throwing".

**Allowed by the book:** none.

**False alarms, named:** a method named `Dispose` on a type that isn't disposable and isn't called by `using`. The answer is a different name.

**Missed, by design:** a call that throws, such as `ThrowIfDisposed()` or `ArgumentNullException.ThrowIfNull(x)`; a pattern sees only `throw`. A `try` whose `catch` doesn't catch what its body throws counts as caught.

**Other tools** (from general knowledge): CA1065.

## TS1 `no-object-wrapper-types`

**The rule in one line:** `String`, `Number`, `Boolean`, `Symbol` or `BigInt` written as a type. Recommended level: `required`. Pack: `core`, the next free edition. Languages: TypeScript and TSX.

**Other languages.** C# and Rust have no wrapper types (reason 1). Java's boxed types are a different problem: Java converts `Integer` and `int` both ways, so the trap of a type that won't go where its primitive is wanted doesn't exist (reason 1).

| Flagged | Not flagged |
|---|---|
| one of the five names wherever a type is used: an annotation, a return type, a type argument (`Array<String>`), an array type (`Number[]`), a union, the right side of a type alias, an interface member's type, an `as` target | `String(x)`, `Number(x)`, `Boolean(x)`, `new String(x)`, `String.raw`, `Number.parseFloat(x)`: values, not types |
| | the name of a declaration, as in `declare global { interface String { … } }` or a file's own `class Symbol` |
| | `string`, `number`, `boolean`, `symbol`, `bigint` |

**The shape.** A `type_identifier` whose text is one of the five names, and that isn't the `name` of an `interface_declaration`, `class_declaration`, `type_alias_declaration` or `enum_declaration`. Values are `identifier` nodes, so `id: String(i)` in an object literal is never a match. The finding starts at the name.

A global augmentation, `declare global { interface String { … } }`, is the one way to type an addition to a built-in prototype, and its name must be `String`. The findings name it ("Declaration merging in `lib` typings").

**Why.** *Effective TypeScript*, Item 10: "Avoid TypeScript object wrapper types. Use the primitive types instead: `string` instead of `String`, `number` instead of `Number`, `boolean` instead of `Boolean`, `symbol` instead of `Symbol`, and `bigint` instead of `BigInt`." `String` is the type of a wrapper object, so a `String` won't go where a `string` is wanted: "So `string` is assignable to `String`, but `String` is not assignable to `string`."

**Words.**

- Summary: "`String`, `Number` and the other wrapper types are object types, not the primitive types the code means".
- Message: "this type is an object wrapper, not the primitive it looks like". Fix: "write the lowercase primitive type, such as `string`".
- Agent message: "this is a wrapper object type, not a primitive". Agent fix: "use the lowercase type: `string`, `number`, `boolean`, `symbol` or `bigint`".

**Allowed by the book:** none for types.

**False alarms, named:** a use of a file's own type, or an imported one, named like a wrapper, such as `import { Symbol } from "./glyphs"` and then `: Symbol`. The declaration isn't flagged, but each use is. The answer is to import it under another name.

**Missed, by design:** `Object` and `{}` as types. The book's advice against them is weaker ("`unknown` is generally preferable"), and both have uses.

**Other tools** (from general knowledge): typescript-eslint `no-wrapper-object-types`, which replaced the `ban-types` rule the book names.

## TS2 `no-any-return-type`

**The rule in one line:** a function whose written return type is `any`. Recommended level: `required`. Pack: `core`, the next free edition. Languages: TypeScript and TSX.

**Other languages.** Java and Rust have no `any` (reason 1). A C# method that returns `dynamic` spreads the same way, and no source backs a rule there yet (reason 3), so it's a candidate.

| Flagged | Not flagged |
|---|---|
| `function f(): any`, a method, an arrow function, a function expression, an overload signature, a method signature in an interface or class, declared to return `any` or `Promise<any>` | `unknown`, `Promise<unknown>`, `any[]`, `Record<string, any>` |
| | a function type, such as `type Handler = () => any` or a parameter `cb: (x: T) => any` |
| | no written return type |

**The shape.** A `function_declaration`, `method_definition`, `arrow_function`, `function_expression`, `function_signature`, `method_signature` or `abstract_method_signature` whose `return_type` is the `predefined_type` `any`, or a `generic_type` `Promise` whose one type argument is `any`. A `function_type` is never matched. The finding starts at the function's name, or at the arrow function.

**Why.** *Effective TypeScript*, Item 43: "Never return an `any` type from a function. This will silently lead to the loss of type safety for code that calls the function." The `any` doesn't stay put: "An `any` return type is “contagious” in that it can spread throughout a codebase."

**Allowed by the book:** a callback type that returns `any`. Item 44 calls `() => any` one of the "more precise forms of `any`", so a function type isn't flagged. The same item names `any[]`, which isn't flagged either.

**Words.**

- Summary: "a function that returns `any` turns off type checking in every caller".
- Message: "this function returns `any`, so its callers lose type checking". Fix: "declare the type it returns, or `unknown`".
- Agent message: "this function is declared to return `any`". Agent fix: "declare the precise type it returns, or `unknown` and let the caller narrow it".

**False alarms, named:**

- A `.d.ts` file that describes untyped JavaScript. proctor reads `.d.ts` files as TypeScript. The answer for a vendored or generated one is `check.exclude`; for one the repository writes, a precise type.
- A function that must return `any` to fit a signature that someone else wrote, such as a callback a library types with an `any` return. The answer is `unknown` where the library accepts it, or an `allow` that names the library.

**Missed, by design:** a function with no written return type that returns an `any` value. Its return type is inferred, and only the type checker knows it.

**Other tools** (from general knowledge): typescript-eslint `no-explicit-any` (all `any`, not only return types) and `explicit-module-boundary-types`.

## TS3 `no-object-literal-assertion`

**The rule in one line:** an object literal, or an array literal with elements, asserted to a type with `as`. Recommended level: `report-only`. Pack: `core`, the next free edition. Languages: TypeScript and TSX.

**Other languages.** Java, C# and Rust have no assertion that switches off a literal's check (reason 1).

| Flagged | Not flagged |
|---|---|
| `{ … } as T`, `[a, b] as T`, `({ … }) as T`, `<T>{ … }` (TypeScript only), for any `T` except `const` and `unknown`, also `as any` | `{ … } as const`; `{ … } as unknown` |
| `{} as T`: an empty object claims every field of `T` | `[] as T[]`: an empty array has no element to check |
| | `const order: Order = { … }`; `{ … } satisfies Order`; `JSON.parse(text) as Order`; `(x ?? {}) as T` |

**The shape.** An `as_expression` or `type_assertion` whose operand, through any parentheses, is an `object`, or an `array` with at least one element, and whose type isn't `const` or the `predefined_type` `unknown`. The finding starts at the literal.

**Why.** *Effective TypeScript*, Item 9: "Prefer type annotations (`: Type`) to type assertions (`as Type`)." An annotation checks the literal against the type. An assertion checks much less, so a missing field, or an extra one, passes: "Excess property checking does not happen when you use a type assertion" (Item 11). `as any` is flagged too, because it switches off more checking, not less.

**Allowed by the book:** "While type assertions are best avoided (Item 9), a `const` assertion doesn’t compromise type safety and is always OK." `as const` isn't flagged.

**Words.**

- Summary: "a type assertion on a literal stops the type checker from checking it".
- Message: "this assertion stops the type checker from checking the literal". Fix: "declare the variable's type, or use `satisfies`".
- Agent message: "`as` on this literal hides missing and extra fields from the type checker". Agent fix: "give the variable a type annotation, or write `satisfies T`; if a test needs a partial object on purpose, say so in your report".

**What it finds, and why `report-only`.** On the monorepo, counted by the author, 2026-12-26, with `git grep`,[^counts] a text search finds about 128 object literals and 26 array literals asserted with a type other than `const`, `unknown` or `any`. About 117 and 22 of them are in test files: partial mocks and fixtures, built short on purpose, so the test doesn't break when the type grows a field. That's correct code, and it's far past the bar of one false alarm in ten. Outside tests, the few left include a `style` object with CSS custom properties (`{ '--tip-width': … } as CSSProperties`), whose keys the type can't name, so the assertion is needed. The rule's own count will differ a little: it flags `as any`, and leaves out `[]`. That's why TS3 is `report-only`, as C1 is: a person reads what it finds. **A recommended level never changes** ([packs](packs.md)), so the level is settled before it ships (question 5).

**False alarms, named:**

- Partial objects in tests, and literals whose keys the type can't express. The answer is an `allow`, or `check.exclude` for test files in a repository that raises TS3.
- An empty object as a seed, as in `reduce((acc, x) => …, {} as Record<string, number>)` or `useState({} as Filters)`. The answer is the call's type argument, `reduce<Record<string, number>>(…, {})`, or an annotated variable.

**Missed, by design:** a double assertion `{ … } as unknown as T`. Its outer `as` has another assertion as its operand, not a literal. It is no safer than `as any`, and on the monorepo every one is a test mock.

**Other tools** (from general knowledge): typescript-eslint `consistent-type-assertions` with `objectLiteralTypeAssertions: "never"`.

## RS1 `no-unsafe-without-safety-comment`

**The rule in one line:** an `unsafe` block or `unsafe impl` with no `SAFETY:` comment before it. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Rust.

**Other languages.** C# has `unsafe` blocks, and no source backs a rule there yet (reason 3), so it's a candidate. Java and TypeScript have none (reason 1).

| Flagged | Not flagged |
|---|---|
| an `unsafe { … }` block, and an `unsafe impl`, with no `SAFETY:` comment where the shape says | one whose `SAFETY:` comment is in the comments just before the block itself: above a tail expression, above an argument on its own line |
| | one whose `SAFETY:` comment is in the comments just before its nearest enclosing statement, `let`, item or match arm |
| | one whose block starts with a `SAFETY:` comment |
| | an `unsafe fn` declaration, an `unsafe extern` block, an `#[unsafe(…)]` attribute |

**The shape.** An `unsafe_block`, or an `impl_item` with the `unsafe` keyword. It isn't flagged when a `line_comment` or `block_comment` whose text, after `//` or `/*` and spaces, starts with `SAFETY:` is:

1. among the siblings just before the node itself: the node `follows` it, with a `stopBy` of "not a comment and not an `attribute_item`", so the search passes comments and attributes and stops at the first other node;
2. the same, before the node's nearest enclosing `expression_statement`, `let_declaration`, item or `match_arm`;
3. the first child of the block.

The finding starts at `unsafe`.

**What the shape can't say.** ast-grep's YAML has no rule that compares the lines of two nodes, and proctor's pattern YAML takes only `rule`, `utils` and `imported`. So the shape can't ask for "no blank line between". A `SAFETY:` comment counts when only comments, attributes and blank lines lie between it and the block. What that loses: a stale `SAFETY:` comment, left above a block that a later edit moved away from it, still counts if nothing but comments separates them. That case is rare, and a reviewer sees it in the diff.

**Why.** *Rust for Rustaceans*, chapter 9: "you should also document all unsafe implementations and blocks—think of this as providing proof that you do indeed uphold the contract the operation in question requires." Writing the proof is the check: "I have caught mistakes many times by trying to write the safety comment for an unsafe block and realizing halfway through that I actually don’t uphold a key invariant." The book doesn't name the `SAFETY:` prefix. It's the convention of the standard library and of clippy (from general knowledge).

**Words.**

- Summary: "an `unsafe` block or `unsafe impl` with no comment that says why it is sound".
- Message: "this `unsafe` has no `SAFETY:` comment that says why it is sound". Fix: "write a `// SAFETY:` comment above it that names the invariant it relies on".
- Agent message: "this `unsafe` has no `// SAFETY:` comment". Agent fix: "write a `// SAFETY:` comment that says which invariant makes it sound; if you can't name one, say so in your report".

**Allowed by the book:** none. "all unsafe implementations and blocks". So `unsafe` in `#[cfg(test)]` code is flagged too, though the findings list it as a possible false alarm: a test's `unsafe` block needs its proof as much as any. Generated code goes in `check.exclude`.

**False alarms, named:** one comment above several `unsafe` blocks in a row, as siblings. Only the first is covered. The answer is a comment for each, which is what each block's proof needs.

**Missed, by design:**

- `unsafe` inside a macro call. Its body reaches the syntax tree as tokens ([limits, flags and sleeps](limits-flags-and-sleeps.md), "One miss that applies to every rule").
- An unsafe operation directly in the body of an `unsafe fn`, with no block, which editions before 2024 allow.
- A `SAFETY:` comment that proves nothing. The rule checks that the proof is there, not that it's right.
- One comment that covers several nested blocks. Placement 2 accepts a comment before the nearest enclosing statement, `let`, item or match arm, so a `SAFETY:` comment above an `if` or a `for` covers every `unsafe` block in its branches or body, and one above a `fn` covers an `unsafe` tail expression with nothing between. Narrowing placement 2 would flag the common comment above a statement that holds one block.
- The `# Safety` doc section of an `unsafe fn`. That's a separate candidate in the findings.

**Other tools** (from general knowledge): clippy `undocumented_unsafe_blocks`, in the restriction group, so off unless a crate turns it on.

**On proctor.** proctor's `Cargo.toml` sets `unsafe_code = "forbid"`, so RS1 finds nothing in proctor.

## PY1 and PY2: waiting for Python

proctor doesn't read Python. Both rules wait for a design that adds Python as a fifth language. Under the policy above they are rules for Python only, each with its reasons for the other languages, and that design places them. Neither is designed further here.

- **PY1 `no-mutable-default-argument`.** A parameter whose default is a list, a dict, a set, or a call that builds one. Python builds the default once, so every call shares it. *Clean Code in Python* (Mariano Anaya), "Mutable default arguments": "Simply put, don’t use mutable objects as the default arguments of functions. If you use mutable objects as default arguments, you will get results that are not the expected ones." Other tools (from general knowledge): ruff `B006`, pylint `dangerous-default-value`.
- **PY2 `no-raise-without-from`.** A `raise` of a new exception inside an `except` with no `from`. *Clean Code in Python*, "Include the original exception": "Always use the `raise <e> from <o>` syntax when changing the type of the exception." `raise … from None` is the way to hide the cause on purpose, and isn't flagged. Other tools (from general knowledge): ruff `B904`, pylint `raise-missing-from`. The same idea in other languages is passing the cause. For Java, *Effective Java* Item 73 backs it only in some cases: exception chaining "is called for in cases where the lower-level exception might be helpful to someone debugging the problem that caused the higher-level exception". The C# and TypeScript books mined give no backing. Under the policy, a later design could make PY2 one rule with a Java pattern too.

## How we'll know it works

Through the built binary, as the other rules are tested:

1. Each rule's example test passes. Every form in its tables has a marked line in `bad`, and removing a form from the YAML fails the test; the report shows one red run for each form. TypeScript rules have TypeScript and TSX examples. TS3's `<T>{ … }` is in the TypeScript examples only, because TSX has no such form.
2. Each `good` file holds the near misses in the rule's "Not flagged" column, and these:
   - J1: `wait` in a `do`-`while`; `latch.await()`.
   - J2: the `volatile` field, in both forms. Its `bad` file holds a class whose first field is a `private static final` logger, declared before the lazy field.
   - J3: a restore in a later `finally`; a class that `extends Thread`; a `catch` that wraps and throws.
   - J4: `tryLock`; `account.lock()` in a file with no lock import; a comment between `lock()` and a correct `try`. Its `bad` file holds a comment before a `try` with no `finally`, and `a.lock(); try { … } finally { b.unlock(); }`, which a binding of `$X` made too late misses.
   - J5: a `record` that declares neither method; an `equals(Order other)` overload. Its `bad` file holds a `record` with `equals` and no `hashCode`.
   - CS1: `(object? sender, RoutedEventArgs e)`; `override async void`.
   - CS3: `throw new X("…", e)` and `throw other;`. Its `bad` file holds an inner `catch` that throws the outer variable.
   - CS4: a `throw` inside `try` with a `catch`; a `throw` in a lambda inside `Dispose`.
   - TS1: `id: String(i)` in an object literal; `new Number(x)`; `declare global { interface String { … } }`.
   - TS2: `cb: () => any`; `any[]`.
   - TS3: `as const`; `satisfies`; `[] as string[]`.
   - RS1: each placement in "The shape", among them a tail expression, a match arm, a comment with an attribute between, and a comment with a blank line between.
3. `proctor check` with each rule `required` in `[rules]`, on a copy of its `bad` file, reports every marked line with the rule's words and exits 1.
4. A `[rules]` line that names J1 in a repository with no Java file: `proctor check` exits 0, with no error and no note.

   **The filter (test 4a).** With `core` on and `reviewed` below the new rules' editions: in a repository with only Rust files, the trial note lists RS1 and none of the twelve others, and `proctor packs` shows the same `; on trial:` list. A Java file under `check.exclude`, or ignored by git, changes nothing. Adding one committable Java file puts the Java rules in the note on the next run, at `report-only`. With `reviewed` already past J1's edition, the same file meets J1 at its level.
5. The explanation test: it fails on a unit-test registry where a pattern rule has no pattern for C# and its explanation doesn't name C#. Every rule in the registry passes it, R7b and C1 included.
6. `proctor explain no-async-void` prints `pack: core (edition N); recommended level: required; languages: C#`, with `N` its edition. `proctor explain core` ends each pattern rule's line with its languages. A boundary rule's lines are unchanged.
7. The overlaps of § Where these rules meet R1 and C1, each a `proctor check` test with `core` on: an empty `catch (InterruptedException e) {}` gives one R1 and one J3 finding, and an `allow` for R1 covers R1 only; `catch (InterruptedException e) { Thread.currentThread().interrupt(); }` gives none; C#'s `catch (Exception e) { Log(e); throw e; }` gives CS3 only.
8. **The speed guard.** `tests/rule_speed.rs` runs every rule from the registry, but on generated files that hold only the shapes of today's rules, so a new rule's costly path wouldn't run. Each ticket adds its rule's flagged and near-miss shapes to its language's generated unit: many `lock()` statements in a file with a lock import (J4), many `synchronized` blocks in a class with many fields (J2), many `catch (InterruptedException …)` in long methods (J3), many `unsafe` blocks with long comment runs (RS1).

## Turning it on

- **In other repositories.** A repository with `core` on gets each rule on trial, at `report-only`, with the release that holds it, and the trial note names it. Read its findings with `proctor check --include-report-only`, then move `reviewed` on, as packs.md says. A rule in a language the repository doesn't have stays out of the note and doesn't run, until the first file of that language arrives (§ The policy). A repository that lists rules one by one in `[rules]` gets none of them until it names them. Each ticket's line in `CHANGELOG.md` names its rule as consumer impact.
- **In proctor's own repository.** proctor runs `core` at `required`. Each ticket moves `reviewed` on in proctor's `.proctor/config.toml`, as catch-all.md did. proctor is Rust, so the Java, C# and TypeScript rules find nothing, and RS1 finds nothing either: proctor's `Cargo.toml` sets `unsafe_code = "forbid"`.

## The work

One rule per ticket. Each rule ticket also adds its line to `CHANGELOG.md`, its shapes to the speed guard (test 8), moves `reviewed` on in proctor's own configuration, and commits the rule's page that `proctor docs` generates, so `proctor docs --check` passes. All rule tickets add to `core`, so two can't land at once: the second fails the editions test after its rebase ([packs](packs.md)), and they merge one after another.

| # | Ticket | Depends on |
|---|---|---|
| 1 | **A rule's languages.** The `languages:` part of `proctor explain <rule>` and `proctor explain <pack>` for pattern rules, from their patterns; the explanation test (test 5); test 6; the trial filter by language in the note and in `proctor packs`, proved one level down with a unit-test registry, as packs.md ticket 1 proved the trial; the snapshots that change with them | — |
| 2 | **J1** `no-wait-outside-loop`, with test 4 and test 4a through the binary | 1 |
| 3 | **J2** `no-unsafe-double-checked-locking`, with the binding order of § How a pattern ties two names | 1 |
| 4 | **J3** `no-interrupt-swallow`, with test 7's Java part | 1 |
| 5 | **J4** `no-lock-without-finally-unlock` | 1 |
| 6 | **J5** `no-equals-without-hashcode` | 1 |
| 7 | **CS1** `no-async-void` | 1 |
| 8 | **CS2** `no-lock-on-public-object` | 1 |
| 9 | **CS3** `no-throw-ex`, with test 7's C# part | 1 |
| 10 | **CS4** `no-throw-in-dispose-or-finalizer` | 1 |
| 11 | **TS1** `no-object-wrapper-types` | 1 |
| 12 | **TS2** `no-any-return-type` | 1 |
| 13 | **TS3** `no-object-literal-assertion`, at the level question 5 settles | 1 |
| 14 | **RS1** `no-unsafe-without-safety-comment` | 1 |

No ticket needs a new dependency or engine code. A ticket that finds it wants either stops and reports.

The coordinator makes these edits when the design is accepted:

- **`docs/foundations.md`, line 7.** "turns language-agnostic programming rules into deterministic checks" becomes "turns programming rules, each in the languages where it holds, into deterministic checks". [Values and secrets](values-and-secrets.md) asks for the same words.
- **`docs/foundations.md`, Rule and language decisions, the first bullet.** It becomes: "**A rule ticket covers every supported language where the rule holds.** The rule is the unit of work and a language is a translation of it, so one ticket holds one rule's whole context. A ticket that adds a language adds the patterns of every existing rule that holds there. A rule leaves a language out for one of four reasons, which its explanation gives: the problem doesn't exist there, as for R7b in C# and C1 in Rust; the language's compiler checks it by default; no source backs it there yet, and the language is then a candidate for a later language edition; or a pattern there needs types (2026-12-26, `docs/design/language-rules.md`). `core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack. A rule can learn a language later, at a later edition of its pack, on trial (`docs/design/java-imports.md`). The boundary rules L1 and L2 cover Rust, TypeScript and Java, where an import leads to a file; C# waits for a design of its own (`docs/design/layers.md`)."
- **[Packs](packs.md), "A rule that arrives later".** A rule on trial whose languages have no checked file in the repository doesn't run, and neither the note nor `proctor packs` lists it; it appears on trial with the first such file, while `reviewed` is below its edition (§ The policy).
- **[Pattern rules](pattern-rules.md), § Languages.** The same four reasons replace "The one exception …", and the second exception names Java beside Rust and TypeScript.
- **[Packs](packs.md), "What a pack is".** The line that `proctor explain <rule>` prints gains `; languages: …` for a pattern rule, and each rule's line in `proctor explain <pack>` gains the same.
- **[The check engine](check-engine.md), § Explaining a rule.** The same.

## Where the first implementation differs from this text (#110, #111)

Tickets 11 and 12 built TS1 and TS2. The patterns read the syntax tree, so some forms of the tables are narrower or placed differently. Each point below is a choice of that implementation, and a change to one is a change to this list.

- **TS1: the last part of a qualified name is not a use, except through `globalThis`.** The shape of § TS1 flags each `type_identifier` of the five names that is not the `name` of a declaration. The pattern also lets the `name` of a `nested_type_identifier` go, so `glyphs.Symbol` and `lib.String` give no finding: a qualified name is another type, and the book's advice is about the global wrapper types. The one qualifier that does not make another type is the bare `globalThis`. `globalThis.String` is the global wrapper type, so it is a finding, at the name. A longer qualifier, such as `globalThis.lib.String`, is another type.
- **TS1: more kinds of declaration name are let go.** Beside `interface_declaration`, `class_declaration` and `type_alias_declaration`, the pattern lets the name of an `abstract_class_declaration` and of a `class` expression go, because each declares a type of its own. An `enum_declaration` needs no entry: its name is an `identifier` in the grammar, never a `type_identifier`.
- **TS2: a function expression starts at `function`, not at its name.** § TS2 says the finding starts "at the function's name, or at the arrow function". The name of a function expression is a name that only the function sees, and the pattern reads the keyword, so `const f = function named(): any {}` is found at `function`. A declaration, a method and a signature start at their names as the design says, and so does an arrow function at its start.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **The policy: how does a rule that holds in one language get in, and does proctor stay a tool of "language-agnostic" rules?** Every choice that lets these rules in changes foundations' first sentence to "programming rules, each in the languages where it holds".
   - **(a) A pack for each language** (`java`, `csharp`, `typescript`, `rust`), switched on by the repository. A repository chooses by language, a trial note names only its languages' rules, and a `found` line can count each language's files (with `needs: nothing`, and a `Found` variant that reads the pack's own languages, so there's one list). Costs: a pack is defined by its language, so its rules can't learn a second one, and the language edition of `java-imports.md` can't serve them. An idea that holds in two languages becomes two rules in two packs, with two slugs, two sets of words and two explanations: a second copy of one rule, which delegation.md § Review counts as a defect. The findings already hold several such ideas: equals and `hashCode`, throwing a generic `Exception`, losing an exception's cause, a lock without `finally` beside C#'s `Monitor.Enter`. And the `core` test of the book-rules designs puts a rule by its subject, not its language: under (a), V3 of [values and secrets](values-and-secrets.md), which holds in Java and C#, would be twins in two packs.
   - **(b) Only rules that hold in three or more languages.** No change to foundations. Cost: none of these thirteen is built, and the language books' strongest rules are idioms of one language.
   - **(c) `core`, under today's exception as written.** No new reason. Cost: only the rules whose problem exists nowhere else can join: CS1, CS3, J2, TS1, TS3, and arguably CS4. RS1, J1, J3, J4, J5, CS2 and TS2 can't, unless they get patterns in C# or Rust with no source behind them.
   - **(d) One pack for every rule of one language,** such as `idioms`. Cost: a grouping by kind of rule, not by concern, under one level ceiling for four languages. With the trial filter by language, it has the same trial cost as (e). It's (e) with a grouping that fails the `core` test.
   - **(e) Each rule names its languages, with a reason for each it leaves out, in a topical pack.** As designed above. Costs: foundations' completeness rule becomes a rule of stated reasons, and a maintainer judges each reason when the design is accepted. Reason 3 means "not yet", and the candidates say so. `core` grows by thirteen editions. The trial filter by language keeps their notes out of repositories without their languages, at the cost of question 8.

   Recommended: (e), with the trial filter by language. It keeps "the rule is the unit of work and a language is a translation of it", needs no twin, uses the language edition that already exists, and places a rule by the `core` test that every book-rules design uses, so V3 of [values and secrets](values-and-secrets.md) is one `core` rule for Java and C#. (a) is the better fit for a repository that thinks in languages, and its cost is the twins.
2. **J5 in C#?** CS0659 is a compiler warning that's on by default (reason 2). Recommended: no C# pattern. The other choice: a C# pattern in J5, the same rule.
3. **CS2 in Java?** Java's `synchronized` methods lock `this` and the class by design, the books mined back no Java rule, and on the monorepo a Java pattern would flag only deliberate locks on `X.class`. Recommended: C# only. The other choice: a Java pattern for `synchronized (this)` and `synchronized (X.class)`.
4. **Codes.** J, CS, TS and RS name each rule's language. Under (e) that departs from layers.md's question 6, a letter from the pack, because every rule here is in `core`. The coordinator settles the codes of all five book-rules designs together. Recommended: these codes until then.
5. **TS3's level, or TS3 at all.** About nine in ten of what a text search finds on the monorepo are partial objects in tests. Recommended: build it at `report-only`. The other choices: `flagged`, which would print every test fixture; or leave TS3 out.
6. **The other recommended levels.** All `required`: J1, J2, J3, J4, J5, CS1, CS2, CS3, CS4, TS1, TS2, RS1. Two are closer calls:
   - **J4** is `required` because the import condition keeps out `lock()` methods of the domain, and its shape passes comments before the `try`. Without the condition, `flagged`. Recommended: the condition, at `required`.
   - **J3** is `required` because the book's one exception, a class that `extends Thread`, is visible in the file. Recommended: `required`.
7. **CS1: is `override async void` flagged?** Its signature is fixed by the base class, as F2 leaves overrides alone. Recommended: not flagged. The other choice: flag it, and the answer is an `allow`.
8. **Does a trial note leave out a rule whose language has no file in the repository?** Recommended: yes, as § The policy states. Without it, a Rust-only repository would read twelve rules it can never meet in every note until it moved `reviewed` on. The costs: the note and `proctor packs` depend on the repository's files, so `proctor packs` lists them for `core` too; and a repository that moves `reviewed` past a filtered rule's edition, while it has no file of that language, meets that rule at its level, with no trial, when its first file of the language arrives, as it meets every older `core` rule. The other choice: no filter, and one `reviewed` edit per release clears the note.

[^counts]: Counted by the author on 2026-12-26, read only, on the committed files of the monorepo, with `git grep -P` (counts of matching lines; `-A3` or `-B2 -A2` to read the lines around a match). Java, `-- '*.java'`: `'catch\s*\(\s*InterruptedException'` (12, each followed by `Thread.currentThread().interrupt()`); `'boolean equals\(\s*(final )?Object'` (6, one per file, each file also matching `'int hashCode\(\)'`); `'\bsynchronized\b'` (8); `'\bvolatile\b'` in the three files that lock on `X.class` (the three lazy fields); `'(\.|\b)wait\((\)|[0-9a-zA-Z_ ,]+\))'` (0); `'\.lock\(\);'` (0). TypeScript, `-- '*.ts' '*.tsx'`: `':\s*(String|Number|Boolean|Symbol|BigInt)\b'` (27); `'\)\s*:\s*(any|Promise<any>)\b'` (0); `'\}\s*\)?\s*as\s+(?!const\b|unknown\b|any\b)[A-Za-z]'` (128) and `'(^|[=(:,]\s*)\[[^\[\]]*\]\s*as\s+(?!const\b|unknown\b|any\b)[A-Za-z]'` (26), and the same two limited to `'*.test.ts' '*.test.tsx' '*.spec.ts' '*.spec.tsx' '**/test/**' '**/tests/**' '**/__tests__/**' '**/e2e/**'` (117 and 22).
