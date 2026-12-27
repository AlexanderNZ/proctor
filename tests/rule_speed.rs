//! The speed guard of the pattern rules (docs/design/pattern-rules.md, "Size and speed"). A rule
//! whose cost grows faster than the size of a file must fail here, in proctor's own tests, not in a
//! user's repository. F7 once took 66 of 69 seconds on a large monorepo, and no test noticed.
//!
//! For each language, the test writes one large generated file. The file holds the shapes that the
//! rules read: imports, calls, `try` and `catch`, loops, `wait` calls, lazy fields behind `synchronized` blocks, `catch` of an interrupt in long methods, `lock()` statements in a file that imports a lock, classes with many members and an `equals` method, `async` methods with long parameter lists, `lock` statements around long bodies, `throw` statements in nested `catch` clauses, `throw` statements in `Dispose` methods and finalizers, `unsafe` blocks under long runs of comments, names that say secret with a placeholder or a secret as the value, PEM keys and `Bearer` values under any name, methods whose `return null` sits under deep blocks and lambdas, long runs of comparisons with `==` and `!=` beside literals and brackets, assertions with long chains, deep brackets and nested lambdas, reads of repository fields under long chains of lambdas and deep loops, reads of database libraries under the same shapes and at the end of long chains, query texts built from long chains of parts, string literals with long runs of Cypher path marks, responses in `catch` blocks and error handlers, with and without a stack form, under deep blocks, one value class with hundreds of setters and fields, an `equals` of many comparisons and a nested builder, interfaces of many methods with long
//! parameter lists and functions with more parameters than the limit, `else if` chains and
//! `match` or `switch` statements of many arms, functions nested past the limit with a closure or
//! a lambda in the innermost block, functions with a flag
//! argument and calls that pause. Then it runs `proctor check` with one rule on, for each rule that has a pattern in
//! that language, and compares the time of each rule with the median time of the rules on the same
//! file. The rules come from the registry and the languages from the rule's own list, so a rule or
//! a language that is added later is covered with no edit here.
//!
//! The comparison is a ratio and not a number of seconds, so a slow or a busy machine moves every
//! rule together and the ratio stays the same.
//!
//! Time: the guard takes about 20 seconds in a debug build on a laptop (one run of each rule on
//! each file, and up to `RETRIES` more runs for a rule that is over the limit). Its three tests
//! take about 30 seconds together. They must stay under 60 seconds.

#![expect(
    clippy::unwrap_used,
    reason = "test code: a panic reports the failure; allow-*-in-tests covers #[test] functions only"
)]

use std::collections::BTreeMap;
use std::fmt::Write;
use std::process::Command as Process;
use std::time::{Duration, Instant};

use assert_cmd::Command;
use assert_fs::TempDir;
use assert_fs::prelude::*;
use proctor::language::Language;
use proctor::rules::{REGISTRY, RuleKind, RuleSpec};

/// The generated file of each language has at least this many bytes. A file of this size is
/// larger than most source files, and a rule whose cost grows faster than the size of a file shows
/// it here: F7 before #34 took more than 10 seconds on it, and the other rules took 0.3 seconds.
const FILE_BYTES: usize = 200_000;

/// One rule may take this many times as long as the median rule on the same file. The parse of
/// the file is a cost that every rule shares, so rules that read the tree once take about the same
/// time. On the rules and files of #37 the slowest rule took 1.5 to 2.7 times the median in many
/// runs (R7b on Rust and TypeScript), and a rule within the limit has a cost of the same kind as
/// the others. The limit is above that, with room for a busy machine, and far below the cost of
/// the F7 defect: before #34, F7 ran into `RUN_LIMIT`, more than 10 times the median.
const LIMIT_IN_MEDIANS: u32 = 4;

/// A rule that is over the limit runs up to this many more times, until one run is inside the
/// limit, before it fails, for the same reason.
const RETRIES: usize = 2;

/// A run that lasts longer than this is stopped and counts as this long. The wait for a rule with
/// a runaway cost stays short. It is more than ten times the usual run of a rule on a file.
const RUN_LIMIT: Duration = Duration::from_secs(5);

/// Each this many functions of a generated file, one holds one of each shape that a rule flags.
/// Few shapes are findings, as in real code: the cost of a finding is not the subject.
const FUNCTIONS_PER_FINDING: usize = 40;

/// The header of a generated file: the imports that the rules that depend on an import read.
fn header(language: Language) -> &'static str {
    match language {
        Language::Rust => {
            "use std::fs;\nuse std::thread::sleep;\nuse std::time::Duration;\nuse reqwest::{Client, Url};\nuse sqlx::PgPool;\n\n"
        }
        Language::Java => {
            "import java.io.IOException;\nimport java.net.URI;\nimport java.net.http.HttpClient;\nimport java.net.http.HttpRequest;\nimport java.nio.file.Files;\nimport java.nio.file.Path;\nimport java.util.concurrent.TimeUnit;\nimport java.util.concurrent.locks.Lock;\nimport java.util.concurrent.locks.ReentrantLock;\nimport jakarta.persistence.EntityManager;\nimport org.springframework.jdbc.core.JdbcTemplate;\n\n"
        }
        Language::TypeScript | Language::Tsx => {
            "import axios from \"axios\";\nimport { setTimeout as sleep } from \"node:timers/promises\";\nimport Database from \"better-sqlite3\";\nimport { Pool } from \"pg\";\n\n"
        }
        Language::CSharp => {
            "using System;\nusing System.Data;\nusing System.IO;\nusing System.Net.Http;\nusing System.Threading;\nusing System.Threading.Tasks;\nusing Dapper;\nusing Microsoft.EntityFrameworkCore;\n\n"
        }
    }
}

/// The `index`th unit of a generated file: a function with ordinary calls, a handled error and a
/// bounded loop. One unit in `FUNCTIONS_PER_FINDING` also holds one of each shape that a rule flags.
fn unit(language: Language, index: usize) -> String {
    let flagged = index.is_multiple_of(FUNCTIONS_PER_FINDING);
    match language {
        Language::Rust => rust_unit(index, flagged),
        Language::Java => java_unit(index, flagged),
        Language::TypeScript => typescript_unit(index, flagged, false),
        Language::Tsx => typescript_unit(index, flagged, true),
        Language::CSharp => csharp_unit(index, flagged),
    }
}

fn rust_unit(index: usize, flagged: bool) -> String {
    let mut text = format!(
        "fn step{index}(path: &str, url: Url) -> Result<String, Error> {{\n    let value = compute({index});\n    render(&value, path);\n    log(\"step {index}\");\n    if let Err(error) = fs::remove_file(path) {{\n        handle(error);\n    }}\n    for attempt in 0..3 {{\n        retry(attempt);\n    }}\n    let body = Client::new().get(url).timeout(Duration::from_secs(5)).send().await?;\n    Ok(value)\n}}\n\n"
    );
    text.push_str(&library_read_unit(Language::Rust, index, flagged));
    text.push_str(&text_unit(Language::Rust, index, flagged));
    text.push_str(&path_unit(Language::Rust, index, flagged));
    text.push_str(&leak_unit(Language::Rust, index, flagged));
    if flagged {
        write!(
            text,
            "fn flagged{index}(path: &str, url: Url) {{\n    sleep(Duration::from_secs(1));\n    std::thread::sleep(Duration::from_millis(10));\n    if let Err(_) = fs::remove_file(path) {{}}\n    loop {{\n        poll();\n    }}\n    reqwest::get(url).await;\n}}\n\npub fn save{index}(overwrite: bool) {{\n    if overwrite {{\n        write_over();\n    }} else {{\n        write_new();\n    }}\n}}\n\n"
        )
        .unwrap();
    }
    text.push_str(&rust_unsafe_unit(index, flagged));
    text.push_str(&parameter_unit(Language::Rust, index, flagged));
    text.push_str(&nesting_unit(Language::Rust, index, flagged));
    text.push_str(&secret_unit(Language::Rust, index, flagged));
    text.push_str(&float_unit(Language::Rust, index, flagged));
    text
}

/// Many `unsafe` blocks, for C14 `no-unsafe-without-safety-comment`: the rule looks back through
/// the siblings of a block and of its enclosing statement, past comments and attributes, so the
/// cost grows with a long run of comments and with deep nesting. Each near miss has a `SAFETY:`
/// comment at the top of a long run of other comments, or in a block that starts with it, or
/// above a statement that holds blocks several levels down. When `flagged`, the unit also holds
/// blocks and impls with a long run of comments that holds no proof, and a long list of blocks
/// under one comment, where only the first is covered.
fn rust_unsafe_unit(index: usize, flagged: bool) -> String {
    let mut run = String::new();
    for line in 0..40 {
        writeln!(run, "    // Line {line} of a long note.").unwrap();
    }
    let mut text = String::new();
    for member in 0..30 {
        write!(
            text,
            "fn proved{index}x{member}(pointer: *const u8) -> u8 {{\n    // SAFETY: the caller passes a live pointer.\n{run}    #[allow(unused_unsafe)]\n    let first = unsafe {{ *pointer }};\n    let second = unsafe {{\n        // SAFETY: the offset is inside the buffer.\n        *pointer.add({member})\n    }};\n    // SAFETY: the same pointer, read twice.\n    let third = if first > 0 {{ if second > 0 {{ if first > second {{ unsafe {{ *pointer }} }} else {{ 0 }} }} else {{ 0 }} }} else {{ 0 }};\n    first + second + third\n}}\n\n// SAFETY: a handle owns its byte.\nunsafe impl Send for Proved{index}x{member} {{}}\n\n"
        )
        .unwrap();
    }
    if flagged {
        write!(
            text,
            "fn unproved{index}(pointer: *const u8) -> u8 {{\n{run}    let first = unsafe {{ *pointer }};\n"
        )
        .unwrap();
        for member in 0..60 {
            writeln!(
                text,
                "    let second{member} = unsafe {{ *pointer.add({member}) }};"
            )
            .unwrap();
        }
        write!(
            text,
            "    first\n}}\n\n{run}unsafe impl Send for Unproved{index} {{}}\n\n"
        )
        .unwrap();
    }
    text
}

/// A Java class with many fields and many `synchronized` blocks, for C3
/// `no-unsafe-double-checked-locking`: the rule looks for the declaration of a field in the
/// class that holds the lock, and the cost of that search grows with the fields of the class.
/// Each lock is a near miss: its field is `volatile`, or its check is not a `null` check. When
/// `flagged`, the class also holds one double-checked lock on a field that is not `volatile`.
fn java_lazy_unit(index: usize, flagged: bool) -> String {
    let mut text = format!(
        "class Lazy{index} {{\n    private static final Logger LOG = Logger.getLogger(\"lazy{index}\");\n"
    );
    for field in 0..12 {
        writeln!(text, "    private int plain{field};").unwrap();
    }
    text.push_str("    private volatile Helper safe;\n    private Helper plainLazy;\n    private boolean ready;\n\n");
    for block in 0..4 {
        write!(
            text,
            "    Helper safe{block}() {{\n        if (safe == null) {{\n            synchronized (this) {{\n                if (safe == null) {{\n                    safe = new Helper();\n                }}\n            }}\n        }}\n        return safe;\n    }}\n\n    void flag{block}() {{\n        if (!ready) {{\n            synchronized (this) {{\n                ready = true;\n            }}\n        }}\n    }}\n\n"
        )
        .unwrap();
    }
    if flagged {
        text.push_str(
            "    Helper unsafe() {\n        if (plainLazy == null) {\n            synchronized (this) {\n                if (plainLazy == null) {\n                    plainLazy = new Helper();\n                }\n            }\n        }\n        return plainLazy;\n    }\n",
        );
    }
    text.push_str("}\n\n");
    text
}

/// A Java class with long methods that hold many `catch (InterruptedException …)`, for C4
/// `no-interrupt-swallow`: a `catch` that has lost the interrupt makes the rule search the whole
/// method for a call named `interrupt`, and the cost of that search grows with the method. Each
/// `catch` is a near miss: the method restores the interrupt in a `finally` at its end, so the
/// search reads every statement of the method before it finds the call. When `flagged`, the
/// class also holds one method whose `catch` swallows the interrupt.
fn java_interrupt_unit(index: usize, flagged: bool) -> String {
    let mut text = format!("class Waiter{index} {{\n");
    for method in 0..3 {
        write!(
            text,
            "    void run{method}() {{\n        boolean interrupted = false;\n"
        )
        .unwrap();
        for step in 0..10 {
            write!(
                text,
                "        step({step});\n        try {{\n            queue.take();\n        }} catch (InterruptedException e) {{\n            interrupted = true;\n        }}\n"
            )
            .unwrap();
        }
        text.push_str("        for (int i = 0; i < 20; i++) {\n            work(i);\n        }\n        if (interrupted) {\n            Thread.currentThread().interrupt();\n        }\n    }\n\n");
    }
    if flagged {
        text.push_str(
            "    void swallow() {\n        try {\n            queue.take();\n        } catch (InterruptedException e) {\n            cleanup();\n        }\n    }\n",
        );
    }
    text.push_str("}\n\n");
    text
}

/// A Java class with many `lock()` statements, for C5 `no-lock-without-finally-unlock`. The
/// file imports a lock (see [`header`]), so the rule reads each `lock()` statement: one that has
/// its `try` and `finally` passes at the first test, and one that lacks it makes the rule search
/// the file for the import. Each lock is a near miss: a comment between `lock()` and its `try`,
/// a `lock()` inside the `try` it guards, a receiver that is a call, or a `lock` call of the
/// domain that takes an argument. When `flagged`, the class also holds a method whose `lock()`
/// has no `try` after it, and one that unlocks another lock in its `finally`.
fn java_lock_unit(index: usize, flagged: bool) -> String {
    let mut text = format!(
        "class Locker{index} {{\n    private final Lock lock = new ReentrantLock();\n    private final Lock other = new ReentrantLock();\n    private int count;\n\n"
    );
    for method in 0..3 {
        writeln!(text, "    void guarded{method}() {{").unwrap();
        for step in 0..10 {
            write!(
                text,
                "        lock.lock();\n        // The lock is held from here.\n        try {{\n            count += {step};\n        }} finally {{\n            lock.unlock();\n        }}\n        account.lock(\"step {step}\");\n"
            )
            .unwrap();
        }
        text.push_str("    }\n\n");
        write!(
            text,
            "    void inside{method}() {{\n        try {{\n            lock.lock();\n            locks.get(count).lock();\n            count++;\n        }} finally {{\n            lock.unlock();\n            locks.get(count).unlock();\n        }}\n    }}\n\n"
        )
        .unwrap();
    }
    if flagged {
        text.push_str(
            "    void unguarded() {\n        lock.lock();\n        count++;\n        lock.unlock();\n    }\n\n    void wrongLock() {\n        other.lock();\n        try {\n            count++;\n        } finally {\n            lock.unlock();\n        }\n    }\n",
        );
    }
    text.push_str("}\n\n");
    text
}

/// A Java class with many members and many `equals` methods, for C6 `no-equals-without-hashcode`.
/// The `equals` that has a parameter of type `Object` and a body makes the rule search the whole
/// class body for `hashCode()`, and `hashCode()` is the last member, so the search reads every
/// member before it finds the method. The near misses are the overloads of `equals` and an
/// abstract `equals` in a nested class, which the rule ends at an earlier test. When `flagged`,
/// the class also holds a nested class with `equals` and a `hashCode` that takes a parameter,
/// which is not the `hashCode` of `Object`.
fn java_equals_unit(index: usize, flagged: bool) -> String {
    let mut text = format!("class Value{index} {{\n    private final int number = {index};\n\n");
    for member in 0..40 {
        write!(
            text,
            "    int member{member}(int step) {{\n        return step + number + {member};\n    }}\n\n    boolean equals(Value{index} other{member}) {{\n        return other{member} != null;\n    }}\n\n"
        )
        .unwrap();
    }
    write!(
        text,
        "    abstract static class Base{index} {{\n        public abstract boolean equals(Object other);\n    }}\n\n    @Override\n    public boolean equals(Object other) {{\n        return other instanceof Value{index} v && v.number == number;\n    }}\n\n    @Override\n    public int hashCode() {{\n        return number;\n    }}\n"
    )
    .unwrap();
    if flagged {
        write!(
            text,
            "\n    static class Seeded{index} {{\n        @Override\n        public boolean equals(Object other) {{\n            return other instanceof Seeded{index};\n        }}\n\n        public int hashCode(int seed) {{\n            return seed;\n        }}\n    }}\n"
        )
        .unwrap();
    }
    text.push_str("}\n\n");
    text
}

fn java_unit(index: usize, flagged: bool) -> String {
    let mut text = java_lazy_unit(index, flagged);
    text.push_str(&java_interrupt_unit(index, flagged));
    text.push_str(&java_lock_unit(index, flagged));
    text.push_str(&java_equals_unit(index, flagged));
    text.push_str(&secret_unit(Language::Java, index, flagged));
    text.push_str(&null_collection_unit(Language::Java, index, flagged));
    text.push_str(&float_unit(Language::Java, index, flagged));
    text.push_str(&assertion_unit(Language::Java, index, flagged));
    text.push_str(&repository_unit(Language::Java, index, flagged));
    text.push_str(&library_read_unit(Language::Java, index, flagged));
    text.push_str(&text_unit(Language::Java, index, flagged));
    text.push_str(&path_unit(Language::Java, index, flagged));
    text.push_str(&leak_unit(Language::Java, index, flagged));
    text.push_str(&value_unit(Language::Java, index));
    text.push_str(&parameter_unit(Language::Java, index, flagged));
    text.push_str(&nesting_unit(Language::Java, index, flagged));
    write!(
        text,
        "class Step{index} {{\n    String run(Path path) {{\n        String value = compute({index});\n        render(value, path);\n        log(\"step {index}\");\n        try {{\n            Files.delete(path);\n        }} catch (IOException e) {{\n            handle(e);\n        }}\n        for (int attempt = 0; attempt < 3; attempt++) {{\n            retry(attempt);\n        }}\n        synchronized (this) {{\n            while (!ready({index})) {{\n                wait();\n            }}\n        }}\n        return value;\n    }}\n}}\n\n"
    )
    .unwrap();
    if flagged {
        write!(
            text,
            "class Flagged{index} {{\n    void run(Path path, URI uri) throws InterruptedException {{\n        wait();\n        synchronized (this) {{\n            while (poll()) {{\n                wait(10);\n            }}\n        }}\n        Thread.sleep(10);\n        TimeUnit.SECONDS.sleep(1);\n        try {{\n            Files.delete(path);\n        }} catch (IOException e) {{}}\n        try {{\n            Files.delete(path);\n        }} catch (Exception e) {{\n            fallback();\n        }}\n        while (true) {{\n            poll();\n        }}\n        HttpRequest.newBuilder(uri).build();\n    }}\n\n    public void save(boolean overwrite) {{\n        if (overwrite) {{\n            writeOver();\n        }} else {{\n            writeNew();\n        }}\n    }}\n}}\n\n"
        )
        .unwrap();
    }
    text
}

fn typescript_unit(index: usize, flagged: bool, jsx: bool) -> String {
    let result = if jsx { "<p>{value}</p>" } else { "value" };
    let mut text = format!(
        "export async function step{index}(path: string) {{\n  const value = compute({index});\n  render(value, path);\n  log(\"step {index}\");\n  try {{\n    await remove(path);\n  }} catch (error) {{\n    handle(error);\n  }}\n  for (let attempt = 0; attempt < 3; attempt++) {{\n    retry(attempt);\n  }}\n  await axios.get(path, {{ timeout: 5000 }});\n  return {result};\n}}\n\n"
    );
    if flagged {
        write!(
            text,
            "export async function flagged{index}(path: string, page: Page) {{\n  await sleep(10);\n  await page.waitForTimeout(10);\n  try {{\n    await remove(path);\n  }} catch (error) {{}}\n  try {{\n    await remove(path);\n  }} catch {{\n    fallback();\n  }}\n  while (true) {{\n    poll();\n  }}\n  await axios.get(path);\n}}\n\nexport function save{index}(overwrite: boolean) {{\n  if (overwrite) {{\n    writeOver();\n  }} else {{\n    writeNew();\n  }}\n}}\n\n"
        )
        .unwrap();
    }
    let language = if jsx {
        Language::Tsx
    } else {
        Language::TypeScript
    };
    text.push_str(&parameter_unit(language, index, flagged));
    text.push_str(&nesting_unit(language, index, flagged));
    text.push_str(&typescript_wrapper_unit(index, flagged));
    text.push_str(&typescript_return_type_unit(index, flagged));
    text.push_str(&typescript_literal_unit(index, flagged, jsx));
    text.push_str(&secret_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&null_collection_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&float_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&repository_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&library_read_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&text_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&path_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&leak_unit(
        if jsx {
            Language::Tsx
        } else {
            Language::TypeScript
        },
        index,
        flagged,
    ));
    text.push_str(&value_unit(Language::TypeScript, index));
    text
}

/// Many functions with a `return` of `null` and a written return type, for C16
/// `no-return-null-collection`: the rule reads each `return` and searches up for the function that
/// owns it, so the cost grows with the number of returns and with the depth of the blocks around
/// them. Each near miss gives `null` to a type that says "none" or to a type that is not a
/// collection, or puts the `return` in a lambda, and one method holds a long chain of blocks and
/// lambdas around its returns. No finding comes of it. When `flagged`, the unit also holds methods
/// that return `null` where the type is a collection, an array or a promise of one. Rust has no
/// pattern for the rule, so its unit is empty.
fn null_collection_unit(language: Language, index: usize, flagged: bool) -> String {
    // The text of a class that holds `{m}` members: its head, a near miss and a flagged member.
    // `{m}` is the number of the member.
    let (head, near, hit) = match language {
        Language::Rust => return String::new(),
        Language::Java => (
            format!("class Lists{index} {{\n"),
            "    @Nullable List<String> a{m}() { return null; }\n    Entry b{m}() { return null; }\n    String c{m}() { return null; }\n    CompletableFuture<@Nullable List<String>> d{m}() { return null; }\n    List<String> e{m}() {\n        Supplier<String> none = () -> { return null; };\n        return List.of();\n    }\n",
            "    List<String> f{m}() { return null; }\n    String[] g{m}(boolean found, String[] items) { return found ? items : null; }\n    CompletableFuture<Set<String>> h{m}() { return null; }\n",
        ),
        Language::CSharp => (
            format!("class Lists{index}\n{{\n"),
            "    List<int>? A{m}() { return null; }\n    string B{m}() { return null; }\n    Task<List<int>?> C{m}() { return null; }\n    string D{m} { get { return null; } }\n    List<int> E{m}()\n    {\n        Func<string> none = () => { return null; };\n        return new List<int>();\n    }\n",
            "    List<int> F{m}() { return null; }\n    int[] G{m}() => null;\n    List<int> H{m} { get { return null; } }\n    Task<HashSet<int>> I{m}() { return null; }\n",
        ),
        // TypeScript and TSX read the same shapes.
        Language::TypeScript | Language::Tsx => (
            format!("export class Lists{index} {{\n"),
            "  a{m}(): string[] | null { return null; }\n  b{m}(): string | null { return null; }\n  c{m}(): Promise<string[] | null> { return null; }\n  d{m}(): string[] {\n    const none = () => { return null; };\n    return [];\n  }\n",
            "  e{m}(): string[] { return null; }\n  f{m}(): Set<string> { return undefined; }\n  g{m} = (): Map<string, number> => null;\n  h{m}(): Promise<string[]> { return null; }\n",
        ),
    };
    let mut text = head;
    for member in 0..20 {
        text.push_str(&near.replace("{m}", &member.to_string()));
    }
    if flagged {
        for member in 0..10 {
            text.push_str(&hit.replace("{m}", &member.to_string()));
        }
    }
    text.push_str("}\n\n");
    text.push_str(&deep_returns(language, index));
    text
}

/// Many comparisons with `==` or `!=`, for C17 `no-float-literal-equality`: the rule reads each
/// comparison and looks at both operands through up to three levels of brackets and minus signs,
/// so the cost grows with the number of comparisons and with their nesting. Each near miss
/// compares two variables, or a literal of zero, or a whole number, or uses `<`, or has a literal
/// inside a larger expression, or has deep brackets around a sum, and one expression holds a long
/// chain of them. No finding comes of it. When `flagged`, the unit also holds comparisons with a
/// literal that is not zero, on either side, negated and in brackets. Every language has a unit.
fn float_unit(language: Language, index: usize, flagged: bool) -> String {
    // TypeScript compares with `===`, and the other languages with `==`.
    let equal = match language {
        Language::TypeScript | Language::Tsx => "===",
        _ => "==",
    };
    let unequal = match language {
        Language::TypeScript | Language::Tsx => "!==",
        _ => "!=",
    };
    let near = [
        format!("x {equal} y"),
        format!("x {equal} 0.0"),
        format!("0.0 {unequal} x"),
        format!("x {equal} -0.0"),
        format!("x {unequal} (-(0.0))"),
        format!("x {equal} 1"),
        "x < 0.1".to_owned(),
        "x >= 0.1".to_owned(),
        format!("x * 0.5 {equal} y"),
        format!("(((x + 0.1))) {equal} y"),
        format!("x {equal} (((y)))"),
        format!("x {unequal} y + 0.1"),
    ];
    let hit = [
        format!("x {equal} 0.1"),
        format!("0.1 {unequal} x"),
        format!("x {equal} -((0.5))"),
        format!("(((0.25))) {unequal} x"),
        format!("(y {equal} 1.5)"),
    ];
    // The indent of a statement in the body of the function.
    let indent = match language {
        Language::Rust => "    ",
        Language::TypeScript | Language::Tsx => "  ",
        Language::Java | Language::CSharp => "        ",
    };
    let mut lines = String::new();
    for _ in 0..20 {
        for expression in &near {
            writeln!(lines, "{indent}r = {expression};").unwrap();
        }
        // A long chain of comparisons that are no finding.
        let chain = (0..30)
            .map(|link| format!("x {equal} y{link}"))
            .collect::<Vec<_>>()
            .join(" && ");
        writeln!(lines, "{indent}r = {chain};").unwrap();
    }
    if flagged {
        for _ in 0..10 {
            for expression in &hit {
                writeln!(lines, "{indent}r = {expression};").unwrap();
            }
        }
    }
    match language {
        Language::Rust => format!(
            "fn floats{index}(x: f64, y: f64) -> bool {{\n    let mut r = false;\n{lines}    r\n}}\n\n"
        ),
        Language::Java => format!(
            "class Floats{index} {{\n    boolean run(double x, double y) {{\n        boolean r = false;\n{lines}        return r;\n    }}\n}}\n\n"
        ),
        Language::CSharp => format!(
            "class Floats{index}\n{{\n    bool Run(double x, double y)\n    {{\n        var r = false;\n{lines}        return r;\n    }}\n}}\n\n"
        ),
        Language::TypeScript | Language::Tsx => format!(
            "export function floats{index}(x: number, y: number) {{\n  let r = false;\n{lines}  return r;\n}}\n\n"
        ),
    }
}

/// How many times a unit of D1 `no-query-in-loop` writes each shape of near miss. The rule is the
/// costliest one on the large file: it took about 5 seconds against a median near 1 second with
/// ten, which is the limit of 4 medians and `RUN_LIMIT` on a busy machine. With five, it keeps a
/// margin inside the limit, and a runaway cost still shows.
const READ_SHAPE_REPEATS: usize = 5;

/// Many reads of repository fields, for D1 `no-query-in-loop`: the rule reads each call of a read
/// method and searches up from it for a loop body or an iterating lambda, so the cost grows with
/// the number of calls and with the depth of the code around them. Each near miss is a read in the
/// header of a loop, or a read at the end of a long chain of lambdas that do not iterate, or a read
/// on a name that is not a repository field inside a deep loop. No finding comes of it. When
/// `flagged`, the unit also holds reads in loop bodies and in a lambda passed to a method that
/// iterates. Rust has no pattern for the rule, so its unit is empty.
fn repository_unit(language: Language, index: usize, flagged: bool) -> String {
    // The text of each part of the unit in the language: the field, a call that wraps a lambda,
    // a loop, the read of the field and a read on a name that is not a field.
    let (field, wrap, open_loop, close_loop, read, other) = match language {
        Language::Rust => return String::new(),
        Language::Java => (
            "    private final OrderRepository orders;\n",
            ("run(() -> ", ")"),
            "for (Long id : ids) {",
            "}",
            "orders.findById(id)",
            "other.findById(id)",
        ),
        Language::CSharp => (
            "    private readonly IOrderRepository _orders;\n",
            ("Run(() => ", ")"),
            "foreach (var id in ids) {",
            "}",
            "_orders.FindById(id)",
            "other.FindById(id)",
        ),
        Language::TypeScript | Language::Tsx => (
            "  private orders: OrderRepository;\n",
            ("run(() => ", ")"),
            "for (const id of ids) {",
            "}",
            "this.orders.findOne(id)",
            "other.findOne(id)",
        ),
    };
    let deep_lambdas = format!("{}{read}{};", wrap.0.repeat(12), wrap.1.repeat(12));
    let deep_loops = format!("{}{other};{}", open_loop.repeat(12), close_loop.repeat(12));
    let header = match language {
        Language::Java => "for (Order order : orders.findAll()) { handle(order); }".to_owned(),
        Language::CSharp => {
            "foreach (var order in _orders.FindAll()) { Handle(order); }".to_owned()
        }
        _ => "for (const order of this.orders.find()) { handle(order); }".to_owned(),
    };
    let mut lines = String::new();
    for _ in 0..READ_SHAPE_REPEATS {
        for line in [&deep_lambdas, &deep_loops, &header] {
            writeln!(lines, "        {line}").unwrap();
        }
    }
    if flagged {
        let iterating = match language {
            Language::Java => "ids.forEach(id -> orders.findById(id));",
            Language::CSharp => "ids.ForEach(id => _orders.FindById(id));",
            _ => "ids.forEach((id) => this.orders.findOne(id));",
        };
        for _ in 0..5 {
            writeln!(lines, "        {open_loop} {read}; {close_loop}").unwrap();
            writeln!(lines, "        {iterating}").unwrap();
        }
    }
    match language {
        Language::Java => format!(
            "class Repositories{index} {{\n{field}    void walk(List<Long> ids) {{\n{lines}    }}\n}}\n\n"
        ),
        Language::CSharp => format!(
            "class Repositories{index}\n{{\n{field}    void Walk(List<int> ids)\n    {{\n{lines}    }}\n}}\n\n"
        ),
        _ => format!(
            "export class Repositories{index} {{\n{field}  walk(ids: number[]) {{\n{lines}  }}\n}}\n\n"
        ),
    }
}

/// Many reads of the database libraries, for D1 `no-query-in-loop`: the rule reads each call of a
/// read name, looks for the import of its library, reads the texts of its chain, and searches up
/// for a loop body or an iterating function, so the cost grows with the number of calls, with the
/// length of a chain and with the depth of the code around them. Each near miss is a read in the
/// header of a loop, or a read at the end of a long chain of functions that do not iterate, or a
/// write in a deep loop, or a read at the end of a chain of thirty calls. No finding comes of it.
/// When `flagged`, the unit also holds reads in loop bodies, in a function passed to a method that
/// iterates, and at the end of a long chain in a loop.
fn library_read_unit(language: Language, index: usize, flagged: bool) -> String {
    // The text of each part of the unit in the language: a call that wraps a function, a loop, a
    // read, a write that has the name of a read, the header of a loop with a read, and a chain
    // (its start, the call that goes on it, and the read that ends it).
    let (wrap, open_loop, close_loop, read, write, header, chain) = match language {
        Language::Java => (
            ("run(() -> ", ")"),
            "for (Long id : ids) {",
            "}",
            "jdbc.queryForList(\"SELECT 1\")",
            "jdbc.queryForList(\"DELETE FROM t\")",
            "for (Row row : jdbc.queryForList(\"SELECT 1\")) { handle(row); }",
            (
                "em.createQuery(\"SELECT 1\")",
                ".setParameter(\"a\", 1)",
                ".getResultList()",
            ),
        ),
        Language::CSharp => (
            ("Run(() => ", ")"),
            "foreach (var id in ids) {",
            "}",
            "conn.Query(\"SELECT 1\")",
            "conn.Query(\"DELETE FROM t\")",
            "foreach (var row in conn.Query(\"SELECT 1\")) { Handle(row); }",
            ("db.Orders", ".Where(o => o.Open)", ".ToListAsync()"),
        ),
        Language::TypeScript | Language::Tsx => (
            ("run(() => ", ")"),
            "for (const id of ids) {",
            "}",
            "pool.query(\"SELECT 1\")",
            "pool.query(\"DELETE FROM t\")",
            "for (const row of pool.query(\"SELECT 1\")) { handle(row); }",
            ("db.prepare(\"SELECT 1\")", ".bind(1)", ".all()"),
        ),
        Language::Rust => (
            ("run(|| ", ")"),
            "for id in ids {",
            "}",
            "sqlx::query(\"SELECT 1\").fetch_one(&pool)",
            "sqlx::query(\"DELETE FROM t\").fetch_one(&pool)",
            "for row in sqlx::query(\"SELECT 1\").fetch_all(&pool) { handle(row); }",
            ("sqlx::query(\"SELECT 1\")", ".bind(1)", ".fetch_all(&pool)"),
        ),
    };
    let deep_functions = format!("{}{read};{}", wrap.0.repeat(12), wrap.1.repeat(12));
    let deep_loops = format!("{}{write};{}", open_loop.repeat(12), close_loop.repeat(12));
    let long_chain = format!("{}{}{};", chain.0, chain.1.repeat(30), chain.2);
    let mut lines = String::new();
    for _ in 0..READ_SHAPE_REPEATS {
        for line in [&deep_functions, &deep_loops, header, &long_chain] {
            writeln!(lines, "        {line}").unwrap();
        }
    }
    if flagged {
        let iterating = match language {
            Language::Java => "ids.forEach(id -> jdbc.queryForList(\"SELECT 1\"));",
            Language::CSharp => "ids.ForEach(id => conn.Query(\"SELECT 1\"));",
            Language::Rust => {
                "ids.iter().for_each(|id| { sqlx::query(\"SELECT 1\").fetch_one(&pool); });"
            }
            _ => "ids.forEach((id) => pool.query(\"SELECT 1\"));",
        };
        for _ in 0..5 {
            writeln!(lines, "        {open_loop} {read}; {close_loop}").unwrap();
            writeln!(lines, "        {open_loop} {long_chain} {close_loop}").unwrap();
            writeln!(lines, "        {iterating}").unwrap();
        }
    }
    match language {
        Language::Java => format!(
            "class Libraries{index} {{\n    private final JdbcTemplate jdbc;\n    private final EntityManager em;\n    void walk(List<Long> ids) {{\n{lines}    }}\n}}\n\n"
        ),
        Language::CSharp => format!(
            "class Libraries{index}(AppDbContext db)\n{{\n    void Walk(List<int> ids, IDbConnection conn)\n    {{\n{lines}    }}\n}}\n\n"
        ),
        Language::Rust => {
            format!("fn libraries{index}(ids: &[i64], pool: &PgPool) {{\n{lines}}}\n\n")
        }
        _ => format!(
            "export class Libraries{index} {{\n  walk(ids: number[], pool: Pool, db: Database) {{\n{lines}  }}\n}}\n\n"
        ),
    }
}

/// A function that writes the source of one call that takes a text.
type TextCall = fn(&str) -> String;

/// Many built query texts, for D2 `no-sql-string-concatenation`: the rule reads the first argument
/// of each text call, looks for a value among the parts of the text, and reads the text before
/// each part, so the cost grows with the number of parts of a text, with the length of a chain of
/// `+` (which holds one node for each part) and with the number of calls. Each near miss is a long
/// text with no value: every part a constant, or every value straight after `FROM` or `JOIN`, or a
/// text that does not start with a statement keyword, or a long text with a value in a call that
/// is not a text call. No finding comes of it. When `flagged`, the unit also holds long texts with
/// a value at the end.
fn text_unit(language: Language, index: usize, flagged: bool) -> String {
    let families = text_families(language);
    // A call on the list that takes the text, and a call that does not.
    let (call, other): (TextCall, TextCall) = match language {
        Language::Java => (
            |text| format!("jdbc.query({text});"),
            |text| format!("logger.info({text});"),
        ),
        Language::CSharp => (
            |text| format!("conn.Query({text});"),
            |text| format!("logger.Info({text});"),
        ),
        Language::TypeScript | Language::Tsx => (
            |text| format!("pool.query({text});"),
            |text| format!("logger.info({text});"),
        ),
        Language::Rust => (
            |text| format!("sqlx::query(&{text});"),
            |text| format!("log_line(&{text});"),
        ),
    };
    let mut lines = String::new();
    for family in &families {
        for _ in 0..2 {
            for text in &family[..3] {
                writeln!(lines, "        {}", call(text)).unwrap();
            }
            writeln!(lines, "        {}", other(&family[3])).unwrap();
        }
        if flagged {
            writeln!(lines, "        {}", call(&family[3])).unwrap();
        }
    }
    match language {
        Language::Java => format!(
            "class Texts{index} {{\n    private final JdbcTemplate jdbc;\n    void run(String id, String t, String u, String a, String z) {{\n{lines}    }}\n}}\n\n"
        ),
        Language::CSharp => format!(
            "class Texts{index}\n{{\n    void Run(IDbConnection conn, string id, string t, string u, string a, string z)\n    {{\n{lines}    }}\n}}\n\n"
        ),
        Language::Rust => format!(
            "fn texts{index}(pool: &PgPool, id: i64, t: &str, u: &str, a: &str) {{\n{lines}}}\n\n"
        ),
        _ => format!(
            "export function texts{index}(pool: Pool, id: string, t: string, u: string, a: string, z: string) {{\n{lines}}}\n\n"
        ),
    }
}

/// The size of the value class of [`value_unit`]: the fields, and as many setters.
const VALUE_MEMBERS: usize = 70;

/// The comparisons of id names in the `equals` of the value class.
const VALUE_COMPARISONS: usize = 20;

/// The setters of the builder nested in the value class.
const BUILDER_MEMBERS: usize = 100;

/// One large value class, for M1 `no-public-setter-on-value-equal-class`: the rule asks, for each
/// member, whether the class that holds it has its own equality and is not an entity, so its cost
/// grows with the members times the size of the class. The class holds `VALUE_MEMBERS` fields
/// that can be written and as many setters (C#: properties with a `set`), an `equals` of
/// `VALUE_COMPARISONS` comparisons of id names and a last comparison that is not of an id name
/// (so the skip of an entity reads the whole body before it fails), and a nested builder with
/// `BUILDER_MEMBERS` setters, which has no equality and gives no finding. Only the first unit of
/// a file holds it. Rust has no pattern for the rule, so its unit is empty.
fn value_unit(language: Language, index: usize) -> String {
    if index != 0 {
        return String::new();
    }
    let mut text = String::new();
    match language {
        Language::Java => {
            text.push_str("class BigValue {\n");
            for member in 0..VALUE_MEMBERS {
                writeln!(text, "    public int field{member};").unwrap();
                write!(
                    text,
                    "    public void setField{member}(int value) {{\n        this.field{member} = value;\n    }}\n\n"
                )
                .unwrap();
            }
            text.push_str("    @Override\n    public boolean equals(Object other) {\n        BigValue that = (BigValue) other;\n");
            for member in 0..VALUE_COMPARISONS {
                writeln!(
                    text,
                    "        if (id{member} != that.id{member}) return false;"
                )
                .unwrap();
            }
            text.push_str(
                "        return amount == that.amount;\n    }\n\n    static class Builder {\n",
            );
            for member in 0..BUILDER_MEMBERS {
                write!(
                    text,
                    "        public void setPart{member}(int value) {{\n            this.part{member} = value;\n        }}\n\n"
                )
                .unwrap();
            }
            text.push_str("    }\n}\n\n");
        }
        Language::TypeScript | Language::Tsx => {
            text.push_str("export class BigValue {\n");
            for member in 0..VALUE_MEMBERS {
                writeln!(text, "  field{member}: number = 0;").unwrap();
                write!(
                    text,
                    "  setField{member}(value: number): void {{\n    this.field{member} = value;\n  }}\n\n"
                )
                .unwrap();
            }
            text.push_str("  equals(other: BigValue): boolean {\n");
            for member in 0..VALUE_COMPARISONS {
                writeln!(
                    text,
                    "    if (this.id{member} !== other.id{member}) return false;"
                )
                .unwrap();
            }
            text.push_str("    return this.amount === other.amount;\n  }\n\n  builder() {\n    class Builder {\n");
            for member in 0..BUILDER_MEMBERS {
                write!(
                    text,
                    "      setPart{member}(value: number): void {{\n        this.part{member} = value;\n      }}\n\n"
                )
                .unwrap();
            }
            text.push_str("    }\n    return Builder;\n  }\n}\n\n");
        }
        Language::CSharp => {
            text.push_str("public class BigValue\n{\n");
            for member in 0..VALUE_MEMBERS {
                writeln!(text, "    public int Field{member};").unwrap();
                write!(text, "    public int Prop{member} {{ get; set; }}\n\n").unwrap();
            }
            text.push_str("    public override bool Equals(object other)\n    {\n        var that = (BigValue)other;\n");
            for member in 0..VALUE_COMPARISONS {
                writeln!(
                    text,
                    "        if (Id{member} != that.Id{member}) return false;"
                )
                .unwrap();
            }
            text.push_str(
                "        return Amount == that.Amount;\n    }\n\n    public class Builder\n    {\n",
            );
            for member in 0..BUILDER_MEMBERS {
                write!(text, "        public int Part{member} {{ get; set; }}\n\n").unwrap();
            }
            text.push_str("    }\n}\n\n");
        }
        Language::Rust => {}
    }
    text
}

/// Many `catch` blocks and error handlers with response calls, for H1 `no-stack-trace-in-response`.
/// The rule matches a stack form, then walks up the tree to a response call, and from there up to
/// the scope that catches the name, so the cost grows with the depth of the code around a stack
/// form. Each near miss puts a stack form, or a response call with a long list of arguments, where
/// the walk goes all the way up and finds nothing: the stack form of a name that no `catch` binds
/// under 25 levels of blocks, a stack form in a log call, a stack form in a response outside every
/// `catch`, and a response with 40 pairs of arguments and a message. No finding comes of it. When
/// `flagged`, the unit also holds a response whose 40 pairs are followed by a stack form, and the
/// same under 25 levels of blocks.
fn leak_unit(language: Language, index: usize, flagged: bool) -> String {
    let depth = 25;
    let (open, close) = leak_blocks(language);
    let nested = |body: &str| -> String {
        let mut text = String::new();
        for level in 0..depth {
            text.push_str(&open.replace("@K@", &level.to_string()));
        }
        text.push_str(body);
        for _ in 0..depth {
            text.push_str(close);
        }
        text
    };
    let mut body = String::new();
    for miss in leak_near_misses(language) {
        body.push_str(miss);
        body.push_str(&nested(miss));
    }
    if flagged {
        let (flat, deep) = leak_flagged(language);
        body.push_str(flat);
        body.push_str(&nested(deep));
    }
    let body = body.replace("@ENTRIES@", &leak_entries(language));
    let indented = body.lines().fold(String::new(), |mut text, line| {
        writeln!(text, "        {line}").unwrap();
        text
    });
    match language {
        Language::Java => {
            format!(
                "class Leaks{index} {{\n    Object run(int id) {{\n{indented}        return null;\n    }}\n}}\n\n"
            )
        }
        Language::CSharp => {
            format!(
                "class Leaks{index}\n{{\n    IActionResult Run(int id)\n    {{\n{indented}        return null;\n    }}\n}}\n\n"
            )
        }
        Language::Rust => {
            format!("fn leaks{index}(id: u32) -> Response {{\n{indented}    todo!()\n}}\n\n")
        }
        _ => format!("export function leaks{index}(id: number, res: any) {{\n{indented}}}\n\n"),
    }
}

/// The 40 pairs of arguments that make a response long, in the syntax of the language.
fn leak_entries(language: Language) -> String {
    (0..40)
        .map(|number| match language {
            Language::Java => format!("\"k{number}\", id, "),
            Language::CSharp => format!("k{number} = id, "),
            Language::Rust => format!("\"k{number}\": id, "),
            Language::TypeScript | Language::Tsx => format!("k{number}: id, "),
        })
        .collect()
}

/// The start and the end of one block of [`leak_unit`], which the unit repeats 25 times.
fn leak_blocks(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::Java | Language::TypeScript | Language::Tsx => ("if (id > @K@) {\n", "}\n"),
        Language::CSharp => ("if (id > @K@)\n{\n", "}\n"),
        Language::Rust => ("if id > @K@ {\n", "}\n"),
    }
}

/// A response with a stack form in a `catch` or an error place, at the top of the unit and as the
/// body that goes under the deep blocks. Both are findings.
fn leak_flagged(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::Java => (
            "try {\n    work();\n} catch (RuntimeException e) {\n    return ResponseEntity.status(500).body(Map.of(@ENTRIES@\"stack\", e.getStackTrace()));\n}\n",
            "try {\n    work();\n} catch (RuntimeException e) {\n    return ResponseEntity.status(500).body(ExceptionUtils.getStackTrace(e));\n}\n",
        ),
        Language::CSharp => (
            "try\n{\n    Work();\n}\ncatch (InvalidOperationException e)\n{\n    return Ok(new { @ENTRIES@stack = e.StackTrace });\n}\n",
            "try\n{\n    Work();\n}\ncatch (InvalidOperationException e)\n{\n    return Problem(e.ToString());\n}\n",
        ),
        Language::Rust => (
            "match work() {\n    Ok(v) => v.into_response(),\n    Err(e) => Json(json!({ @ENTRIES@\"stack\": format!(\"{e:?}\") })).into_response(),\n}\n",
            "match work() {\n    Ok(v) => v.into_response(),\n    Err(e) => (StatusCode::BAD_REQUEST, format!(\"{e:?}\")).into_response(),\n}\n",
        ),
        Language::TypeScript | Language::Tsx => (
            "try {\n  work();\n} catch (e) {\n  res.status(500).json({ @ENTRIES@stack: (e as Error).stack });\n}\n",
            "try {\n  work();\n} catch (e) {\n  res.status(500).send((e as Error).stack);\n}\n",
        ),
    }
}

/// The near misses of [`leak_unit`]: a long response with a message, a stack form in a log call,
/// a stack form of a name that no `catch` binds, and a stack form outside every `catch`.
fn leak_near_misses(language: Language) -> [&'static str; 4] {
    match language {
        Language::Java => [
            "try {\n    work();\n} catch (RuntimeException e) {\n    return ResponseEntity.status(500).body(Map.of(@ENTRIES@\"message\", e.getMessage()));\n}\n",
            "try {\n    work();\n} catch (RuntimeException e) {\n    log.error(ExceptionUtils.getStackTrace(e));\n}\n",
            "try {\n    work();\n} catch (RuntimeException e) {\n    return ResponseEntity.status(500).body(other.getStackTrace());\n}\n",
            "return ResponseEntity.ok(other.getStackTrace());\n",
        ],
        Language::CSharp => [
            "try\n{\n    Work();\n}\ncatch (InvalidOperationException e)\n{\n    return Ok(new { @ENTRIES@message = e.Message });\n}\n",
            "try\n{\n    Work();\n}\ncatch (InvalidOperationException e)\n{\n    logger.LogError(e.ToString());\n}\n",
            "try\n{\n    Work();\n}\ncatch (InvalidOperationException e)\n{\n    return Problem(other.ToString());\n}\n",
            "return Problem(other.StackTrace);\n",
        ],
        Language::Rust => [
            "match work() {\n    Ok(v) => Json(json!({ @ENTRIES@\"ok\": 1 })).into_response(),\n    Err(e) => (StatusCode::BAD_REQUEST, format!(\"{e}\")).into_response(),\n}\n",
            "match work() {\n    Ok(v) => v.into_response(),\n    Err(e) => {\n        log::error!(\"{e:?}\");\n        StatusCode::BAD_REQUEST.into_response()\n    }\n}\n",
            "match work() {\n    Ok(v) => Json(format!(\"{v:?}\")).into_response(),\n    Err(_) => StatusCode::BAD_REQUEST.into_response(),\n}\n",
            "log::info!(\"{id:?}\");\n",
        ],
        Language::TypeScript | Language::Tsx => [
            "try {\n  work();\n} catch (e) {\n  res.status(500).json({ @ENTRIES@message: (e as Error).message });\n}\n",
            "try {\n  work();\n} catch (e) {\n  logger.error((e as Error).stack);\n}\n",
            "try {\n  work();\n} catch (e) {\n  res.status(500).send((other as Error).stack);\n}\n",
            "res.send(other.stack);\n",
        ],
    }
}

/// Many string literals with the marks of a Cypher path, for D3 `no-unbounded-variable-length-path`:
/// the rule runs one pattern on the text of every string literal, so the cost grows with the
/// number of literals and with the length of each one. Each near miss is a long literal that holds
/// many relationship patterns with a bound, many `)-[` starts that never reach a `*`, many
/// brackets with a long run of types and no star, a long run of white space and dashes after a
/// `)`, a long run of stars with no `]`, or a `shortestPath(` call before many unbounded paths;
/// and many short literals. No finding comes of it. When `flagged`, the unit also holds long
/// literals that have an unbounded path at the end, after the long runs.
fn path_unit(language: Language, index: usize, flagged: bool) -> String {
    let long = 60;
    // The star is joined to the text at run time, so no literal of this file holds a whole path
    // (docs/design/data-access.md, "How we'll know it works", test 9).
    let star = "*";
    let bounded = "MATCH (a)-[:KNOWS*1..5]->(b) UNION ".repeat(long);
    let one_step = "MATCH (a)-[:KNOWS]->(b) UNION ".repeat(long);
    let starts = "(a)-[".repeat(long);
    let types = format!("MATCH (a)-[:{}]->(b)", "KNOWS|".repeat(long));
    let space = format!("MATCH (a){}[", " - ".repeat(long));
    let runs = format!("MATCH (a)-[{}", "*".repeat(long));
    let paths = format!("(c)-[{star}]->(d) ").repeat(long);
    let stops = format!("MATCH p = shortestPath((a)-[:KNOWS*]->(b)) {paths}");
    let at_end = |run: &str| format!("{run}MATCH (a)-[:KNOWS{star}]->(b)");
    let mut texts = vec![
        bounded.clone(),
        one_step.clone(),
        starts.clone(),
        types.clone(),
        space.clone(),
        runs.clone(),
        stops,
    ];
    texts.extend((0..20).map(|number| format!("MATCH (n{number})-[:R*1..3]->(m) RETURN m")));
    if flagged {
        texts.extend([
            at_end(&bounded),
            at_end(&one_step),
            at_end(&starts),
            at_end(&types),
        ]);
    }
    let lines: String = texts
        .iter()
        .enumerate()
        .map(|(number, text)| match language {
            Language::Java => format!("        String q{number} = \"{text}\";\n"),
            Language::CSharp => format!("        var q{number} = \"{text}\";\n"),
            Language::Rust => format!("    let q{number} = \"{text}\";\n"),
            _ => format!("  const q{number} = \"{text}\";\n"),
        })
        .collect();
    match language {
        Language::Java => {
            format!("class Paths{index} {{\n    void run() {{\n{lines}    }}\n}}\n\n")
        }
        Language::CSharp => {
            format!("class Paths{index}\n{{\n    void Run()\n    {{\n{lines}    }}\n}}\n\n")
        }
        Language::Rust => format!("fn paths{index}() {{\n{lines}}}\n\n"),
        _ => format!("export function paths{index}() {{\n{lines}}}\n\n"),
    }
}

/// The long texts of [`text_unit`] in each form of built text that the language has. Each family
/// holds four texts, as source: every part a constant, every value after `FROM` or `JOIN`, no
/// statement keyword at the start, and a value at the end.
fn text_families(language: Language) -> Vec<[String; 4]> {
    let long = 40;
    let pairs = 20;
    let plus = |value: &str| -> [String; 4] {
        [
            format!("\"SELECT 1\"{}", " + \" AND c = \" + MAX_ROWS".repeat(long)),
            format!(
                "\"SELECT * FROM \"{} + u",
                " + t + \" JOIN \"".repeat(pairs)
            ),
            format!("\"Hello \"{} + z", " + a + \" and \"".repeat(long)),
            format!(
                "\"SELECT 1\"{} + {value}",
                " + \" AND c = \" + MAX_ROWS".repeat(long)
            ),
        ]
    };
    match language {
        Language::Java => vec![plus("id")],
        Language::CSharp => vec![
            plus("id"),
            [
                format!("$\"SELECT 1{}\"", "{MAX_ROWS}".repeat(long)),
                format!(
                    "$\"SELECT * FROM {{t}}{} {{u}}\"",
                    " JOIN {t}".repeat(pairs)
                ),
                format!("$\"Hello {}\"", "{a} and ".repeat(long)),
                format!("$\"SELECT 1{}{{id}}\"", "{MAX_ROWS}".repeat(long)),
            ],
        ],
        Language::TypeScript | Language::Tsx => vec![
            plus("id"),
            [
                format!("`SELECT 1{}`", "${MAX_ROWS}".repeat(long)),
                format!(
                    "`SELECT * FROM ${{t}}{} ${{u}}`",
                    " JOIN ${t}".repeat(pairs)
                ),
                format!("`Hello {}`", "${a} and ".repeat(long)),
                format!("`SELECT 1{}${{id}}`", "${MAX_ROWS}".repeat(long)),
            ],
        ],
        Language::Rust => vec![[
            format!(
                "format!(\"SELECT 1{}\"{})",
                "{}".repeat(long),
                ", MAX_ROWS".repeat(long)
            ),
            format!(
                "format!(\"SELECT * FROM {{}}{} {{}}\"{}, u)",
                " JOIN {}".repeat(pairs),
                ", t".repeat(pairs + 1)
            ),
            format!(
                "format!(\"Hello {}\"{})",
                "{} and ".repeat(long),
                ", a".repeat(long)
            ),
            format!(
                "format!(\"SELECT 1{}{{}}\"{}, id)",
                "{}".repeat(long),
                ", MAX_ROWS".repeat(long)
            ),
        ]],
    }
}

/// Many assertions, for C18 `no-assertion-side-effects`: the rule looks for an assignment or an
/// update below each assertion, so the cost grows with the number of assertions and with the size
/// of each one. Each near miss is an assertion with a long chain of comparisons, or deep brackets
/// around a sum, or a lambda that does work at the end of a chain of lambdas, or the same words in
/// a call that is not an assertion (a library call in Java, `Trace.Assert` in C#). No finding comes
/// of it. When `flagged`, the unit also holds assertions with a side effect after the long chain,
/// after the deep brackets and beside a lambda. Java and C# have a unit, the languages of the rule.
fn assertion_unit(language: Language, index: usize, flagged: bool) -> String {
    let csharp = matches!(language, Language::CSharp);
    // The assertion of Java is a statement, and the one of C# is a call.
    let assert = |condition: &str| {
        if csharp {
            format!("Debug.Assert({condition});")
        } else {
            format!("assert {condition};")
        }
    };
    let chain = (0..30)
        .map(|link| format!("x != y{link}"))
        .collect::<Vec<_>>()
        .join(" && ");
    let brackets = format!("{}x + 1{} > 0", "(".repeat(40), ")".repeat(40));
    // A chain of lambdas, each inside the one before, with the work in the last.
    let lambdas = if csharp {
        format!("{}n++{} > 0", "Run(() => ".repeat(8), ")".repeat(8))
    } else {
        format!("{}n++{} > 0", "run(() -> ".repeat(8), ")".repeat(8))
    };
    let library = if csharp {
        "Trace.Assert(x++ > 0);"
    } else {
        "assertTrue(x++ > 0);"
    };
    let mut lines = String::new();
    for _ in 0..20 {
        for condition in [&chain, &brackets, &lambdas] {
            writeln!(lines, "        {}", assert(condition)).unwrap();
        }
        writeln!(lines, "        {library}").unwrap();
    }
    if flagged {
        for _ in 0..10 {
            writeln!(lines, "        {}", assert(&format!("{chain} && n++ > 0"))).unwrap();
            writeln!(
                lines,
                "        {}",
                assert(&format!("{brackets} && ++n > 0"))
            )
            .unwrap();
            writeln!(
                lines,
                "        {}",
                assert(&format!("{lambdas} && (n = 1) > 0"))
            )
            .unwrap();
        }
    }
    if csharp {
        format!(
            "class Assertions{index}\n{{\n    void Run(int x, int n)\n    {{\n{lines}    }}\n}}\n\n"
        )
    } else {
        format!("class Assertions{index} {{\n    void run(int x, int n) {{\n{lines}    }}\n}}\n\n")
    }
}

/// A method that returns a collection, with many nested blocks and lambdas, for C16
/// `no-return-null-collection`. Each lambda holds a `return` of `null` and the innermost block
/// returns an empty collection, so no return is a finding: a lambda has no declared type. The
/// search up from the `return` of a lambda stops at the lambda, and the search from the innermost
/// `return` passes through every level.
fn deep_returns(language: Language, index: usize) -> String {
    let (head, block_open, lambda_open, lambda_close, leaf, tail) = match language {
        Language::Rust => return String::new(),
        Language::Java => (
            format!("class Deep{index} {{\n    List<String> run(int mode) {{\n"),
            "if (mode > {d}) {\n",
            "Supplier<String> f{d} = () -> {\n",
            "};\n",
            "return List.of();\n",
            "    }\n}\n\n",
        ),
        Language::CSharp => (
            format!("class Deep{index}\n{{\n    List<int> Run(int mode)\n    {{\n"),
            "if (mode > {d}) {\n",
            "Func<string> f{d} = () => {\n",
            "};\n",
            "return new List<int>();\n",
            "    }\n}\n\n",
        ),
        Language::TypeScript | Language::Tsx => (
            format!("export function deep{index}(mode: number): string[] {{\n"),
            "if (mode > {d}) {\n",
            "const f{d} = () => {\n",
            "};\n",
            "return [];\n",
            "}\n\n",
        ),
    };
    let mut text = head;
    let mut closers = Vec::new();
    for level in 0..40 {
        if level % 2 == 0 {
            text.push_str(&block_open.replace("{d}", &level.to_string()));
            closers.push("}\n");
        } else {
            text.push_str(&lambda_open.replace("{d}", &level.to_string()));
            text.push_str("return null;\n");
            closers.push(lambda_close);
        }
    }
    text.push_str(leaf);
    for closer in closers.iter().rev() {
        text.push_str(closer);
    }
    text.push_str(leaf);
    text.push_str(tail);
    text
}

/// Object and array literals, for C13 `no-object-literal-assertion`. The near misses are literals
/// that nothing asserts (a call argument, a nested literal, a property value, a variable with a
/// type annotation, `satisfies`), literals that `as const` or `as unknown` covers, and an empty
/// array, each many times, and a long array literal of many elements that is a near miss or is
/// asserted, so the check of the first element runs on long lists. The literals sit in deep
/// parentheses too, so the search up from a literal runs through many levels. When `flagged`, the
/// unit also holds literals that `as` asserts: objects, arrays, parenthesized literals and, in a
/// TypeScript file, the angle-bracket form.
fn typescript_literal_unit(index: usize, flagged: bool, jsx: bool) -> String {
    let long_list = (0..300)
        .map(|element| format!("{{ id: {element}, tag: \"t{element}\" }}"))
        .collect::<Vec<_>>()
        .join(", ");
    let mut text = format!("export const rows{index}: Row[] = [{long_list}];\n\n");
    write!(
        text,
        "export const frozen{index} = [{long_list}] as const;\n\nexport const hidden{index} = [{long_list}] as unknown;\n\nexport const sealed{index} = ((((({{ id: 1 }})))) as const;\n\n"
    )
    .unwrap();
    for member in 0..60 {
        write!(
            text,
            "export const order{index}x{member} = {{ id: {member}, lines: [{{ sku: \"a\" }}, {{ sku: \"b\" }}], meta: {{ deep: {{ deeper: [1, 2, 3] }} }} }};\n\nexport const typed{index}x{member}: Order = {{ id: {member}, lines: [] }};\n\nexport const checked{index}x{member} = {{ id: {member} }} satisfies Order;\n\nexport const modes{index}x{member} = {{ fast: {member}, slow: [1, 2] }} as const;\n\nexport const none{index}x{member} = [] as string[];\n\nexport const sent{index}x{member} = send({{ id: {member} }}, [1, 2, {member}]) as Order;\n\n"
        )
        .unwrap();
    }
    if flagged {
        write!(
            text,
            "export const bigList{index} = [{long_list}] as Row[];\n\nexport const wrapped{index} = ((((({{ id: 1 }})))) as Order;\n\n"
        )
        .unwrap();
        for member in 0..20 {
            write!(
                text,
                "export const flagged{index}x{member} = {{ id: {member}, lines: [{{ sku: \"a\" }}] }} as Order;\n\nexport const list{index}x{member} = [1, 2, {member}] as Item[];\n\nexport const empty{index}x{member} = {{}} as Order;\n\nexport const twice{index}x{member} = ({{ id: {member} }}) as Order;\n\n"
            )
            .unwrap();
            if !jsx {
                write!(
                    text,
                    "export const angle{index}x{member} = <Order>{{ id: {member} }};\n\n"
                )
                .unwrap();
            }
        }
    }
    text
}

/// A TypeScript class and many functions with written return types, for C12 `no-any-return-type`.
/// The return type of each one is a near miss: `unknown`, `Promise<unknown>`, `any[]`,
/// `Promise<any[]>`, `Record<string, any>`, or a function type that returns `any`, and a parameter
/// or a property of type `any` sits beside it. Each function has a name, so the rule tests the
/// return type of the function for many names. When `flagged`, the unit also holds functions,
/// methods, signatures and arrow functions that return `any` or `Promise<any>`.
fn typescript_return_type_unit(index: usize, flagged: bool) -> String {
    let mut text = format!("export class Reader{index} {{\n  payload: any = null;\n\n");
    for member in 0..30 {
        write!(
            text,
            "  read{member}(key: any, tags: any[]): unknown {{\n    return key;\n  }}\n\n  async load{member}(): Promise<unknown> {{\n    return [];\n  }}\n\n  rows{member}(): Record<string, any> {{\n    return {{}};\n  }}\n\n  later{member}(): () => any {{\n    return () => 1;\n  }}\n\n"
        )
        .unwrap();
    }
    text.push_str("}\n\n");
    for member in 0..30 {
        write!(
            text,
            "export function list{index}x{member}(input: any): any[] {{\n  return [input];\n}}\n\nexport const arrow{index}x{member} = async (input: any): Promise<any[]> => [input];\n\nexport type Handler{index}x{member} = (event: any) => any;\n\n"
        )
        .unwrap();
    }
    if flagged {
        writeln!(text, "export abstract class Source{index} {{").unwrap();
        for member in 0..20 {
            write!(
                text,
                "  next{member}(key: string): any {{\n    return key;\n  }}\n\n  abstract more{member}(): Promise<any>;\n\n"
            )
            .unwrap();
        }
        text.push_str("}\n\n");
        for member in 0..20 {
            write!(
                text,
                "export function parse{index}x{member}(text: string): any {{\n  return JSON.parse(text);\n}}\n\nexport const load{index}x{member} = async (id: string): Promise<any> => fetch(id);\n\nexport interface Port{index}x{member} {{\n  read(): any;\n}}\n\n"
            )
            .unwrap();
        }
    }
    text
}

/// A TypeScript interface and a `declare global` block with many typed members, for C11
/// `no-object-wrapper-types`. The type of each member is a near miss: a lowercase primitive type,
/// a type with a wrapper name as a part, a qualified name, a type argument or a union. Each member
/// of the `declare global` block sits under a declaration named like a wrapper, and a call of a
/// wrapper function is a value, so the search for the name of a declaration runs for many type
/// names. When `flagged`, the unit also holds an interface with members that use a wrapper name.
fn typescript_wrapper_unit(index: usize, flagged: bool) -> String {
    let mut text = format!("export interface Fields{index} {{\n");
    for member in 0..40 {
        writeln!(
            text,
            "  field{member}: string | StringLike | Array<number> | glyphs.Symbol | Map<string, BooleanFlags>;\n  read{member}(count: number, label: bigint): Promise<symbol | NumberRange>;"
        )
        .unwrap();
    }
    text.push_str("}\n\ndeclare global {\n  interface String {\n");
    for member in 0..20 {
        writeln!(text, "    extra{member}(count: number): string;").unwrap();
    }
    write!(
        text,
        "  }}\n}}\n\nexport const converted{index} = [String(1), Number(\"2\"), Boolean(0), BigInt(3), Symbol(\"four\")];\n\n"
    )
    .unwrap();
    if flagged {
        writeln!(text, "export interface Boxed{index} {{").unwrap();
        for member in 0..10 {
            writeln!(
                text,
                "  text{member}: String;\n  size{member}?: Array<Number> | null;\n  read{member}(flag: Boolean): Promise<BigInt>;\n  tag{member}: Symbol[];"
            )
            .unwrap();
        }
        text.push_str("}\n\n");
    }
    text
}

/// A C# class with many `async` methods, for C7 `no-async-void`. The `async void` methods have
/// parameter lists of up to ten parameters, so the check of the event-handler shape counts them.
/// The near misses are `async Task` methods, event handlers, an override and local functions. When
/// `flagged`, the class also holds `async void` methods that are not event handlers.
fn csharp_async_unit(index: usize, flagged: bool) -> String {
    let mut text = format!("class Async{index}\n{{\n");
    for member in 0..30 {
        let parameters = (0..member % 10)
            .map(|parameter| format!("int p{parameter}"))
            .collect::<Vec<_>>()
            .join(", ");
        write!(
            text,
            "    async Task Task{member}({parameters})\n    {{\n        await Step{member}();\n        async void Local{member}(object sender, EventArgs e)\n        {{\n            await Step{member}();\n        }}\n    }}\n\n    async void OnEvent{member}(object sender, EventArgs e)\n    {{\n        await Step{member}();\n    }}\n\n    override async void Over{member}()\n    {{\n        await Step{member}();\n    }}\n\n"
        )
        .unwrap();
    }
    if flagged {
        for member in 0..10 {
            let parameters = (0..member)
                .map(|parameter| format!("int p{parameter}"))
                .collect::<Vec<_>>()
                .join(", ");
            write!(
                text,
                "    async void Flagged{member}({parameters})\n    {{\n        await Step{member}();\n        async void Local({parameters})\n        {{\n            await Step{member}();\n        }}\n    }}\n\n"
            )
            .unwrap();
        }
    }
    text.push_str("}\n\n");
    text
}

/// A C# class with many `lock` statements, for C8 `no-lock-on-public-object`. The near misses are
/// locks on fields, on `this.gate` and on a call, with a body of many statements and locks inside
/// locks. When `flagged`, the class also holds locks on `this`, on a `typeof` expression and on
/// string literals, each around a long body.
fn csharp_lock_unit(index: usize, flagged: bool) -> String {
    let body = "            Touch(count);\n".repeat(20);
    let mut text = format!(
        "class Locks{index}\n{{\n    private readonly object gate = new object();\n    private int count;\n\n"
    );
    for member in 0..30 {
        write!(
            text,
            "    void Safe{member}()\n    {{\n        lock (gate)\n        {{\n            lock (this.gate)\n            {{\n{body}            }}\n            lock (GateFor({member}))\n            {{\n                Log(this);\n            }}\n        }}\n    }}\n\n"
        )
        .unwrap();
    }
    if flagged {
        for member in 0..10 {
            write!(
                text,
                "    void Flagged{member}()\n    {{\n        lock (this)\n        {{\n{body}        }}\n        lock (typeof(Locks{index}))\n        {{\n{body}        }}\n        lock (\"name{member}\")\n        {{\n{body}        }}\n    }}\n\n"
            )
            .unwrap();
        }
    }
    text.push_str("}\n\n");
    text
}

/// A C# class with many `catch` clauses, for C9 `no-throw-ex`. The near misses are a bare `throw;`,
/// a `throw` of another name, a `throw` of a new exception, and a `throw` of the caught name in a
/// lambda, each deep inside nested blocks and `catch` clauses of other names, so the search for the
/// `catch` that holds the name climbs far. When `flagged`, the class also holds a `throw` of the
/// name of the `catch`, and a `throw` of the name of an outer `catch`, in the same nesting.
fn csharp_throw_unit(index: usize, flagged: bool) -> String {
    let body = "                Touch(count);\n".repeat(20);
    let mut text = format!("class Throws{index}\n{{\n    private int count;\n\n");
    for member in 0..30 {
        write!(
            text,
            "    void Safe{member}(Exception other)\n    {{\n        try\n        {{\n            Run({member});\n        }}\n        catch (IOException outer)\n        {{\n            if (count > {member})\n            {{\n                try\n                {{\n{body}                }}\n                catch (TimeoutException inner)\n                {{\n                    Action later = () => throw outer;\n                    throw other;\n                }}\n                throw;\n            }}\n            throw new StoreException(\"failed\", outer);\n        }}\n    }}\n\n"
        )
        .unwrap();
    }
    if flagged {
        for member in 0..10 {
            write!(
                text,
                "    void Flagged{member}()\n    {{\n        try\n        {{\n            Run({member});\n        }}\n        catch (IOException outer)\n        {{\n            if (count > {member})\n            {{\n                try\n                {{\n{body}                }}\n                catch (TimeoutException inner)\n                {{\n                    throw outer;\n                }}\n                throw outer;\n            }}\n        }}\n    }}\n\n"
            )
            .unwrap();
        }
    }
    text.push_str("}\n\n");
    text
}

/// A C# class with many `Dispose` methods, for C10 `no-throw-in-dispose-or-finalizer`. The near
/// misses are a `throw` deep inside nested blocks and the `try` blocks of `try` statements that
/// have a `catch`, a `throw` in a lambda and in a local function, and a `throw` in members with a
/// parameter that is not a single `bool`, so the search for the member and the climb to the `try`
/// block run far. When `flagged`, the class also holds a `throw` in the `catch` and in the
/// `finally` of a `try`, at the same depth, in `Dispose()`, `DisposeAsync()` and a finalizer.
fn csharp_dispose_unit(index: usize, flagged: bool) -> String {
    let body = "                        Touch(count);\n".repeat(20);
    let mut text = format!("class Disposers{index}\n{{\n    private int count;\n\n");
    for member in 0..30 {
        write!(
            text,
            "    void Dispose(bool disposing)\n    {{\n        try\n        {{\n            if (count > {member})\n            {{\n                try\n                {{\n{body}                    throw new IOException(\"flush {member}\");\n                }}\n                finally\n                {{\n                    Close({member});\n                }}\n            }}\n        }}\n        catch (IOException e)\n        {{\n            Action later = () => throw e;\n            void Fail() {{ throw e; }}\n            Record(later, Fail);\n        }}\n    }}\n\n    void Dispose(int how{member})\n    {{\n        if (count > {member})\n        {{\n            throw new NotSupportedException();\n        }}\n    }}\n\n"
        )
        .unwrap();
    }
    write!(
        text,
        "    ~Disposers{index}()\n    {{\n        try\n        {{\n            throw new IOException(\"release\");\n        }}\n        catch (IOException)\n        {{\n            Record(null);\n        }}\n    }}\n\n"
    )
    .unwrap();
    if flagged {
        for member in 0..10 {
            write!(
                text,
                "    void Dispose()\n    {{\n        try\n        {{\n            if (count > {member})\n            {{\n                try\n                {{\n{body}                }}\n                catch (IOException)\n                {{\n                    throw;\n                }}\n            }}\n        }}\n        finally\n        {{\n            throw new InvalidOperationException(\"closing\");\n        }}\n    }}\n\n    ValueTask DisposeAsync()\n    {{\n        throw new NotSupportedException();\n    }}\n\n"
            )
            .unwrap();
        }
        text.push_str(
            "    ~Disposers()\n    {\n        throw new NotSupportedException();\n    }\n\n",
        );
    }
    text.push_str("}\n\n");
    text
}

fn csharp_unit(index: usize, flagged: bool) -> String {
    let mut text = csharp_async_unit(index, flagged);
    text.push_str(&csharp_lock_unit(index, flagged));
    text.push_str(&csharp_throw_unit(index, flagged));
    text.push_str(&csharp_dispose_unit(index, flagged));
    text.push_str(&secret_unit(Language::CSharp, index, flagged));
    text.push_str(&null_collection_unit(Language::CSharp, index, flagged));
    text.push_str(&float_unit(Language::CSharp, index, flagged));
    text.push_str(&assertion_unit(Language::CSharp, index, flagged));
    text.push_str(&repository_unit(Language::CSharp, index, flagged));
    text.push_str(&library_read_unit(Language::CSharp, index, flagged));
    text.push_str(&text_unit(Language::CSharp, index, flagged));
    text.push_str(&path_unit(Language::CSharp, index, flagged));
    text.push_str(&leak_unit(Language::CSharp, index, flagged));
    text.push_str(&value_unit(Language::CSharp, index));
    text.push_str(&parameter_unit(Language::CSharp, index, flagged));
    text.push_str(&nesting_unit(Language::CSharp, index, flagged));
    write!(
        text,
        "class Step{index}\n{{\n    string Run(string path)\n    {{\n        var value = Compute({index});\n        Render(value, path);\n        Log(\"step {index}\");\n        try\n        {{\n            File.Delete(path);\n        }}\n        catch (IOException e)\n        {{\n            Handle(e);\n        }}\n        for (var attempt = 0; attempt < 3; attempt++)\n        {{\n            Retry(attempt);\n        }}\n        return value;\n    }}\n}}\n\n"
    )
    .unwrap();
    if flagged {
        write!(
            text,
            "class Flagged{index}\n{{\n    void Run(string path)\n    {{\n        Thread.Sleep(10);\n        try\n        {{\n            File.Delete(path);\n        }}\n        catch (IOException)\n        {{\n        }}\n        try\n        {{\n            File.Delete(path);\n        }}\n        catch (Exception)\n        {{\n            Fallback();\n        }}\n        while (true)\n        {{\n            Poll();\n        }}\n    }}\n\n    public void Save(bool overwrite)\n    {{\n        if (overwrite)\n        {{\n            WriteOver();\n        }}\n        else\n        {{\n            WriteNew();\n        }}\n    }}\n}}\n\n"
        )
        .unwrap();
    }
    text
}

/// The methods of the interface of [`parameter_unit`].
const PARAMETER_METHODS: usize = 60;

/// Signatures with long parameter lists, for X1 `no-long-parameter-list`: the rule reads the list
/// of each declaration, and in TypeScript it keeps the name of each method of an interface to
/// count its overloads once, so the cost grows with the number of declarations and of their
/// parameters. The near misses are an interface (a trait in Rust) of many methods with seven
/// parameters each, in overloads of six names. When `flagged`, the unit also holds a function
/// with twelve parameters, with a lambda of eight in a variable.
fn parameter_unit(language: Language, index: usize, flagged: bool) -> String {
    let list = |count: usize| -> String {
        (0..count)
            .map(|number| match language {
                Language::Rust => format!("p{number}: u32"),
                Language::Java | Language::CSharp => format!("int p{number}"),
                Language::TypeScript | Language::Tsx => format!("p{number}: number"),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (seven, twelve) = (list(7), list(12));
    let bare = "a, b, c, d, e, f, g, h";
    let (open, close) = match language {
        Language::Rust => (format!("trait Params{index} {{\n"), "}\n\n"),
        Language::Java | Language::TypeScript | Language::Tsx => {
            (format!("interface Params{index} {{\n"), "}\n\n")
        }
        Language::CSharp => (format!("interface IParams{index}\n{{\n"), "}\n\n"),
    };
    let mut text = open;
    for member in 0..PARAMETER_METHODS {
        let name = member % 6;
        let method = match language {
            Language::Rust => format!("    fn m{name}(&self, {seven});\n"),
            Language::Java => format!("    void m{name}({seven});\n"),
            Language::TypeScript | Language::Tsx => format!("  m{name}({seven}): void;\n"),
            Language::CSharp => format!("    void M{name}({seven});\n"),
        };
        text.push_str(&method);
    }
    text.push_str(close);
    if flagged {
        let long = match language {
            Language::Rust => {
                format!("fn long_params{index}({twelve}) {{\n    let sum = |{bare}| a + h;\n}}\n\n")
            }
            Language::Java => format!(
                "class LongParams{index} {{\n    void run({twelve}) {{\n        Octa<Integer> sum = ({bare}) -> a + h;\n    }}\n}}\n\n"
            ),
            Language::TypeScript | Language::Tsx => format!(
                "export function longParams{index}({twelve}) {{\n  const sum = ({bare}) => a + h;\n}}\n\n"
            ),
            Language::CSharp => format!(
                "class LongParams{index}\n{{\n    void Run({twelve})\n    {{\n        Octa sum = ({bare}) => a + h;\n    }}\n}}\n\n"
            ),
        };
        text.push_str(&long);
    }
    text
}

/// The arms of the `else if` chain and of the `match` or `switch` of [`nesting_unit`].
const NESTING_ARMS: usize = 30;

/// The levels of the function of [`nesting_unit`] that goes past the limit of X2: more than twice
/// its default of four.
const NESTING_LEVELS: usize = 10;

/// Nested blocks, for X2 `no-deep-nesting`: the rule visits each node of the tree once, with the
/// levels that hold it, so the cost grows with the size of the tree and with its depth. The near
/// misses are an `else if` chain of many arms, which the grammars nest one inside another, a
/// `match` or `switch` of many arms that each hold an `if`, and a function whose blocks stop at
/// the limit. When `flagged`, the unit also holds a function nested ten levels deep, with a closure
/// or a lambda in its innermost block that starts the count again.
fn nesting_unit(language: Language, index: usize, flagged: bool) -> String {
    let rust = language == Language::Rust;
    // The head of an `if`, without its line end.
    let open = |condition: &str| {
        if rust {
            format!("if {condition} {{")
        } else {
            format!("if ({condition}) {{")
        }
    };

    let mut chain = String::new();
    for arm in 0..NESTING_ARMS {
        let keyword = if arm == 0 { "" } else { "} else " };
        let head = open(&format!("code == {arm}"));
        writeln!(chain, "{keyword}{head}\n    run();").unwrap();
    }
    chain += "}\n";

    let mut arms = String::new();
    for arm in 0..NESTING_ARMS {
        let head = open("flag()");
        match language {
            Language::Rust => writeln!(
                arms,
                "        {arm} => {{\n            {head}\n                run();\n            }}\n        }}"
            ),
            Language::Java | Language::CSharp | Language::TypeScript | Language::Tsx => writeln!(
                arms,
                "        case {arm}:\n            {head}\n                run();\n            }}\n            break;"
            ),
        }
        .unwrap();
    }

    let levels = |count: usize, inner: &str| {
        let mut text = String::new();
        for level in 0..count {
            writeln!(text, "{}", open(&format!("c{level}"))).unwrap();
        }
        text += inner;
        text += &"}\n".repeat(count);
        text
    };

    let mut unit = match language {
        Language::Rust => format!(
            "fn nest_chain{index}(code: u32) {{\n{chain}}}\n\nfn nest_arms{index}(code: u32) {{\n    match code {{\n{arms}        _ => {{}}\n    }}\n}}\n\nfn nest_limit{index}() {{\n{}}}\n\n",
            levels(4, "run();\n")
        ),
        Language::Java => format!(
            "class Nest{index} {{\n    void chain(int code) {{\n{chain}    }}\n\n    void arms(int code) {{\n        switch (code) {{\n{arms}            default:\n                break;\n        }}\n    }}\n\n    void limit() {{\n{}    }}\n}}\n\n",
            levels(4, "run();\n")
        ),
        Language::TypeScript | Language::Tsx => format!(
            "function nestChain{index}(code: number): void {{\n{chain}}}\n\nfunction nestArms{index}(code: number): void {{\n    switch (code) {{\n{arms}        default:\n            break;\n    }}\n}}\n\nfunction nestLimit{index}(): void {{\n{}}}\n\n",
            levels(4, "run();\n")
        ),
        Language::CSharp => format!(
            "class Nest{index}\n{{\n    void Chain(int code)\n    {{\n{chain}    }}\n\n    void Arms(int code)\n    {{\n        switch (code)\n        {{\n{arms}            default:\n                break;\n        }}\n    }}\n\n    void Limit()\n    {{\n{}    }}\n}}\n\n",
            levels(4, "run();\n")
        ),
    };
    if flagged {
        let at_the_limit = levels(4, "run();\n");
        let restart = match language {
            Language::Rust => format!("let task = || {{\n{at_the_limit}}};\n"),
            Language::Java => format!("Runnable task = () -> {{\n{at_the_limit}}};\n"),
            Language::TypeScript | Language::Tsx => {
                format!("const task = () => {{\n{at_the_limit}}};\n")
            }
            Language::CSharp => format!("Action task = () => {{\n{at_the_limit}}};\n"),
        };
        let deep = levels(NESTING_LEVELS, &restart);
        let deep_unit = match language {
            Language::Rust => format!("fn nest_deep{index}() {{\n{deep}}}\n\n"),
            Language::Java => {
                format!("class NestDeep{index} {{\n    void run() {{\n{deep}    }}\n}}\n\n")
            }
            Language::TypeScript | Language::Tsx => {
                format!("function nestDeep{index}(): void {{\n{deep}}}\n\n")
            }
            Language::CSharp => {
                format!("class NestDeep{index}\n{{\n    void Run()\n    {{\n{deep}    }}\n}}\n\n")
            }
        };
        unit += &deep_unit;
    }
    unit
}

/// The values of a secret that pass a filter of C15 `no-hardcoded-secret`, each by another filter.
const SECRET_PLACEHOLDERS: [&str; 12] = [
    "Password",
    "DB_PASSWORD",
    "${db.password}",
    "your-api-key-1",
    "https://auth.example.org/oauth/token",
    "spring.security.oauth2.client.registration.google.client-secret",
    "Enter the password again",
    "xxxxxxxx",
    "00000000-0000-0000-0000-000000000000",
    "/oauth/token",
    "Contraseña",
    "<token>",
];

/// Many names that say secret, for C15 `no-hardcoded-secret`: each literal is read by the name test
/// of its place and by the filters, so the cost grows with the number of literals and with the
/// number of places. Each near miss gives a placeholder to a secret name or a value to a name that
/// does not say secret, so no finding comes of it. When `flagged`, the unit also holds the places
/// of the rule with a value that passes every filter, and a fallback behind a long chain of `||`
/// or `??`.
fn secret_unit(language: Language, index: usize, flagged: bool) -> String {
    let declare = |name: &str, value: &str| -> String {
        match language {
            Language::Rust => format!("const {name}: &str = \"{value}\";\n"),
            Language::Java => format!("    String {name} = \"{value}\";\n"),
            Language::TypeScript | Language::Tsx => {
                format!("export const {name} = \"{value}\";\n")
            }
            Language::CSharp => format!("    string {name} = \"{value}\";\n"),
        }
    };
    let mut body = String::new();
    for member in 0..40 {
        let (secret, label, key) = match language {
            Language::Rust => (
                format!("U{index}X{member}_PASSWORD"),
                format!("U{index}X{member}_PASSWORD_LABEL"),
                format!("U{index}X{member}_API_KEY"),
            ),
            _ => (
                format!("u{index}x{member}Password"),
                format!("u{index}x{member}PasswordLabel"),
                format!("u{index}x{member}ApiKey"),
            ),
        };
        body.push_str(&declare(
            &secret,
            SECRET_PLACEHOLDERS[member % SECRET_PLACEHOLDERS.len()],
        ));
        body.push_str(&declare(&label, "aaaa1111bbbb2222"));
        body.push_str(&declare(
            &key,
            SECRET_PLACEHOLDERS[(member + 5) % SECRET_PLACEHOLDERS.len()],
        ));
    }
    // The private key form and the header form read each literal under any name: a header with no
    // key, a public key, a short credential and a credential with a word that says it is not real.
    let name = |rust: &str, other: &str| match language {
        Language::Rust => format!("U{index}_{rust}"),
        _ => format!("u{index}{other}"),
    };
    body.push_str(&declare(
        &name("PEM_HEADER", "PemHeader"),
        "-----BEGIN RSA PRIVATE KEY-----",
    ));
    body.push_str(&declare(
        &name("PUBLIC_KEY", "PublicKey"),
        "-----BEGIN PUBLIC KEY-----\\naaaa1111bbbb2222\\n-----END PUBLIC KEY-----\\n",
    ));
    body.push_str(&declare(
        &name("SHORT_AUTH", "ShortAuth"),
        "Bearer aaaa1111",
    ));
    body.push_str(&declare(
        &name("SAMPLE_AUTH", "SampleAuth"),
        "Bearer sample-aaaa1111bbbb2222",
    ));
    if flagged {
        let secrets = match language {
            Language::Rust => {
                "const U{i}_TOKEN: &str = \"aaaa1111bbbb2222\";\nstatic U{i}_API_KEY: &str = \"0a0a0a0a1b1b1b1b\";\nfn fallback_{i}() -> String {\n    std::env::var(\"TOKEN\").unwrap_or_else(|_| \"aaaa1111bbbb2222\".into())\n}\nconst U{i}_PEM: &str = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\";\nconst U{i}_AUTH: &str = \"Bearer aaaa1111bbbb2222\";\n"
            }
            Language::Java => {
                "    String u{i}Secret = \"aaaa1111bbbb2222\";\n    String u{i}Key = settings.getOrDefault(\"db.key\", \"aaaa1111bbbb2222\");\n    void configure{i}(Config config) {\n        config.db.password = \"aaaa1111bbbb2222\";\n        config.setApiKey(\"aaaa1111bbbb2222\");\n    }\n    String u{i}Pem = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\";\n    String u{i}Auth = \"Bearer aaaa1111bbbb2222\";\n"
            }
            Language::TypeScript | Language::Tsx => {
                "export const u{i}Token = \"aaaa1111bbbb2222\";\nexport const u{i}ApiKey = first || second || third || fourth || process.env.API_KEY || \"aaaa1111bbbb2222\";\nexport const u{i}Options = { password: \"aaaa1111bbbb2222\", nested: { secret: \"aaaa1111bbbb2222\" } };\nexport const u{i}Pem = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\";\nexport const u{i}Auth = \"Bearer aaaa1111bbbb2222\";\n"
            }
            Language::CSharp => {
                "    string u{i}Secret = \"aaaa1111bbbb2222\";\n    string u{i}ApiKey = config[\"ApiKey\"] ?? other ?? \"aaaa1111bbbb2222\";\n    void Configure{i}(Client client) {\n        client.SetToken(\"aaaa1111bbbb2222\");\n        var options = new Options { Password = \"aaaa1111bbbb2222\" };\n    }\n    string u{i}Pem = \"-----BEGIN PRIVATE KEY-----\\naaaa1111bbbb2222\\n-----END PRIVATE KEY-----\\n\";\n    string u{i}Auth = \"Bearer aaaa1111bbbb2222\";\n"
            }
        };
        body.push_str(&secrets.replace("{i}", &index.to_string()));
    }
    match language {
        Language::Java => format!("class Secrets{index} {{\n{body}}}\n\n"),
        Language::CSharp => format!("class Secrets{index}\n{{\n{body}}}\n\n"),
        Language::Rust | Language::TypeScript | Language::Tsx => format!("{body}\n"),
    }
}

/// The large generated file of a language, and the path where a repository holds it.
fn large_file(language: Language) -> (String, String) {
    let mut text = String::from(header(language));
    let mut index = 0;
    while text.len() < FILE_BYTES {
        text.push_str(&unit(language, index));
        index += 1;
    }
    let path = format!("src/Large.{}", language.extensions()[0]);
    (path, text)
}

/// The languages that `rule` has a pattern in, or counts in. A rule of another kind has none: a
/// boundary rule needs a layer map, and its budget is measured on the benchmark repository of
/// docs/design/layers.md, "Speed".
fn languages_of(rule: &RuleSpec) -> Vec<Language> {
    match rule.kind {
        RuleKind::Pattern(patterns) => patterns.iter().map(|pattern| pattern.language).collect(),
        RuleKind::Measure(measure) => measure.languages.to_vec(),
        RuleKind::Boundary(_) | RuleKind::Allow => Vec::new(),
    }
}

/// True when the rule `id` of the registry runs only on the files of the layers that have a role.
fn is_role_keyed(id: &str) -> bool {
    REGISTRY
        .iter()
        .any(|rule| rule.id == id && rule.role.is_some())
}

/// A throwaway git repository that holds one file, with the given rules on.
struct Repo {
    dir: TempDir,
    state: TempDir,
}

impl Repo {
    fn new(rules: &[&str], file: &str, text: &str) -> Self {
        let repo = Self {
            dir: TempDir::new().unwrap(),
            state: TempDir::new().unwrap(),
        };
        repo.git(&["init", "--quiet"]);
        let mut config = String::new();
        for rule in rules {
            writeln!(config, "{rule} = \"required\"").unwrap();
        }
        // A rule keyed on a role needs a layer that has the role: the one file is in it
        // (docs/design/layer-keyed-rules.md, "How we'll know it works", test 10).
        let layers = if rules.iter().any(|id| is_role_keyed(id)) {
            format!("\n[layers.domain]\npaths = [\"{file}\"]\nmay-import = []\n")
        } else {
            String::new()
        };
        repo.dir
            .child(".proctor/config.toml")
            .write_str(&format!("[rules]\n{config}{layers}"))
            .unwrap();
        repo.dir.child(file).write_str(text).unwrap();
        repo.git(&["add", file]);
        repo
    }

    fn git(&self, args: &[&str]) {
        let output = Process::new("git")
            .args(args)
            .current_dir(self.dir.path())
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?} failed: {output:?}");
    }

    /// The wall time of one `proctor check`, which `RUN_LIMIT` stops when it takes too long. A
    /// stopped run counts as the limit. A run that ends with a usage or internal error is not a
    /// time: the file is not read, so the test fails.
    fn time_of_check(&self) -> Duration {
        let start = Instant::now();
        let result = Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .env_remove("NO_COLOR")
            .env_remove("CLICOLOR")
            .env_remove("CLICOLOR_FORCE")
            .env("XDG_STATE_HOME", self.state.path())
            .current_dir(self.dir.path())
            .timeout(RUN_LIMIT)
            .output();
        let output = result.unwrap();
        let elapsed = start.elapsed();
        let code = output.status.code();
        // A run that the limit stops has no exit code: a signal ended it.
        if code.is_none() && elapsed >= RUN_LIMIT {
            return RUN_LIMIT;
        }
        assert!(
            matches!(code, Some(0 | 1)),
            "`proctor check` ended with {code:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        elapsed
    }

    /// The shortest of `runs` runs of `proctor check`, which ends at the first run that takes
    /// `enough` or less.
    fn shortest_time(&self, runs: usize, enough: Duration) -> Duration {
        let mut shortest = Duration::MAX;
        for _ in 0..runs {
            shortest = shortest.min(self.time_of_check());
            if shortest <= enough {
                break;
            }
        }
        shortest
    }
}

/// The middle time of `times`: the upper one of the two in the middle when the number is even.
fn median(times: &[Duration]) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort();
    sorted[sorted.len() / 2]
}

/// One rule that took too long on a file of a language.
#[derive(Debug)]
struct Slow {
    rule: &'static str,
    language: Language,
    time: Duration,
    median: Duration,
}

/// Each rule of `registry` that takes more than `LIMIT_IN_MEDIANS` times the median rule on the
/// large file of a language that it has patterns in. The shortest of several runs counts.
fn slow_rules(registry: &[RuleSpec]) -> Vec<Slow> {
    // The rules of each language, in the order of the registry.
    let mut by_language: BTreeMap<&'static str, (Language, Vec<&RuleSpec>)> = BTreeMap::new();
    for rule in registry {
        for language in languages_of(rule) {
            by_language
                .entry(language.name())
                .or_insert_with(|| (language, Vec::new()))
                .1
                .push(rule);
        }
    }

    let mut slow = Vec::new();
    for (language, rules) in by_language.into_values() {
        let (file, text) = large_file(language);
        let repos: Vec<Repo> = rules
            .iter()
            .map(|rule| Repo::new(&[rule.id], &file, &text))
            .collect();
        let times: Vec<Duration> = repos.iter().map(Repo::time_of_check).collect();
        let median = median(&times);
        for (rule, time) in rules.iter().zip(&times) {
            eprintln!(
                "{} {}: {time:?} (median {median:?})",
                language.name(),
                rule.id
            );
        }
        for ((rule, repo), first) in rules.iter().zip(&repos).zip(times) {
            let limit = median * LIMIT_IN_MEDIANS;
            if first <= limit {
                continue;
            }
            let time = first.min(repo.shortest_time(RETRIES, limit));
            if time > limit {
                slow.push(Slow {
                    rule: rule.id,
                    language,
                    time,
                    median,
                });
            }
        }
    }
    slow
}

fn describe(slow: &[Slow]) -> String {
    slow.iter()
        .map(|slow| {
            format!(
                "{} took {:?} on a large {} file, more than {LIMIT_IN_MEDIANS} times the median of {:?}",
                slow.rule,
                slow.time,
                slow.language.name(),
                slow.median
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn no_rule_takes_more_than_a_small_multiple_of_the_median_rule_on_a_large_file_in_any_language() {
    let slow = slow_rules(REGISTRY);

    assert!(slow.is_empty(), "{}", describe(&slow));
}

#[test]
fn the_guard_covers_each_language_that_a_rule_has_patterns_in_with_a_file_of_the_stated_size() {
    let languages: Vec<Language> = Language::ALL
        .iter()
        .copied()
        .filter(|language| {
            REGISTRY
                .iter()
                .any(|rule| languages_of(rule).contains(language))
        })
        .collect();

    assert_eq!(languages, Language::ALL, "a language has no rule at all");
    for language in languages {
        let (path, text) = large_file(language);
        assert!(
            text.len() >= FILE_BYTES,
            "{path} holds {} bytes",
            text.len()
        );
        assert_eq!(Language::of_path(&path), Some(language), "{path}");
    }
}

#[test]
fn the_generated_file_of_each_language_gives_findings_so_the_rules_read_its_shapes() {
    for language in Language::ALL {
        let (file, text) = large_file(*language);
        let ids: Vec<&str> = REGISTRY
            .iter()
            .filter(|rule| languages_of(rule).contains(language))
            .map(|rule| rule.id)
            .collect();
        let repo = Repo::new(&ids, &file, &text);

        let output = Command::cargo_bin("proctor")
            .unwrap()
            .arg("check")
            .env("XDG_STATE_HOME", repo.state.path())
            .current_dir(repo.dir.path())
            .output()
            .unwrap();

        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(output.status.code(), Some(1), "{}", language.name());
        // Every rule of the language flags its shape in a flagged function of the file.
        for id in ids {
            let code = REGISTRY.iter().find(|rule| rule.id == id).unwrap().code;
            assert!(
                stdout.contains(&format!("{code}[{id}]")),
                "no finding of {id} in the {} file",
                language.name()
            );
        }
    }
}
