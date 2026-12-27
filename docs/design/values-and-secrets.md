# Design: values and secrets (S1, V1, V2, V3)

Status: **accepted** 2026-12-26, for the book-rules work ([overview](book-rules.md)). The maintainer took the recommended answer to each question (§ Questions for the maintainer) It adds no dependency. Revised 2026-12-26 after a blind review and a second one: S1's level is argued from `proctor check` alone, because no hook runs a rule yet; each rule's pack is argued by one test, in line with [rules for one language](language-rules.md); test code becomes one repository list that adds to a default.

Four values in code are wrong whatever the code around them does: a secret written into the source, a `null` where the caller was promised a collection, an exact comparison with a floating-point number, and an assertion that changes state. Each one is a shape in one file's syntax tree. This design adds a rule for each, all four to `core`, one edition each, so each arrives on trial in a repository that reviewed an earlier edition. Each rule names its languages, and gives a reason for each language it leaves out (§ The pack of each rule).

| Code | Slug | The rule in one line | Recommended level | Languages | Pack |
|---|---|---|---|---|---|
| S1 | `no-hardcoded-secret` | A secret isn't written into the code | required | Rust, Java, TypeScript, C# | `core` |
| V1 | `no-return-null-collection` | A method that returns a collection doesn't return `null` | required | Java, TypeScript, C# | `core` |
| V2 | `no-float-literal-equality` | A value isn't compared with `==` or `!=` to a floating-point literal | flagged | Rust, Java, TypeScript, C# | `core` |
| V3 | `no-assertion-side-effects` | An assertion doesn't change state | required | Java, C# | `core` |

The codes are working names. The coordinator settles the codes of all five book-rules designs together.

## Where these rules run

A rule runs in `proctor check`: in git pre-commit, in CI and in an orchestrator's gate. No hook runs a rule today. `proctor hook pre-tool` runs the gates, `proctor hook post-tool` records a call and prints nothing, and checking as the agent works is a design of its own that doesn't exist yet ([the check engine](check-engine.md), "Not in this design"). So every level below is argued from `proctor check`: a `required` finding stops the commit in pre-commit and fails the build in CI, and a `flagged` one is printed and stops nothing unless the run has `--strict`.

## The problem

All counts in this section were **counted on the monorepo by the author, 2026-12-26**, with `git grep` over its committed Java, TypeScript and TSX files, and each match read by hand. The monorepo has about 2,000 such files and no C# or Rust, so no C# or Rust code was measured. Each count gives its method in one line.

**A secret in the code.** *Secure by Design* (Sawano and others) is blunt about it, in section 10.2.1, "Don't put environment configuration in code":

> But from a security perspective, it's a disaster, because placing credentials in code makes them more or less public.

And in section 10.2:

> Secrets should be provided at runtime, and the responsibility for managing them should rest with a limited set of people, not everyone with access to the codebase.

An agent that can't find where a key comes from will paste one in to make the call work, often as the fallback of an environment read. Secret scanners such as gitleaks and detect-secrets can run in pre-commit too (from general knowledge), and they find keys in the formats they know and strings that look random. What S1 adds is a check by name, for a secret in no known format, in the same `proctor check` that runs the other rules.

The hard part is the false alarms. On the monorepo, the plain shape matches **80** times. (Method: a name that ends in `password`, `passwd`, `pwd`, `passphrase`, `secret`, `token`, `api key` or `credential`, then `=` or `:` and a quote, on one line: declarations, object keys and assignments, not setters or named arguments. Test code: paths with `/test/`, `.test.`, `.spec.`, `__tests__`, `/e2e/`, `fixtures`, `mocks`, `Test.java` or `IT.java`.) **63** are in test code and **11** in Storybook stories: fake values for tests and demos. The other 6 are three empty-string defaults, the browser's `credentials: 'omit'` fetch option, a value that says no key is needed, and one sample share code. None is a credential. With the filters of § S1 applied by hand, S1 finds **1**: the share code, a false alarm of a kind this design names.

That's 1 finding and 1 false alarm, so the bar of one false alarm in ten can't be met there. It can't be met in any clean repository, because a clean repository has no true finding to set against a false one. A clean repository is the expected case. S1's worth is the day a key is pasted, and § What a trial means for S1 says how a maintainer judges it.

**A `null` collection.** *Clean Code* (Martin, "Don't Return Null"):

> When we return null, we are essentially creating work for ourselves and foisting problems upon our callers. All it takes is one missing null check to send an application spinning out of control.

*Effective Java* (Bloch) makes it a rule. Item 54: "Never return null instead of a zero-length array." And:

> never return `null` **in place of an empty array or collection.** It makes your API more difficult to use and more prone to error, and it has no performance advantages.

Item 55 says the same of `Optional`: "Never return a null value from an `Optional`**-returning method:** it defeats the entire purpose of the facility." *Implementing Domain-Driven Design* (Vernon, chapter 12, Repositories) agrees in passing: "The returned Collection should never be null, even if you don’t find what you expected."

On the monorepo, Java has 67 `return null;` statements. **2** are in a method declared to return a collection, both in main code, and both say in a comment that `null` means "none given". By the book that's the smell itself. A third sits in a lambda inside such a method and returns for the lambda, so V1 leaves it alone. (Method: `git grep -p` with Java's function-context lines, then each match whose enclosing header names a collection type, read by hand.) The TypeScript there is compiled with `strict`, which already rejects the shape, so V1 finds nothing in it.

**An exact comparison with a float.** *Code Complete* (McConnell, "Floating-Point Numbers"): "Avoid equality comparisons. Floating-point numbers that should be equal are not always equal." *Write Great Code, Volume 1* (Hyde, chapter 4) puts it harder: "Comparing floating-point numbers is very dangerous." `0.1 + 0.2 == 0.3` is false in every language proctor reads. The monorepo has **no** comparison with a non-zero floating-point literal. (Method: `==`, `!=`, `===` or `!==` beside a literal with a decimal point.) V2 is cheap, exact in what it matches, and quiet where the code is already careful.

**An assertion that does work.** *Code Complete* ("Guidelines for Using Assertions"):

> Avoid putting executable code into assertions. Putting code into an assertion raises the possibility that the compiler will eliminate the code when you turn off the assertions.

That's worse than it sounds, because the tests are what see the work done. Java runs with assertions off unless `-ea` is given, and Maven's Surefire and Gradle switch them on for tests. C#'s `Debug.Assert` is compiled into the Debug build the tests run, and out of the Release build that ships. So `assert queue.size() == count++` passes every test and does nothing in production. The monorepo has **no** Java `assert` statement (method: `assert` as a statement, not in a comment or a test library's call), so V3 finds nothing there. It's for the repositories that use assertions.

## Before and after

**Before.** A reviewer has to spot each of these by eye, or a separate linter per language does, if someone set one up.

**After.** In a repository that has reviewed their editions, `proctor check` reports them:

```
src/main/java/com/example/billing/PaymentClient.java:18:37: required S1[no-hardcoded-secret] this puts a secret in the code, where everyone who can read the code can read it; fix: read the secret at runtime, from the environment or a secret store
src/main/java/com/example/orders/OrderLookup.java:42:13: required V1[no-return-null-collection] this returns null where its callers expect a collection; fix: return an empty one, or throw
src/pricing/discount.ts:27:7: flagged V2[no-float-literal-equality] this compares a floating-point value to a literal exactly; fix: compare the difference with a small tolerance
src/Inventory/Stock.cs:63:9: required V3[no-assertion-side-effects] this assertion changes state, and some builds remove assertions; fix: do the work on its own line, and assert on the result
```

Where a rule is new to a repository's pack, it runs on trial at `report-only` first (§ The pack of each rule).

## S1 `no-hardcoded-secret`

**The rule in one line:** a secret is written into the code as a string literal. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Rust, Java, TypeScript and TSX, C#.

S1 has three forms, all decided now, because a form added later reaches the rule's level with no trial (§ Forms are decided now):

1. **The named form:** a name that says secret is given a string that looks like a value.
2. **The private key form:** a string literal that holds a whole PEM private key, under any name.
3. **The header form:** a string literal that is an `Authorization` value with its credential, under any name.

### The named form: where a name gets a value

| Language | Flagged when the name says secret and the value is a string literal |
|---|---|
| Java | a field, a constant or a local (`variable_declarator`); an assignment, also to `this.x` or `config.x`; an annotation element (`@DataSourceDefinition(password = "…")`); a setter `setX("…")` with one argument |
| C# | a field, a constant or a local (`variable_declarator`); a property initialiser (`{ get; set; } = "…"`); an assignment, also inside an object initialiser (`new Options { ApiKey = "…" }`); a named argument (`password: "…"`); an attribute argument (`Password = "…"`); a parameter default; a setter `SetX("…")` with one argument |
| TypeScript and TSX | a `const`, `let` or `var`; a class field; an assignment, also to a member, and `\|\|=` and `??=` (ticket 2a); an object literal key, a name or a string (`{ apiKey: "…" }`, `{ "api-key": "…" }`); a parameter default, and a default in a destructuring pattern (`reconnect({ secret = "…" } = {})`, ticket 2a); a JSX attribute (`<Map apiKey="…" />`, and `apiKey={"…"}`, ticket 2a); a setter `setX("…")` with one argument |
| Rust | a `let`, a `const` or a `static`; a struct field in a struct expression (`Config { password: "…".into() }`); an assignment, also to a field; a setter `set_x("…")` with one argument |

For a member (`this.password`, `config.db.password`), the name is the last part.

**The value** is a string literal: Java's `"…"` and text blocks; C#'s `"…"`, `@"…"` and raw `"""…"""`; TypeScript's `'…'`, `"…"` and a template with no `${}`; Rust's `"…"` and raw `r"…"`, `r#"…"#`. It may be wrapped once in the call that turns a literal into the type the name holds: Rust's `"…".to_string()`, `"…".to_owned()`, `"…".into()`, `String::from("…")`; Java's `"…".toCharArray()` and `"…".getBytes(..)`; C#'s `"…".ToCharArray()`.

**A fallback is a value too.** The way an agent makes a call work is a literal behind an environment read, so the literal on the right of `||` or `??` counts, whatever is on the left: `const apiKey = process.env.API_KEY || "…"`, `var key = config["ApiKey"] ?? "…"`. So does the default of `getOrDefault(name, "…")`, `GetValueOrDefault(name, "…")`, `orElse("…")`, Rust's `unwrap_or("…")` and the literal that `unwrap_or_else(|_| "…".into())` returns. The finding starts at that literal, and the filters below apply to it. A Spring placeholder with a default, `"${db.password:…}"`, is a fallback too: filter 5 lets it through unless the default is empty.

An interpolated string, a concatenation, a `+` of two literals and any other call aren't a literal, so they aren't flagged.

### The named form: when a name says secret

A name is split into words at `_`, `-` and `.`, and where a capital follows a small letter or a digit. Case doesn't count. The name says secret when its **last** word is `password`, `passwd`, `pwd`, `passphrase`, `secret`, `token` or `apikey`, or its last two words are `api key`, `access key`, `private key`, `secret key`, `signing key` or `encryption key`.

The last word is what does the work. In English the noun comes last, and the words before it say which one: `dbPassword` is a password and `passwordLabel` is a label.

| Says secret | Doesn't |
|---|---|
| `password`, `dbPassword`, `DB_PASSWORD`, `adminPwd` | `passwordLabel`, `passwordField`, `passwordHint`, `PASSWORD_MIN_LENGTH` |
| `apiKey`, `API_KEY`, `stripeSecretKey`, `signing_key` | `apiKeyHeader`, `keyId`, `TOKEN_KEY`, `cacheKey` |
| `accessToken`, `githubToken`, `clientSecret` | `tokenType`, `tokenUrl`, `secretName`, `secretArn`, `PASSWORD_ENV` |

Two words are left out on purpose. `credentials` is the fetch option `credentials: 'include'`, in every browser codebase. `key` alone is a map key, a cache key or a translation key far more often than a secret.

### The named form: when a value is a placeholder

The value is read as its text inside the quotes. A **letter** is a letter of any script (`\p{L}`), so `"Contraseña"` and `"パスワード"` are made of letters. A **value word** is a run of letters, split as a name is split: at any character that isn't a letter, and where a capital follows a small letter. The value isn't flagged when it:

1. **has no letter or digit:** `""`, `"   "`, `"****"`, `"..."`;
2. **holds a space:** a label, a message or a prompt (`"Enter your password"`). The header form below covers `"Bearer …"`;
3. **is a name, a key or a label:** it holds only letters and the separators `_`, `-`, `.`, `:`, `@` and `/`, with at most one `*` at the end; and it holds a digit only at the end of a word, in a value whose words are joined by `.` or `:` (`oauth2` and `s3` in a property name). So: names and labels in any case and script (`"password"`, `"Password"`, `"PASSWORD"`, `"accessToken"`, `"ApiKey"`, `"Passwort"`, `"Contraseña"`, `"Required"`, `"Password:"`, `"Password*"`, `"N/A"`); message and property keys (`"password.required"`, `"aws.s3.secret-key"`, `"spring.security.oauth2.client.registration.google.client-secret"`); C# configuration keys (`"Jwt:SecretKey"`, `"Authentication:Google:ClientSecret"`); storage and cache keys (`"@accessToken"`, `"@MyApp:token"`, `"refresh_token:"`, `"auth:password"`); URN constants (`"urn:ietf:params:oauth:token-type:access_token"`). A value has to look like a value: a digit inside a word, or a symbol outside this list. `"hunter2"` has one word and no `.` or `:`, so its digit counts, and it's flagged;
4. **is an environment variable's name:** capitals, digits and `_`, with at least one `_` (`"DB_PASSWORD"`, `"S3_SECRET_KEY"`);
5. **is a placeholder wrapper or a variable reference with nothing in it but a name:** `<…>`, `{…}`, `{{…}}`, `%…%`, `#{…}`, `$(…)`, `$NAME`, and `${…}` with no default or an empty one (`"${db.password}"`, `"${db.password:}"`, `"{{token}}"`, `"#{password}"`, `"$(DbPassword)"`, `"$DB_PASSWORD"`);
6. **is made of one filler:** only `x`s (`"xxxx"`, `"XXXXXXXX"`), or only `0`s and `-` (`"00000000-0000-0000-0000-000000000000"`);
7. **has a value word that says it isn't real,** in any case: `test`, `tests`, `fake`, `dummy`, `example`, `sample`, `placeholder`, `changeme`, `mock`, `stub`, `redacted`, `your` (`"changeme"`, `"your-api-key-1"`, `"test_key_1"`, `"fakeKey99"`);
8. **is a URL with no `@` in it, or a path:** it starts with `http://` or `https://` and has no `@`, or it starts with `/` or `./` and holds only lower-case letters, digits and `/`, `-`, `_`, `.`, `:`, `{`, `}` (`"/oauth/token"`). A base64 value that starts with `/` has capitals or `+`, so it isn't a path.

A value that passes all eight is flagged: `"hunter2"`, a lower-case hex secret, a mixed-case random string. All eight are regular expressions on the literal's text, with no look-around and with `\p{L}` for a letter (ast-grep's `regex` key compiles with the Rust `regex` crate, which supports Unicode classes such as `\p{L}` by default; the ticket's first test proves it), so the YAML holds them. Each is a near miss in the good examples, and the bad examples hold a lower-case hex value and a camel-case value with a digit.

A filter added after S1 ships only removes findings, so it can be a bug fix, unlike a new form (packs.md, "The promise, exactly"). The filters can grow with what the trials show.

### The private key form

A string literal, under any name or none, that holds a `-----BEGIN … PRIVATE KEY-----` line, then at least one line, then the matching `-----END … PRIVATE KEY-----` line, on any lines of the literal. A line break is a real one or an escaped one: `\n` and `\r\n` written inside the literal count, so the one-line key of a service-account file, `"-----BEGIN PRIVATE KEY-----\n…\n-----END PRIVATE KEY-----\n"`, is flagged in every language, as it's the commonest way a key is pasted. That catches `RSA`, `EC`, `OPENSSH` and bare `PRIVATE KEY`, and a Java text block or a multi-line C# raw string or TypeScript template, whose first line is empty. A header alone isn't flagged: `const PEM_HEADER = "-----BEGIN RSA PRIVATE KEY-----"` and `pem.replace("-----BEGIN PRIVATE KEY-----", "")` are how code that reads a key from the environment strips it. A public key or a certificate (`BEGIN PUBLIC KEY`, `BEGIN CERTIFICATE`) isn't flagged.

### The header form

A string literal, under any name or none, that is `Bearer ` or `Basic ` (any case) followed by a credential: at least 16 characters from `A-Z a-z 0-9 . _ ~ + / - =`, with at least one letter and one digit. Filters 6 and 7 apply to the credential. `"Bearer "` alone, `` `Bearer ${token}` `` and `"Bearer <token>"` aren't flagged. Nor is a literal that is the value of a key, an annotation element or a named argument called `example` or `examples`: an OpenAPI example such as Springdoc's `@Parameter(name = "Authorization", example = "Bearer …")` or NestJS's `@ApiHeader({ example: 'Bearer …' })` sits in controller code and documents a sample token. Filter 2 would remove these values for their space, so they need a form of their own, and `authorization` isn't added to the word list, because the header's name is also a header key (`"Authorization"`).

### Test code

Test code is where fake secrets live: 63 of the 80 matches on the monorepo, and 11 more in stories. No value filter can tell a fake key in a test from a real one. So **S1 skips test code by its path**. That's the one thing here the engine doesn't do yet (§ The work, ticket 1), and this design makes it one list for the repository, not a list inside S1:

- **The test paths** are proctor's default list, plus the globs of a new, optional key of `[check]`, **`test-paths`**, minus the globs of a second one, **`drop-test-paths`**. `test-paths` adds the repository's own conventions, and the repository keeps every glob the default gains later. `drop-test-paths` names globs of the default list that are wrong for the repository, such as `**/fixtures/**` in a sports domain or `**/e2e/**` in end-to-end encryption code. A glob in `drop-test-paths` that isn't in the default list is an error that names it, so a typo can't leave a glob in place. An empty list, or a missing key, changes nothing. No list makes a repository "without test code": the default list simply matches nothing there.
- **A rule says whether it skips test code** (`skips_test_code` in its registry entry). S1 is the only rule that does. `proctor check` doesn't run such a rule on a file under a test path. Other rules still run there.
- **`proctor explain`** prints the line from the registry, under the pack line, for a rule that skips test code: `skips test code: the default test paths, with check.test-paths added and check.drop-test-paths taken away; by default …` and the default list. The SARIF help gains the same line, as it gained the pack line. `explain.md` doesn't copy the list: one fact, one place.

**The default list.** Globs match letter case exactly, as `check.exclude` does, so the capitalised folder names of .NET have globs of their own. Each glob is chosen so that a production name can't meet it: a folder name or a file suffix that only tests use, never a bare `*Test` or `*IT` that `Contest.java`, `Latest.java`, `latest/` or a class ending in `IT` would meet.

| Kind | Globs |
|---|---|
| Test folders, in any language | `**/test/**`, `**/tests/**`, `**/Test/**`, `**/Tests/**`, `**/__tests__/**`, `**/__mocks__/**`, `**/mocks/**`, `**/e2e/**`, `**/fixtures/**`, `**/__fixtures__/**`, `**/testdata/**`, `**/test-utils/**` |
| Test files by name | `**/*.test.*`, `**/*.spec.*`, `**/*.mock.*`, `**/*.fixture.*` |
| Java build layouts | `**/testFixtures/**`, `**/integrationTest/**`, `**/src/it/**` |
| C# test projects, whose names hold a `.` | `**/*.*Tests/**`, `**/*.*Test/**` (so `Shop.Tests/`, `Shop.UnitTests/`, `Shop.IntegrationTests/`, and not `latest/` or `Contests/`) |
| Rust test files | `**/tests.rs`, `**/test.rs`, `**/*_test.rs`, `**/*_tests.rs` (a `#[cfg(test)] mod tests;` whose body is in its own file) |
| Storybook stories | `**/*.stories.*` |

Java's tests sit under `src/test/java/`, which `**/test/**` matches, so the list has no Java file-name glob: `*Test.java` and `*IT.java` would add little and could meet a production class. Likewise a C# test file sits in a test project, so the list has no `*Tests.cs`. The list may only grow: dropping a glob would send findings with no trial, as a new form would.

**Rust's in-file tests.** Rust's unit tests often sit in the file they test, so the Rust YAML skips a match inside an item that has a test attribute among **all** the attributes and doc comments before it, not only the nearest one. A test attribute is `#[test]`; a `cfg` whose predicate holds `test` outside any `not(…)` (`#[cfg(test)]`, `#[cfg(all(test, unix))]`, `#[cfg(any(test, feature = "x"))]`, but not `#[cfg(not(test))]`, which marks code that exists only outside tests); any attribute whose path ends in `test` (`#[tokio::test]`, `#[async_std::test]`); `#[rstest]`; and `#[test_case(..)]`.

An `allow` for S1 in a skipped file suppresses nothing, so it's an A3 finding, as any stale `allow` is.

### What a trial means for S1

The bar of one false alarm in ten needs true findings to count against. In a clean repository S1 has none, so every finding it gives there is a false alarm, and the bar would keep it down forever. So for S1 a trial means this: read each finding (on the monorepo, one), and answer it. A fix, and a rotated key, if it's real; an `allow` that says why if it isn't; a placeholder or a better name if that's clearer. When every finding has an answer, move `reviewed` on. What a maintainer is judging is whether that count of answers is small enough to live with, not a ratio.

### What S1 needs before it ships at `required`

A recommended level never changes, so `required` is chosen once. S1 can ship at `required` when:

1. **A repository can correct the test paths.** `check.test-paths` and `check.drop-test-paths` (ticket 1). Without it, a repository with a test layout the list doesn't know gets a blocked commit for every fake key, and the only answers are an `allow` per value or `check.exclude`, which turns every rule off there.
2. **The count holds up on more than one repository.** The S1 ticket runs the rule at `report-only` on at least two more repositories, one with C# or Rust among them, and on proctor itself, and records the counts in this document before it merges. If any repository gives more findings than a maintainer would answer in one sitting, the ticket stops and the maintainer rules on the level again.

**The counts of ticket 2a (2026-12-27).** The named form, at `report-only`, with every file in the five languages read and the test paths skipped as the rule skips them:

| Repository | Files read | Findings | Answers |
|---|---|---|---|
| proctor itself | 95 | 0 | none to give |
| The sources of 132 published Rust crates, the copy that a build cache holds (each crate is a repository of its own, run as one tree) | 4,491 Rust files | 2 | Both are false alarms of the kind "a word that means something else here": `serde_json`'s `const TOKEN: &str = "$serde_json::private::Number"` and the same name in its raw-value module, a marker string for a serialiser. The answer is an `allow` or a name that says what it is (`MARKER`). Two answers is far under one sitting |

**The counts of ticket 2b (2026-12-27).** With the private key form and the header form added, the same two runs give the same counts: 0 findings in proctor itself, and the same 2 in the 4,491 Rust files of the crates. The two new forms found nothing in either.

No Java, TypeScript, TSX or C# repository was at hand when the ticket ran, and none is in the table. Item 2 is met for Rust, and **is not yet met for the other four languages**: the maintainer runs `proctor check --include-report-only` with `no-hardcoded-secret` at `report-only` on a repository in each of them, and records the counts here, before 2b merges and the release is cut.

### Where the finding is, and what it shows

A finding starts at the string literal, so an `allow` goes on the line before it. Its fingerprint holds the literal, hashed with SHA-256 like every fingerprint, so the log, `jsonl` and SARIF never hold the value in clear text. A short password can still be guessed from the hash offline, by someone who already holds the output, which usually means someone who can read the file. `full` and `agent` quote the line, as for every rule, so they show the value (§ Questions for the maintainer, 9).

### The example files

S1's examples and the line it adds to the speed guard must not look like a real key to a secret scanner, or proctor's own repository would trip one. They use invented values of low entropy in no provider's format, such as `"aaaa1111bbbb2222"` or the hex `"0a0a0a0a1b1b1b1b"`, which pass every filter and that no reader takes for a key. No value starts with a provider prefix (`sk_`, `AKIA`, `ghp_`, `xox`). A PEM example's body is one short line that is not base64 of a key, shorter than the bodies scanners look for (from general knowledge, those are 64 characters or more).

### Words

- Summary: "a secret is written in the code, so everyone who can read the code can read the secret".
- Message: "this puts a secret in the code, where everyone who can read the code can read it". Fix: "read the secret at runtime, from the environment or a secret store".
- Agent message: "this puts a secret into the code, where everyone who can read the code can read it". Agent fix: "read the secret at runtime, from the environment or the project's secret store, with no value written in the code as a fallback; if this value isn't a secret, such as a placeholder or a key that is public by design, say so in your report".

The agent words describe the leak, not the name. An agent told "the name says secret" would rename the variable.

### Allow cases

The book names no exception for source code. Its one exception is for files: "Warning Never store sensitive data in resource files unless it's encrypted." That's about configuration files, which S1 doesn't read. So each `allow` is a person's judgement, and the false alarms below say where it fits.

**False alarms, named:**

- **A key that is public by design.** A browser analytics project key, a payment provider's client token, a web app's map or Firebase `apiKey`. They ship to every browser, under names that say key or token. The answer is an `allow` that says it's public, or to read it from the build's environment like any other setting.
- **A word that means something else here.** A share code or an invitation code called a token (the monorepo's one finding), a lexer's token. The answer is a name that says what it is (`shareCode`), or an `allow`.
- **Fake values outside the test paths:** a seed script, a demo, a local development default, a Spring placeholder's default. The answer is an `allow` that says so, a placeholder from the list, or a glob in `check.test-paths` for a folder of them.
- **A local development default that is meant to be in the code,** such as the password of a database in a throwaway container. The answer is an `allow` with that reason. It reads as a secret to anyone who copies the code to production, so it should say why it isn't one.

**Missed, by design:**

- A secret under a name the list doesn't hold (`dbPass`, `auth`, `pin`, `credentials`, `conn`), or in a connection string (`"postgres://user:pass@host"`) under a name that isn't secret.
- A secret made only of letters and filter 3's separators, with no digit inside a word (`"letmein"`, `"SuperSecret"`, `"correct-horse-battery-staple"`): filter 3 reads it as a name. A random key of 32 letters and digits has no digit about once in 250 tries.
- A secret with a placeholder word in it: a payment provider's test-mode key (`sk_test_…`) has `test`. It's a credential, for a test account.
- A secret passed by position (`getConnection(url, "sa", "…")`), or compared rather than stored (`if (password.equals("…"))`). Neither has a name that holds the value.
- A secret given to a builder method named after it (`.password("…")`). A method name can't tell a builder from a lookup: `getToken("user-1")` and `secrets.token("name")` take a key, not a value.
- A known key format under any name (`AKIA…`, `ghp_…`, `xoxb-…`). Secret scanners keep those lists current, and proctor wouldn't.
- A PEM key split over several concatenated literals.
- Test code, by the skip, including a real key pasted into a test. A production folder named `fixtures` or `e2e` is skipped too, until the repository names that glob in `check.drop-test-paths`. A Rust test module in a file whose name isn't on the list, and test code behind an attribute that isn't, are read as code.
- A key in a file proctor doesn't read: `.env`, `application.yml`, a `.pem` file.

**Existing tools** (from general knowledge): gitleaks, trufflehog and detect-secrets scan files and history for known formats and random-looking strings. SonarQube's S2068 is the same name-based check. CodeQL has `java/hardcoded-credential-api-call`. Bandit and ruff have S105 to S107 for Python. GitHub's push protection blocks known formats on push. S1 doesn't replace a scanner of history. In pre-commit, at `required`, it stops a commit that holds a secret of a shape no scanner list has.

## V1 `no-return-null-collection`

**The rule in one line:** a method whose declared return type is a collection, an array or an `Optional` returns `null`. Recommended level: `required`. Pack: `core`, the next free edition. Languages: Java, TypeScript and TSX, C#. Rust has no pattern (below).

| Language | Flagged | Not flagged |
|---|---|---|
| Java | `return null;` in a method whose return type is an array (`T[]`); `Optional`, `OptionalInt`, `OptionalLong`, `OptionalDouble`; `Stream`; `Collection`, `Iterable`, `List`, `Set`, `SortedSet`, `NavigableSet`, `Map`, `SortedMap`, `NavigableMap`, `Queue`, `Deque`, and the JDK classes `ArrayList`, `LinkedList`, `HashSet`, `LinkedHashSet`, `TreeSet`, `HashMap`, `LinkedHashMap`, `TreeMap`; with or without type arguments or a package | a method annotated `@Nullable` or `@CheckForNull` (any package), also as a type annotation (`@Nullable List<T>`); a return type named `Entry` or any other name |
| C# | `return null;`, and `=> null`, in a method, a local function or a property getter whose type is an array; `IEnumerable`, `ICollection`, `IList`, `IReadOnlyCollection`, `IReadOnlyList`, `IDictionary`, `IReadOnlyDictionary`, `ISet`, `IReadOnlySet`, `List`, `Dictionary`, `HashSet`, `Queue`, `Stack`, with or without type arguments, a namespace or `global::` (ticket 3: the non-generic `IEnumerable` is the same bug) | a nullable type (`List<T>?`, `int[]?`); a member with `[CanBeNull]` or `[MaybeNull]`, with or without a target such as `return:` (ticket 3) |
| TypeScript and TSX | `return null` and `return undefined`, and an arrow function's expression body `null` or `undefined` (`(): T[] => null`), in a function, a method, a getter or an arrow function whose return type annotation is an array (`T[]`, `readonly T[]`), `Array`, `ReadonlyArray`, `Set`, `ReadonlySet`, `Map` or `ReadonlyMap` | an annotation that is a union (`T[] \| null`, `T[] \| undefined`); a function with no annotation |
| Rust | nothing | everything |

**The same type, inside a promise.** In each language, the type may also be the one type argument of the language's async wrapper: Java's `CompletableFuture` and `CompletionStage`, C#'s `Task` and `ValueTask`, TypeScript's `Promise`. A `return null` there gives the caller a null collection (in an `async` method) or a null wrapper (in any other), and each is the same crash one step later (§ Questions for the maintainer, 10). A declared "none" inside the wrapper exempts the method exactly as at the top level: `Task<List<T>?>`, `Promise<T[] | null>`, `CompletableFuture<@Nullable List<T>>`. So does a nullable wrapper, `Task<List<T>>?`.

**`?:` counts.** A `return` whose value is a conditional with `null` as one branch (`return found ? items : null;`) is flagged too.

**Whose `return` it is.** A `return` belongs to the innermost function around it. So the search stops at a lambda, an anonymous class, a local class's method, a C# local function or anonymous method, and a TypeScript nested function or arrow function. A nested function with its own declared type is judged by that type, by itself. A lambda has no declared type, so it is never judged.

A finding starts at `return`, or in an expression body at the `=>` in C# and at the expression after the `=>` in TypeScript: the TypeScript grammar has no node for the `=>` token that a pattern can name, so the pattern matches the body (ticket 3, 2026-12-27). Its fingerprint holds the matched statement.

**Why TypeScript, when its compiler already says no.** With `strictNullChecks` on, as `strict` sets, `return null` in a function declared `string[]` is a compile error. Without it, the compiler says nothing and the bug is the same. A pattern can't read `tsconfig.json`, and doesn't need to: in a strict codebase V1 finds nothing, and in a loose one it finds exactly the cases the compiler would have.

**Why Rust has no pattern.** Rust has no `null`. A function that may return no list says so in its type, as `Option<Vec<T>>`, and its callers have to handle `None` to compile. The problem V1 checks for doesn't exist, so V1 has no Rust pattern, as R7b has none in C#. Its explanation says why. That's the existing exception in `docs/foundations.md`.

### Words

- Summary: "a method that returns a collection returns `null`, so every caller needs a null check, and one of them will forget".
- Message: "this returns null where its callers expect a collection". Fix: "return an empty one, or throw".
- Agent message: "this returns null from a method whose callers expect a collection, an array or an `Optional`". Agent fix: "return an empty one, or throw; if callers must be able to tell 'none' from 'empty', say so in your report".

### Allow cases

*Effective Java* names no exception, and answers the usual excuse: Item 54 says allocation isn't a reason, because an empty collection can be shared. *Clean Code* says to wrap a third-party method that returns `null`, which is the fix, not an exception.

**False alarms, named:**

- **`null` that means "not given", as apart from "empty".** The monorepo's two findings. The answer is to say so in the type, where the caller can see it: `@Nullable` in Java, `List<T>?` in C#, `T[] | null` in TypeScript. V1 doesn't flag a declared nullable return, so the finding goes away because the contract is now visible, not because it was hidden.
- **An override whose contract returns `null`**, in an interface the code doesn't own. The answer is an `allow` that names the contract.
- **Generated code.** The answer is `[check] exclude` for the generated folder.

**Missed, by design:**

- A `null` through a variable (`List<T> result = null; … return result;`), and C#'s `return default;`.
- A return type that is a project's own collection class, a type alias of a collection, or a collection type the table doesn't list (Guava's `ImmutableList`, C#'s `IAsyncEnumerable`).
- Methods that return another type and `null`. The book dislikes them too, but nothing in the shape tells a defect from a contract.
- Java's `@Nullable` that comes from a package-level default (`@NullMarked`, `@ParametersAreNullableByDefault`), which is in another file.

**Existing tools** (from general knowledge): Error Prone's `ReturnsNullCollection`; SpotBugs' `PZLA_PREFER_ZERO_LENGTH_ARRAYS` and `NP_OPTIONAL_RETURN_NULL`; SonarQube's S1168. Roslyn has no default rule for it. TypeScript's own `strictNullChecks` covers it fully where it's on.

## V2 `no-float-literal-equality`

**The rule in one line:** `==` or `!=` with a floating-point literal, other than zero, on one side. Recommended level: `flagged`. Pack: `core`, the next free edition. Languages: Rust, Java, TypeScript and TSX, C#.

| Language | Flagged | Not flagged |
|---|---|---|
| Java | `==` or `!=` with a `decimal_floating_point_literal` or `hex_floating_point_literal` on either side: `0.1`, `1.5f`, `2.0e3`, `1d` | an integer literal (`x == 1`); a named constant (`x == HALF`) |
| C# | `==` or `!=` with a `real_literal`: `0.1`, `1.5f`, `2.0d`, `1e-3` | a `decimal` literal (`1.5m`, `1.5M`): decimal is exact, so `==` is right |
| TypeScript and TSX | `==`, `!=`, `===` or `!==` with a number literal written with a `.` or an exponent: `0.1`, `1.0`, `1e-3`, `.5` | an integer literal (`x === 1`); a hex, binary or octal literal (`0xE`); a `bigint` (`10n`) |
| Rust | `==` or `!=` with a `float_literal` (`0.1`, `1.0`, `2.5e3`, `1.5_f32`), or an integer literal with an `f32` or `f64` suffix (`1f64`) | an integer literal; `x.eq(&0.5)` |

In every language, the literal may be negated (`-0.5`) or in parentheses, and a literal whose digits are all zero is never flagged: `0.0`, `0.`, `.0`, `0f`, `0.0_f64`, `-0.0`, `0e0`. A finding starts at the comparison, and its fingerprint holds it. The Rust grammar may give `1f64` as an integer literal with a suffix. The ticket confirms which node kind holds it, and the example has a marked line for it either way. Ticket 4 (2026-12-27) confirmed it: the Rust grammar gives `1f64` as an `integer_literal` with a suffix, so the pattern reads an integer literal that ends in `f32` or `f64` too. Two places where the pattern is narrower than this text: it reads a literal in brackets and minus signs to three levels (`-((0.5))`), and only a minus sign counts as a sign, so `+0.5` and `!0.5` are not read.

**Why not zero.** `if (divisor == 0.0)` before a division is routine, and so is a check for a value that was set to zero and never computed. *Code Complete* names no exception: this one is proctor's choice (§ Questions for the maintainer, 11).

**Why a literal written as a float, in TypeScript.** Every TypeScript number is a float, so `count === 3` compares two floats. But a literal written as `3` says the code means a whole number, which a double holds exactly. A literal written as `0.1` or `1.0` says the code is working with fractions, which is the case the books warn about. That's the same test as in the other three languages: how the literal is written.

### Words

- Summary: "a floating-point value is compared to a literal with `==` or `!=`, and floating-point values that should be equal often aren't".
- Message: "this compares a floating-point value to a literal exactly". Fix: "compare the difference with a small tolerance".
- Agent message: "this compares a floating-point value to a literal exactly, and a computed value is rarely exact". Agent fix: "check that the absolute difference is less than a small tolerance; if this value is only ever set, never computed, say so in your report".

### Allow cases

The books name none. The research asked for one, such as zero, and found none. *Write Great Code* gives the fix as the rule: "When comparing two floating-point numbers for equality, always compare the values to see if the difference between two values is less than some small error value".

**False alarms, named:**

- **A value that is set, never computed,** and compared with the literal it was set from: a zoom level, a playback speed picked from a list, a default scale (`if (scale == 1.0) return image;`). The exact comparison is right, because no arithmetic touched the value. The answer is an `allow` that says so, or a tolerance anyway: it costs nothing and survives the day someone computes the value.
- **A value parsed from the same text as the literal** (`Double.parseDouble("0.5") == 0.5`). The answer is the same.
- **A test that asserts an exact result** with `==`, of arithmetic that is exact by design. The answer is the test framework's assertion with a tolerance.

**Missed, by design:**

- Two variables (`a == b`). Whether they're floats needs their types. This is most of the real cases, and the reason V2 is narrow.
- `<`, `<=`, `>` and `>=`. Hyde: "Perhaps less well known is the fact that comparing for less than or greater than creates the same problems." But a range check with `<` against a float literal is how a tolerance is written, so flagging it would flag the fix.
- A named constant (`x == RATE`), and a whole-number literal compared to a float variable (`x == 1`).
- C#'s `is` pattern (`x is 0.1`) and a `case 0.1:` label; Rust's `match` arm `0.1 =>`; a comparison inside a Rust macro, including `assert_eq!(x, 0.1)`, which reaches the tree as tokens.
- `assertEquals(0.1, x)` and other library calls that compare exactly.

**Existing tools** (from general knowledge): clippy's `float_cmp` (pedantic) and `float_cmp_const` (restriction) use types, so they see the two-variable case and are noisier; SonarQube's S1244 for Java and C#; SpotBugs' `FE_FLOATING_POINT_EQUALITY`. ESLint has no core rule.

## V3 `no-assertion-side-effects`

**The rule in one line:** an assertion that some builds remove holds an assignment or an increment. Recommended level: `required`. Pack: `core`, the next free edition (§ The pack of each rule). Languages: Java and C#. TypeScript and Rust have no pattern (below).

| Language | The assertion | Flagged inside it | Not flagged |
|---|---|---|---|
| Java | an `assert` statement, its condition and its message (`assert c : msg;`) | an `assignment_expression` (`=`, `+=` and the other compound forms) or an `update_expression` (`++`, `--`) | the same inside a lambda or an anonymous class in the assertion; a method call |
| C# | a call of `Debug.Assert`, `System.Diagnostics.Debug.Assert` or `global::System.Diagnostics.Debug.Assert`, all its arguments | an `assignment_expression` (`=`, `+=`, `??=` and the rest), or a prefix or postfix `++` or `--` | the same inside a lambda, an anonymous method or a local function; `Trace.Assert`, which Release builds keep; a pattern that declares a variable (`x is Order o && o.Paid`); a method call, also with `out var` |
| TypeScript and TSX | nothing | | everything |
| Rust | nothing | | everything |

A finding starts at the assertion (`assert`, or the start of `Debug.Assert`), so one assertion gives one finding, however many side effects it holds. Its fingerprint holds the whole assertion.

**Why TypeScript has no pattern.** `console.assert` and Node's `assert` run in every build. Their arguments run whatever happens, so the problem V3 checks for doesn't exist in TypeScript by default. A bundler can be told to drop `console` calls (esbuild's `drop`, terser's `drop_console`), but that's in a build file, not in the file under check, and V3's message would be false for every repository that doesn't. That's the existing exception in `docs/foundations.md`.

**Why Rust has no pattern.** `debug_assert!` is removed from release builds, so the problem exists. But the arguments of a Rust macro reach the syntax tree as tokens, not as expressions ([limits, flags and sleeps](limits-flags-and-sleeps.md), "Rust macros"), so a pattern can't find an assignment in them. The forms V3 matches are also rare there: an assignment has the type `()`, so it can only appear inside a block (`debug_assert!({ n += 1; n > 0 })`), and Rust has no `++`. Rust's common form of the bug is a call that takes `&mut self`, such as `debug_assert!(seen.insert(id))`, and seeing that needs the receiver's type. So the problem exists in Rust, the compiler doesn't check it, and *Code Complete*'s rule isn't about one language: none of the three reasons of [rules for one language](language-rules.md) fits. V3's Rust gap needs a fourth reason, "a pattern there needs types", which that design takes up in the same words (§ The pack of each rule, and § Questions for the maintainer, 12).

### Words

- Summary: "an assertion changes state, so the program does something different when assertions are off".
- Message: "this assertion changes state, and some builds remove assertions". Fix: "do the work on its own line, and assert on the result".
- Agent message: "this assertion changes state, so the code does something else when assertions are off, as they are in production". Agent fix: "do the assignment or the increment in its own statement, keep the result in a variable, and assert on the variable".

The fix is the book's: "Put executable statements on their own lines, assign the results to status variables, and test the status variables instead."

### Allow cases

The book names none. It keeps assertions for conditions that should never happen, so there's no case where an assertion should do the work.

**False alarms, named:**

- **An assignment to a local that only the same assertion reads,** such as `assert (n = parts.length) > 0 : n;`. Removing it changes nothing. The answer is the book's fix anyway: it costs one line, and the next person can't make it matter.
- **An assignment in a C# object initializer,** such as `Debug.Assert(new Order { Id = 1 }.Id == 1)` (ticket 5). The C# grammar gives `Id = 1` as an `assignment_expression`, so the pattern reads it as one. It sets a new object, so it changes no state that the program keeps, but a setter can do work. The answer is the book's fix: build the object on its own line.

**Missed, by design:**

- **A call that changes state:** `assert seen.add(id)`, `Debug.Assert(queue.TryDequeue(out var job))`, `assert it.next() != null`. This is the common form of the bug. Without the receiver's type, a method's name is a hint, not a fact: `BigDecimal.add` changes nothing, and `Set.add` does. A fixed list of names would make V3 a `flagged` rule, and every finding a guess (§ Questions for the maintainer, 13).
- `Assert(..)` after `using static System.Diagnostics.Debug;`, and other `Debug` calls (`Debug.WriteLine(i++)`), which Release builds remove too. The book is about assertions.
- All of Rust and TypeScript, above.

**Existing tools** (from general knowledge): SonarQube's S3346 ("expressions used in assert should be side-effect-free"); IntelliJ's inspection for an assertion with side effects; clippy's `debug_assert_with_mut_call`, in the nursery group, which uses types. Error Prone and Roslyn have none.

## The pack of each rule

[Rules for one language](language-rules.md) recommends its option (e), and this design follows it: one idea is one rule, a pack is chosen by its concern, not by language, and each rule names its languages, with a reason for each supported language it leaves out. No rule here has a twin in a second pack.

**The test.** A rule goes in `core` when both hold:

1. **Its concern is any program,** whatever the program talks to or is built for, and it needs nothing from the repository. This is the one sentence that every book-rules design uses: "`core` takes a rule whose subject is in most code of the languages it covers; a rule whose subject is one kind of system, such as a database, an HTTP server or a domain layer, goes in that system's pack." A rule about databases, a framework or one architecture fails this, which is the argument of [data access](data-access.md) for its own pack: in `core`, every other repository would meet the rule on trial, with a note on every run, for a rule that can never find anything there.
2. **Each supported language it leaves out has one of the reasons,** which its explanation gives. The four of [rules for one language](language-rules.md): the problem doesn't exist there; the language's compiler checks it by default; no source backs it there yet, and the language is then a candidate for a later language edition; or **a pattern there needs types**, because the problem exists but can't be told from correct code without the types of its expressions. V3 is the first rule that needs the fourth.

| Rule | 1. Any program | 2. Each language left out | Pack |
|---|---|---|---|
| S1 | Yes: any program can hold a secret | None left out | `core` |
| V1 | Yes: any program returns collections | Rust: the problem doesn't exist, as Rust has no `null` | `core` |
| V2 | Yes: any program can compare numbers | None left out | `core` |
| V3 | Yes: any program in a language with removable assertions can assert | TypeScript: the problem doesn't exist, as its assertions run in every build. Rust: a pattern there needs types | `core` |

**A `security` pack for S1** was weighed. It would let a repository take security rules as a group, and S1 would be its first. But the test above is about a rule's concern, and a secret can be in any program: that's `core`. A pack of one rule now, which a repository has to know to switch on, would leave S1 off in the repositories that most need it, the ones that switched on `core` and stopped there. If a security group is wanted later, it can be a pack of rules that, unlike S1, only some code needs.

**If language-rules.md is rejected,** `docs/foundations.md` keeps its one exception, the problem doesn't exist there. S1, V1 and V2 still pass, and so does V3's TypeScript gap. V3's Rust gap doesn't, so V3 then needs the fourth reason alone, or doesn't ship (question 12). Either way V3 is one rule in `core`.

**What `core` costs a repository.** Four editions, so four trial notes, each until someone moves `reviewed` on. A repository with no Java or C# meets V3's note for a rule that finds nothing there, and moves `reviewed` past it with the others in one edit, the cost language-rules.md accepts for its own rules. Other designs of the book-rules work may add to `core` at the same time, and an edition holds exactly one rule, so the number is given when a ticket merges (packs.md, "How an edition gets its number"). If these four land first, they're editions 3 to 6.

In a repository that reviewed `core` at edition 2, each runs **on trial**: at `report-only`, in the log, not printed, and named in the trial note on stderr. Then S1, V1 and V3 run at `required` and V2 at `flagged`, under the pack's ceiling. None needs configuration, so none has a "waiting" line. The trial proofs packs.md hands over are taken: C1 proved the trial through `proctor check` and `; on trial:` in `proctor packs`, and L2 the rule that rises when `reviewed` moves on.

### Forms are decided now

A rule that learns a new form later sends its findings at the rule's level, with no trial (packs.md, "The promise, exactly"). For S1, V1 and V3 that's `required`, so a form added later fails builds on upgrade. That's why the questions below ask about every form that could be added: S1's private key, header and fallback forms, V1's async wrappers, V2's zero, V3's calls. The same holds for the default test paths: the list may only grow.

## How we'll know it works

Through the built binary, as the other rules are tested:

1. **The example test passes** for each rule, in each language it has a pattern for: Java, TypeScript, TSX and C# for S1, V1 and V2; Java and C# for V3; Rust for S1 and V2. Each form in each table above has a marked line in `bad`, and removing a form from its YAML fails the test. The report shows one red run for each form.
2. **Near misses** in each `good` file:
   - S1: each of the eight placeholder kinds under a secret name, including `"accessToken"`, `"ApiKey"`, `"PASSWORD"`, `"Password"` and `"Required"`, and `{ password: 'Password' }` in a locale object; `passwordLabel`, `tokenType`, `apiKeyHeader`, `TOKEN_KEY`, `PASSWORD_ENV` with values that would be flagged; `credentials: 'include'`; an interpolated string, a concatenation, and `System.getenv("DB_PASSWORD")` (or the language's own) under a secret name; `process.env.API_KEY || ""`; `"${db.password}"`; a `BEGIN PUBLIC KEY` and a `BEGIN CERTIFICATE` string; a header constant and `replace(header, "")`; `"Bearer "` and `` `Bearer ${token}` ``; in Rust, a match inside `#[cfg(test)] mod tests`, inside `#[cfg(test)] #[allow(..)] mod tests`, and inside `#[test]` and `#[tokio::test]` functions. The good file also holds each filter-3 class (`"Jwt:SecretKey"`, `"@accessToken"`, `"refresh_token:"`, an OAuth URN, `"aws.s3.secret-key"`, `'Password:'`, `'Contraseña'`, `"N/A"`), each filter-5 reference (`"$DB_PASSWORD"`, `"$(DbPassword)"`, `"#{password}"`), the all-zero UUID, and a `Bearer` value as the `example` of an OpenAPI annotation. The bad file marks `"hunter2"`, a lower-case hex value, a camel-case value with a digit, an `||` and a `??` fallback, a Spring default, a PEM in a Java text block, a one-line PEM with escaped `\n` in every language, a `Bearer` value, and, in Rust, `#[cfg(not(test))] const API_KEY: &str = …`.
   - V1: a `return null` in a lambda and in an anonymous class inside a collection method; a nested function that returns `null` for its own non-collection type; a `@Nullable` method and a type-use `@Nullable List<T>`; C#'s `List<T>?`, `Task<List<T>?>` and `Task<List<T>>?`; TypeScript's `T[] | null` and `Promise<T[] | null>`; Java's `CompletableFuture<@Nullable List<T>>`; a method returning `Entry` or `User`; `return Collections.emptyList()` and `return []`.
   - V2: `x == 0.0` and each zero spelling; `x == 1`; `x === 3`; `x < 0.1`; C#'s `x == 1.5m`; TypeScript's `x === 0xE`; the same comparison in a comment and in a string.
   - V3: an assertion with `==` only; an assignment inside a lambda in the assertion; C#'s `Trace.Assert(i++ > 0)` and `Debug.Assert(x is Order o && o.Paid)`; `assert seen.add(id)`, which is missed by design, so a change that starts flagging it is noticed.
3. **`proctor check`** with each rule `required` on a copy of its bad examples reports every marked line with the rule's words, and exits 1.
4. **Test paths.** The same S1 bad file, copied under one path of each kind in the default table (`src/test/java/…`, `src/testFixtures/…`, `x.test.ts`, `x.stories.tsx`, `mocks/handlers.ts`, `Shop.UnitTests/…cs`, `Tests/…cs`, `tests/…rs`, `src/tests.rs`), gives no S1 finding, and other rules still run on it. A copy under `src/main/` gives every finding, and so do copies at names a test glob must not meet: `src/main/java/com/example/billing/Credit.java`, `Contest.java`, `Latest.java`, `src/latest/keys.ts` and `Contests/Keys.cs`. With `check.test-paths = ["spec/**"]`, a copy under `spec/` gives none and one under `src/test/` still gives none (the default stays). With `check.drop-test-paths = ["**/fixtures/**"]`, a copy under `fixtures/` gives every finding. A glob in `drop-test-paths` that isn't in the default list, and a bad glob in either key, exit 2 and name the key. Empty lists change nothing. An `allow` for S1 in a skipped file is an A3 finding.
5. **`proctor explain`** for each rule prints `pack: … (edition N); recommended level: …`. For S1 it also prints the `skips test code:` line with the default list, from the registry; the SARIF help holds the same line. V1's explanation says why Rust has no pattern, and V3's names TypeScript and Rust, each with its reason, as the test of language-rules.md for named languages checks. `proctor explain core` lists all four.
6. **The speed guard.** `tests/rule_speed.rs` asserts that every rule of a language gives a finding in that language's generated file. So each rule ticket adds its shape to the flagged units of that file, for each of its languages, as C1 did. The generated file is `src/Large.<extension>`, which no test path matches. S1's line uses a value that passes every filter, such as `"aaaa1111bbbb2222"`.
7. **proctor's own repository.** Each ticket moves `reviewed` in proctor's own `.proctor/config.toml` to its edition, as packs.md says. `proctor check` on proctor then finds nothing: proctor's Rust code has no S1 or V2 match today (checked with `git grep` by the author, 2026-12-26), and V1 and V3 have no Rust pattern.

## Turning them on

Nothing to do for `core`. A repository with `core` on gets all four on trial with the release that holds them, and a note that says so. Read the findings with `proctor check --include-report-only`, answer each S1 finding (§ What a trial means for S1), then move `reviewed` on. A repository whose test code isn't under the default paths adds it with `check.test-paths` first, and one whose production code sits under a default glob drops it with `check.drop-test-paths`. An older proctor stops on either key (an unknown key in `[check]` is an error), so upgrade proctor everywhere before setting either, and proctor's own repository sets one only after a release that knows it, for the reason packs.md gives. The release's changelog names the new note and the new keys as consumer impact.

## The work

| # | Ticket | Depends on |
|---|---|---|
| 1 | **Test paths.** The default list, `check.test-paths` (added to it) and `check.drop-test-paths` (taken from it, each entry a glob of the default list), and `skips_test_code` in `RuleSpec`, false for every existing rule. The globs compile through `paths::compile_globs`, so they mean exactly what `check.exclude` means (a leading `./`, `/` between folders, letter case as written). A test over `REGISTRY` compiles the default list, so a bad default is a defect in proctor, and fails if a boundary rule sets `skips_test_code`: a boundary rule reads imports across files and doesn't use it. `proctor explain` and the SARIF help print the line. The unknown-key error of `[check]` lists the new keys. Proved with a unit-test registry; S1 is the first real user | — |
| 2a | **S1, the named form**, in Rust, Java, TypeScript, TSX and C#: the places, the name test, the eight filters, the fallback form, `skips_test_code`, the Rust test attributes, examples, explanation, the next edition of `core`, the counts of § What S1 needs, tests 1 to 7 | 1 |
| 2b | **S1, the private key and header forms**, in all five, with their examples | 2a |
| 3 | **V1 `no-return-null-collection`**, in Java, TypeScript, TSX and C#, with its examples, its explanation, the next edition of `core` and its speed-guard lines, tests 1, 2, 3, 5, 6, 7 | — |
| 4 | **V2 `no-float-literal-equality`**, in Rust, Java, TypeScript, TSX and C#, likewise | — |
| 5 | **V3 `no-assertion-side-effects`**, in Java and C#, one rule in `core`, likewise; its explanation gives the reason for TypeScript and for Rust | the fourth reason ruled (question 12) |

2a and 2b are one rule and one edition. Both land before the same release, so no form of S1 reaches a repository later than the rule does. Their examples follow § The example files.

Tickets 2a, 3, 4 and 5 each take the next edition of `core` and move proctor's own `reviewed` on. So they merge one at a time: a second ticket that lands on the same edition fails the editions test after its rebase, and takes the next number.

The coordinator makes these edits when the design is accepted:

- **[Packs](packs.md).** The "Out" row and the "Not in this design" line for `no-config-secret-in-code` point here: it's S1, under the slug of question 6.
- **[Pattern rules](pattern-rules.md).** § Languages names V1 in Rust and V3 in TypeScript beside R7b in C# and C1 in Rust, and V3 in Rust under the fourth reason.
- **[The check engine](check-engine.md).** The `[check]` section gains `test-paths` and `drop-test-paths`, beside `exclude`: `exclude` skips a file for every rule, and the test paths say where test code is, for the rules that skip it. "For the implementer" gains `skips_test_code` in `RuleSpec`.
- **`docs/foundations.md`,** Scope rule 4: the list of what a repository configures gains "where its test code is".
- **`docs/foundations.md`,** "Rule and language decisions", the first bullet. One edit, made once, in the words that [rules for one language](language-rules.md) gives in its coordinator edits: its sentence of four reasons, and the `core` test. This design adds only the example of the fourth reason: "or a pattern there needs types, as for V3 in Rust". If language-rules.md is rejected, the sentence keeps only the first and the fourth reasons, and the `core` test.

## Not in this design

- **A secret passed to a logger** (the research's `no-sensitive-log`, from the architecture books). It's about where a secret goes, not where it's written. It needs its own word list and its own design.
- **Known key formats** under any name. Secret scanners own them.
- **V3's call form,** unless question 13 rules for it.
- **The weaker numeric candidates:** a floating-point loop counter and a float for money, both found weak by the research, and a `null` argument, found weak in the craft books.
- **Python forms** of all four. They wait for Python support.
- **Other rules reading the test paths.** Data access's D2 flags test code and the TypeScript rules' TS3 points to `check.exclude`. Whether they should read the same list is for those designs.

## Questions for the maintainer

**Ruled, 2026-12-26.** The maintainer took the recommended answer to each question, and named the new packs `database`, `complexity`, `http` and `domain-model`. The questions stay below as the record of what was asked. Nothing in this design is open.

1. **The codes.** The coordinator settles them across the five designs; S1 and V1 to V3 are working names.

2. **The pack of each rule.** Recommended: the test in § The pack of each rule, which follows option (e) of [rules for one language](language-rules.md), so all four in `core`, each one rule that names its languages. The other choices:
   - A `security` pack for S1. It leaves S1 off in every repository that switched on `core` alone, and it's a pack of one rule.
   - V2 in a pack of its own, since it found nothing on the monorepo. The test asks for a concern any program can have, not for findings on one repository, and a float comparison can be in any program.
   - V3 out of `core`: language-rules.md rejects language packs and their twin rules, and a pack of one rule for assertions would be a pack nobody knows to switch on. Its cost in `core` is one more trial note in a repository with no Java or C#.

3. **The levels.** A recommended level never changes after a rule ships, so this is the one time to choose.

   | Rule | Recommended | Why | The other choice |
   |---|---|---|---|
   | S1 | `required` | S1 runs in `proctor check` only. At `flagged`, pre-commit prints a pasted key and lets the commit through, and the key is in history. At `required`, pre-commit stops it. The cost is one `allow` for each false alarm, such as a key that is public by design, and § The problem expects few: one on the monorepo. It depends on § What S1 needs before it ships | `flagged`: no false alarm blocks a commit, and a key reaches history unless someone reads the output or runs `--strict` |
   | V1 | `required` | The shape is exact, both books say "never", and the fix is mechanical. A `null` that is meant is better said in the type, where V1 stops flagging it | `flagged`, if the monorepo's two "none given" findings are a common pattern rather than the smell |
   | V2 | `flagged` | A value that is set and never computed compares exactly with no harm, and a pattern can't tell | `report-only`, if the trial shows mostly sentinels |
   | V3 | `required` | It matches only assignments and increments, and every one is a real difference between builds | `flagged` |

4. **What a trial means for S1.** The one-in-ten bar needs true findings, and a clean repository has none. Recommended: for S1, a trial is to answer each finding (§ What a trial means for S1), and the maintainer judges the count of answers, not a ratio. The other choice: keep the bar, which keeps S1 at `report-only` in every clean repository for good.

5. **Should S1 wait for the post-edit hook?** Checking as the agent works isn't designed yet. Recommended: no. Pre-commit at `required` is what keeps a key out of history, and that exists now. When the hook is designed, S1 runs in it with no change, and tells the agent at the edit. The other choice: ship S1 with or after that design, so its first users see it in the edit. That delays the part that stops the commit.

6. **S1's slug: `no-hardcoded-secret` or `no-config-secret-in-code`?** [Packs](packs.md) named this candidate `no-config-secret-in-code` and set it aside for "its own argued design (a word list, placeholder values, test paths)", which this is. Recommended: `no-hardcoded-secret`. It says what is found, and "config" reads as a configuration file, which S1 doesn't read.

7. **Test code: one repository list?** Recommended: proctor's default list, plus `check.test-paths`, minus `check.drop-test-paths`, and a rule that says whether it skips test code (ticket 1). Adding keeps the repository on the default list as it grows; dropping is by name, and a name not in the default list is an error. 63 of the 80 plain matches on the monorepo are in test code and 11 more in stories, all fake, and no value filter tells a fake key from a real one. A list nobody can change will be wrong somewhere: a production folder named `fixtures`, a test convention not on the list. The cost: two new keys in `[check]`, which an older proctor refuses, and a real key pasted into a test isn't found. The other choices:
   - One key that replaces the default list. Simpler, but a repository that adds one convention copies the whole default and stops getting what it gains later.
   - The fixed list inside S1, with no key. Smaller, and wrong with no recourse except an `allow` per value or `check.exclude`, which turns every rule off there.
   - No skip at all. On the monorepo that's more than 60 `allow` comments, or no rule at all in its tests.
   - A per-rule exclude in `[rules]` (`no-hardcoded-secret = { level = "required", exclude = [...] }`). A new shape of `[rules]` line, and each later rule that skips tests would need its own copy of the list.

8. **S1's filters and forms.** Recommended: the word list, the eight filters, the fallback, private key and header forms, as above. Filter 3 asks a value to hold a digit inside a word or a symbol outside its separators, which removes names, labels, property, configuration and storage keys and URNs in any case and script, at the cost of a secret of letters only. The other choices: a length floor (no value under 8 characters), which drops `"abc-1"` but also a short real password; an entropy test, which is what secret scanners do and would make S1 a second, weaker scanner; or leaving the private key and header forms to the scanners. And one about the work: if 2a is too large for one ticket, may the named form land one language at a time, all before one release? Recommended: yes, as long as no release holds part of it.

9. **Should S1 hide the value in the lines it quotes?** `full` and `agent` quote the line, so an orchestrator gate that runs `proctor check --format agent` on a person's code sends that person's secret to the agent. Recommended: no. The agent works in the same repository, where it can read the file, so the quote shows it nothing it can't already read, and `concise`, the format CI gets when piped, quotes no code. The other choice: the formats print S1's literal as `"…"`. It's a new engine feature, a field of the rule that every format reads, for a value that is already in the working tree.

10. **V1 and async wrappers.** Recommended: in, with a declared "none" inside the wrapper exempt. `return null` from a method declared `Task<List<T>>`, `CompletableFuture<List<T>>` or `Promise<T[]>` hands the caller a null collection or a null wrapper, and either crashes one step later. At `required`, a form added later fails builds on upgrade, so it's now or never. The other choice: leave it out, and accept the miss.

11. **V2 and zero.** Recommended: never flag a literal whose digits are all zero. `x == 0.0` before a division is routine, and so is a check for a value that was set to zero. The books name no exception, so this is proctor's choice. The other choices: flag zero too, as the books would; or also skip whole numbers (`1.0`, `100.0`), which a double holds exactly. A computed value still misses them, and `scale == 1.0` is the false alarm V2 already names, so that would skip real bugs to save `allow` comments.

12. **V3's Rust gap: a fourth reason, "a pattern there needs types"?** The problem exists in Rust, the compiler doesn't check it, and *Code Complete*'s rule isn't about one language, so none of language-rules.md's three reasons fits. Its common Rust form is a `&mut self` call, which needs the receiver's type, and an assignment can only sit in a macro's tokens. Recommended: add the fourth reason, in the one sentence of § The work that both designs use, whether language-rules.md is accepted or not. The other choices:
    - In Rust, flag `debug_assert!` whose tokens call a method from a fixed list of the standard library's mutating methods (`insert`, `remove`, `push`, `pop`, `take`, `next`, `clear`, `drain`). In the standard library each takes `&mut self`, so the guess is good there, and wrong for a type of one's own with the same name.
    - Drop V3. It found nothing on the monorepo, which has no Java `assert` at all.

13. **V3 and calls that change state.** Recommended: leave them out. They're the common form of the bug, but without types the name of a method is a guess, and V3 at `required` would fail builds on guesses. If they're wanted, they belong in a rule of their own at `flagged`, with its own edition and trial. The other choice: add a fixed list of names to V3 now, and make V3 `flagged`.
