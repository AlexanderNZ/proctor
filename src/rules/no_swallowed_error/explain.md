# no-swallowed-error (R1)

An error is caught and then dropped, so nobody learns that it happened.

## What it catches

In Rust:

- a `match` arm `Err(..) => {}` or `Err(..) => ()`;
- `if let Err(..) = … {}` with an empty body;
- an `Err` arm, or an `if let Err` body, that only logs: `println!`, `eprintln!`, `log::…!` or `tracing::…!`;
- `.ok();` on its own line, which turns a failure into nothing and throws it away.

A comment in the handler does not count as handling. The rule leaves `let _ = something();` alone: that is how Rust says "ignored on purpose", and whether that is allowed is a different rule.

## Why it matters

A failure that nobody sees still happens. The program carries on in a state that its author did not plan for, and the first sign of trouble is a symptom far from its cause. A 2014 study of production failures in distributed systems (Yuan et al., "Simple Testing Can Prevent Most Critical Failures", OSDI) found that 92% of the catastrophic failures came from errors that were signalled and then handled badly, and 35% came from handlers this simple: empty, only logging, or a TODO.

Logging is not handling. A log line records that something went wrong, then the code carries on as if nothing did.

## Bad

```rust
match charge.refund() {
    Ok(receipt) => send(receipt),
    Err(_) => {} // the refund failed, and nobody will ever know
}
```

## Good

```rust
let receipt = charge.refund()?;
send(receipt);
```

## The fix

Handle the error, return it with `?`, or say in code why it's safe to ignore.
