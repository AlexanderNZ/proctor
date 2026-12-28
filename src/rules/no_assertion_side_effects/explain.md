# no-assertion-side-effects (C18)

An assertion changes state, so the program does something different when assertions are off.

## What it catches

In Java and C#: an assertion that some builds remove, with an assignment or an increment or decrement in it. The finding starts at the assertion (`assert` in Java, the start of `Debug.Assert` in C#), so an `allow` goes on the line above it. One assertion gives one finding, however many side effects it holds.

- **Java.** An `assert` statement, its condition and its message (`assert c : msg;`). Flagged inside it: an assignment (`=`, `+=`, `-=` and the other compound forms) and an increment or a decrement (`++`, `--`, before or after the name). Java runs with assertions off unless `-ea` is given, so `assert queue.size() == count++;` passes every test that runs with assertions on, and does nothing in production.
- **C#.** A call of `Debug.Assert`, `System.Diagnostics.Debug.Assert` or `global::System.Diagnostics.Debug.Assert`, all its arguments. Flagged inside it: an assignment (`=`, `+=`, `??=` and the rest) and a prefix or postfix `++` or `--`. `Debug.Assert` is compiled into the Debug build that the tests run, and out of the Release build that ships.

### What is not a finding

- **A lambda, an anonymous method or an anonymous class in the assertion.** Its work happens when it is called, and not where the assertion is: `assert run(() -> n++) > 0;`, `Debug.Assert(Run(() => n++) > 0);`.
- **A method call**, also a call that changes state: `assert seen.add(id);`, `Debug.Assert(queue.TryDequeue(out var job));`. See "What it misses, by design".
- **`Trace.Assert`** in C#. Release builds keep it.
- **A pattern that declares a variable** (`x is Order o && o.Paid`) and an `out var` argument.
- **A comparison** (`==`, `!=`, `<`, `>=`) and arithmetic, including a minus sign before a name (`n - -1`).
- **A comment or a string** that holds the words of an assertion.

## Why TypeScript has no pattern

`console.assert` and Node's `assert` run in every build. Their arguments run whatever happens, so the problem that this rule checks for does not exist in TypeScript by default. A bundler can be told to drop `console` calls (esbuild's `drop`, terser's `drop_console`), but that is in a build file, not in the file under check, and a finding would be false in every repository that does not.

## Why Rust has no pattern

`debug_assert!` is removed from release builds, so the problem exists in Rust. But the arguments of a Rust macro reach the syntax tree as tokens, not as expressions, so a pattern cannot find an assignment in them. The forms that the rule reads are also rare there: an assignment has the type `()`, so it can only appear inside a block (`debug_assert!({ n += 1; n > 0 })`), and Rust has no `++`. The common form of the bug in Rust is a call that takes `&mut self`, such as `debug_assert!(seen.insert(id))`, and seeing that needs the type of the receiver. So the problem exists in Rust, the compiler does not check it, and a pattern there needs types.

## Why it matters

*Code Complete* (Steve McConnell), "Guidelines for Using Assertions": "Avoid putting executable code into assertions. Putting code into an assertion raises the possibility that the compiler will eliminate the code when you turn off the assertions."

That is worse than it sounds, because the tests are what see the work done. The tests run with assertions on, and the program that ships runs with them off. So the code passes every test and behaves in another way in production.

## False alarms and what to do

- **An assignment to a local that only the same assertion reads**, such as `assert (n = parts.length) > 0 : n;`. Removing it changes nothing. Answer: the fix below anyway. It costs one line, and the next person cannot make it matter. When you keep it, an `allow` that says so.
- **An assignment in an object initializer** (`Debug.Assert(new Order { Id = 1 }.Id == 1)`). It sets a new object, so it changes no state that the program keeps, but a setter can do work. The rule reads it as an assignment. Answer: build the object on its own line.

## What it misses, by design

- **A call that changes state:** `assert seen.add(id)`, `Debug.Assert(queue.TryDequeue(out var job))`, `assert it.next() != null`. This is the common form of the bug. Without the type of the receiver, the name of a method is a hint, not a fact: `BigDecimal.add` changes nothing, and `Set.add` does. A fixed list of names would make every finding a guess.
- `Assert(..)` after `using static System.Diagnostics.Debug;`, and other `Debug` calls (`Debug.WriteLine(i++)`), which Release builds remove too. The rule is about assertions.
- All of TypeScript and Rust, above.

## Bad

```java
assert queue.size() == count++;
```

## Good

```java
int expected = count++;
assert queue.size() == expected;
```

## The fix

The fix is the book's: "Put executable statements on their own lines, assign the results to status variables, and test the status variables instead." Do the assignment or the increment in its own statement, keep the result in a variable, and assert on the variable.
