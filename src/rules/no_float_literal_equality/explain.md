# no-float-literal-equality (C17)

A floating-point value is compared to a literal with `==` or `!=`, and floating-point values that should be equal often aren't.

## What it catches

In Rust, Java, TypeScript, TSX and C#: `==` or `!=` with a floating-point literal, other than zero, on one side. The finding starts at the comparison, so an `allow` goes on the line above the line where the comparison starts.

The literal can be on either side, can have a minus sign (a plus sign is not read), and can be in brackets, to three levels: `x == 0.1`, `0.1 != x`, `x == -0.5`, `x == (0.5)`, `x == -((0.5))`. A comparison with a literal on both sides is one finding.

### The literals, by language

- **Rust.** A float literal: `0.1`, `1.`, `2.5e3`, `1e3`, `1.5_f32`; and a whole number with an `f32` or `f64` suffix: `1f64`. Not an integer (`x == 1`), and not `x.eq(&0.5)`.
- **Java.** `0.1`, `.5`, `1.`, `1.5f`, `2.0e3`, `1d`, and the hex form `0x1.8p1`. Not an integer (`x == 1`), and not a named constant (`x == HALF`).
- **C#.** `0.1`, `.5`, `1.5f`, `2.0d`, `1e-3`. Not a `decimal` literal (`1.5m`, `1.5M`): decimal is exact, so `==` is right for it.
- **TypeScript and TSX.** `==`, `!=`, `===` and `!==` with a number written with a `.` or an exponent: `0.1`, `1.0`, `1e-3`, `.5`. Not an integer (`x === 1`), not a hex, binary or octal literal (`0xE`), and not a `bigint` (`10n`).

### What is not a finding

- **Zero.** A literal whose digits are all zero is never a finding: `0.0`, `0.`, `.0`, `0f`, `0.0_f64`, `-0.0`, `0e0`. See "Why not zero".
- `<`, `<=`, `>` and `>=`. A range check against a float literal is how a tolerance is written, so a rule that flagged it would flag the fix.
- A named constant (`x == RATE`), and a whole number compared to a float variable (`x == 1`).
- A literal inside another expression (`x == y + 0.1`, `x * 0.5 == y`, `x == round(0.1)`).
- A comparison in a comment or in a string.

## Why not zero

`if (divisor == 0.0)` before a division is routine, and so is a check for a value that was set to zero and never computed. The books name no exception for it. The exception for zero is a choice of this rule, and it is permanent: a literal of zero is never flagged, in any edition.

## Why a literal written as a float, in TypeScript

Every TypeScript number is a float, so `count === 3` compares two floats. But a literal written as `3` says that the code means a whole number, which a double holds exactly. A literal written as `0.1` or `1.0` says that the code works with fractions, which is the case that the books warn about. That is the same test as in the other languages: how the literal is written.

## Why it matters

*Code Complete* (Steve McConnell), "Floating-Point Numbers": "Avoid equality comparisons. Floating-point numbers that should be equal are not always equal." *Write Great Code, Volume 1* (Randall Hyde), chapter 4: "Comparing floating-point numbers is very dangerous." `0.1 + 0.2 == 0.3` is false in every language that this rule reads.

## False alarms and what to do

- **A value that is set and never computed**, and compared with the literal that it was set from: a zoom level, a playback speed picked from a list, a default scale (`if (scale == 1.0) return image;`). The exact comparison is right, because no arithmetic touched the value. Answer: an `allow` that says so, or a tolerance anyway. A tolerance costs nothing, and it survives the day that someone computes the value.
- **A value parsed from the same text as the literal** (`Double.parseDouble("0.5") == 0.5`). Answer: the same.
- **A test that asserts an exact result** with `==`, of arithmetic that is exact by design. Answer: the assertion of the test framework, with a tolerance.

## What it misses, by design

- **Two variables** (`a == b`). Whether they are floats needs their types, and the rule reads one file's syntax. This is most of the real cases, and the reason that the rule is narrow.
- A named constant (`x == RATE`), and a whole number compared to a float variable (`x == 1`).
- C#'s `is` pattern (`x is 0.1`) and a `case 0.1:` label, Rust's `match` arm `0.1 =>`, and a switch `case` in TypeScript and Java.
- A comparison inside a Rust macro, `assert_eq!(x, 0.1)` included: a macro's arguments reach the syntax tree as tokens, not as expressions.
- A literal in more than three levels of brackets and minus signs.
- `assertEquals(0.1, x)` and other library calls that compare exactly.

## Bad

```java
if (scale == 0.1) {
    reset();
}
```

## Good

```java
if (Math.abs(scale - 0.1) < 1e-9) {
    reset();
}
```

## The fix

Check that the absolute difference of the two values is less than a small tolerance: `Math.abs(a - b) < EPSILON` in Java, `(a - b).abs() < EPSILON` in Rust, `Math.Abs(a - b) < Epsilon` in C#, `Math.abs(a - b) < EPSILON` in TypeScript. Pick the tolerance from the scale of the values. When the value is only ever set, never computed, say so in an `allow`.
