# no-unsafe-without-safety-comment (C14)

An `unsafe` block or `unsafe impl` with no comment that says why it is sound.

## What it catches

In Rust: an `unsafe { … }` block, and an `unsafe impl`, with no `SAFETY:` comment where the rule looks for it. The finding starts at the word `unsafe`, so an `allow` goes on the line above it.

A comment counts as the proof when its text, after `//` or `/*` and spaces, starts with `SAFETY:`. It must be in capitals and have the colon: `// safety: …` and `// SAFETY …` are not a proof. The rule looks in three places, and one is enough:

1. **Just before the block or the impl itself.** Comments and attributes may lie between the proof and the block, and so may blank lines. A proof of several lines counts when its first line starts with `SAFETY:`. This covers a proof above a `let`, above a statement, above a tail expression, above a match arm, and above an argument that is on its own line.
2. **Just before the nearest statement, `let`, item or match arm that holds the block.** A proof above `let value = if ready { unsafe { read() } } else { 0 };` covers the block in it. So does a proof above a `fn` whose body is one `unsafe` tail expression.
3. **As the first thing in the block**, as in `unsafe { // SAFETY: … }`.

These are findings:

- `let byte = unsafe { *pointer };` with no proof, and the same as a statement, a tail expression, a match arm or an argument;
- `unsafe impl Send for Handle {}` with no proof, also with generics or a `where` clause;
- a block under a comment that is not a proof, such as `// The pointer is valid.` or `// safety: …`;
- a block with the proof after it, or with another statement between the proof and the block;
- a block whose proof is not the first thing in it;
- the second block of two in a row under one comment: the comment covers the first block only;
- `unsafe` in `#[cfg(test)]` code, and in the body of an `unsafe fn`. A test's block needs its proof as much as any other.

These are not findings:

- a block or an impl that has the proof in one of the three places above;
- an `unsafe fn` declaration, an `unsafe trait` declaration, an `unsafe extern` block and an `#[unsafe(…)]` attribute: they are other syntax, and the rule reads blocks and impls;
- the word `unsafe` in a comment, a string or a name.

The rule is for Rust only. The other languages that proctor reads are left out for these reasons:

- **C#** has `unsafe` blocks. No source backs a rule there yet, so C# is a candidate for a later language edition.
- **Java** has no `unsafe` block, so the problem does not exist there.
- **TypeScript** (and TSX) has no `unsafe` block, so the problem does not exist there.

## Why it matters

The compiler can not check what an `unsafe` block promises. The person who writes it makes the promise, and the comment is the proof that the promise holds. Writing it is the check.

*Rust for Rustaceans* (Jon Gjengset), chapter 9: "you should also document all unsafe implementations and blocks—think of this as providing proof that you do indeed uphold the contract the operation in question requires." And: "I have caught mistakes many times by trying to write the safety comment for an unsafe block and realizing halfway through that I actually don’t uphold a key invariant."

The book does not name the `SAFETY:` prefix. It is the convention of the standard library and of clippy.

## False alarms and what to do

- **One comment above several blocks in a row.** Only the first block is covered. Answer: write a comment for each block. Each block has its own proof.
- **Generated code.** Answer: put it in `check.exclude`.
- **`unsafe` in a test.** A test's block is flagged too. Answer: write the proof. If a test must skip it, put an `allow` above the block, and say why.

## What it misses, by design

- **`unsafe` inside a macro call.** The body of a macro call reaches the syntax tree as tokens, so the rule does not see it.
- **An unsafe operation directly in the body of an `unsafe fn`, with no block.** Editions of Rust before 2024 allow it.
- **A `SAFETY:` comment that proves nothing.** The rule checks that a proof is there, not that it is right.
- **A stale proof.** The rule can not ask for "no blank line between", so a `SAFETY:` comment counts when only comments, attributes and blank lines lie between it and the block. A proof that a later edit left above a block that moved away from it still counts, if nothing but comments separates them. A reviewer sees this in the diff.
- **One comment that covers nested blocks.** A `SAFETY:` comment above an `if` or a `for` that is a statement covers each `unsafe` tail expression in its branches or body that has no statement of its own, and one above a `fn` covers an `unsafe` tail expression with nothing between. Narrowing this would flag the common comment above one statement that holds one block.
- **One comment above a `mod` or an `impl` that holds several blocks or impls.** A `SAFETY:` comment above `mod inner { … }` covers each `unsafe impl` in it, because the `mod` is the nearest item. Write a comment for each impl.
- **A doc comment is no proof.** `/// SAFETY: …` does not count, because the text after `//` is `/ SAFETY: …`. Use `// SAFETY: …`.
- **The `# Safety` section in the docs of an `unsafe fn`.** That is a different rule.

## Bad

```rust
fn first_byte(pointer: *const u8) -> u8 {
    let byte = unsafe { *pointer };
    byte
}

unsafe impl Send for Handle {}
```

## Good

```rust
fn first_byte(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    let byte = unsafe { *pointer };
    byte
}

// SAFETY: a `Handle` owns its byte, and nothing in it is tied to a thread.
unsafe impl Send for Handle {}
```

## The fix

Write a `// SAFETY:` comment above the block or the impl. Name the invariant that makes it sound: which pointer is valid, who owns the value, why no other thread uses it. If you can not name one, the code may not be sound: stop and find out before you keep the `unsafe`.
