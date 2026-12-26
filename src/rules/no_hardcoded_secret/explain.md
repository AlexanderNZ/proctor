# no-hardcoded-secret (C15)

A secret is written in the code, so everyone who can read the code can read the secret.

## What it catches

A secret written as a string literal, in one of three forms:

1. **The named form:** a name that says secret is given a string that looks like a value.
2. **The private key form:** a string literal that holds a whole PEM private key, under any name.
3. **The header form:** a string literal that is an `Authorization` value with its credential, under any name.

The finding starts at the string literal, so an `allow` goes on the line above it. The finding shows the line, so it shows the value; the log, `jsonl` and SARIF hold a hash of the value, never the value.

### The named form

**When a name says secret.** The name is split into words at `_`, `-` and `.`, and where a capital follows a small letter or a digit. Case does not count. The name says secret when its last word is `password`, `passwd`, `pwd`, `passphrase`, `secret`, `token` or `apikey`, or its last two words are `api key`, `access key`, `private key`, `secret key`, `signing key` or `encryption key`. The last word does the work: `dbPassword` is a password and `passwordLabel` is a label. For a member such as `this.password` or `config.db.password`, the name is the last part.

| Says secret | Does not |
|---|---|
| `password`, `dbPassword`, `DB_PASSWORD`, `adminPwd` | `passwordLabel`, `passwordField`, `PASSWORD_MIN_LENGTH` |
| `apiKey`, `API_KEY`, `stripeSecretKey`, `signing_key` | `apiKeyHeader`, `keyId`, `TOKEN_KEY`, `cacheKey` |
| `accessToken`, `githubToken`, `clientSecret` | `tokenType`, `tokenUrl`, `secretName`, `PASSWORD_ENV` |

`credentials` and `key` alone are not in the list: `credentials` is the fetch option of every browser codebase, and `key` is far more often a map key, a cache key or a translation key than a secret.

**Where a name gets a value.**

| Language | A string literal is flagged when it is given to |
|---|---|
| Java | a field, a constant or a local; an assignment, also to `this.x` or `config.x`; an annotation element (`@DataSourceDefinition(password = "…")`); a setter `setX("…")` with one argument |
| C# | a field, a constant or a local; a property initialiser (`{ get; set; } = "…"`); an assignment, also inside an object initialiser (`new Options { ApiKey = "…" }`); a named argument (`password: "…"`); an attribute argument (`Password = "…"`); a parameter default; a setter `SetX("…")` with one argument |
| TypeScript and TSX | a `const`, `let` or `var`; a class field; an assignment, also to a member, and `||=` and `??=`; an object literal key, a name or a string (`{ apiKey: "…" }`, `{ "api-key": "…" }`); a parameter default, and a default in a destructuring pattern; a JSX attribute in TSX (`<Map apiKey="…" />`, also `apiKey={"…"}`); a setter `setX("…")` with one argument |
| Rust | a `let`, a `const` or a `static`; a field of a struct expression (`Config { password: "…".into() }`); an assignment, also to a field; a setter `set_x("…")` with one argument |

**The value** is a string literal: Java's `"…"` and text blocks; C#'s `"…"`, `@"…"` and raw `"""…"""`; TypeScript's `'…'`, `"…"` and a template with no `${}`; Rust's `"…"` and raw `r"…"` and `r#"…"#`. It may be wrapped once in the call that turns the literal into the type that the name holds: Rust's `"…".to_string()`, `.to_owned()`, `.into()` and `String::from("…")`; Java's `"…".toCharArray()` and `"…".getBytes(..)`; C#'s `"…".ToCharArray()`.

**A fallback is a value too.** An agent that can not find where a key comes from often pastes one in, as the fallback of an environment read. So the literal on the right of `||` or `??` counts, whatever is on the left: `const apiKey = process.env.API_KEY || "…"`, `var key = config["ApiKey"] ?? "…"`. So does the default of Java's `getOrDefault(name, "…")` and `orElse("…")`, of C#'s `GetValueOrDefault(name, "…")`, and of Rust's `unwrap_or("…")` and `unwrap_or_else(|_| "…".into())`. A Spring placeholder with a default, `"${db.password:…}"`, is a fallback too. The finding starts at that literal.

An interpolated string, a concatenation, a `+` of two literals and any other call are not a literal, so they are not flagged.

**When a value is a placeholder.** The value is read as its text inside the quotes. It is not flagged when it:

1. has no letter or digit: `""`, `"   "`, `"****"`;
2. holds a space: a label, a message or a prompt (`"Enter the password again"`);
3. is a name, a key or a label: only letters and the separators `_`, `-`, `.`, `:`, `@` and `/`, with at most one `*` at the end, in any case and script (`"Password"`, `"accessToken"`, `"Contraseña"`, `"Password:"`, `"N/A"`, `"password.required"`, `"Jwt:SecretKey"`, `"@accessToken"`, `"refresh_token:"`, an OAuth URN). A digit counts only at the end of a word, in a value whose words are joined by `.` or `:` (`oauth2` and `s3` in a property name). So `"hunter2"` is flagged;
4. is the name of an environment variable: capitals, digits and `_`, with at least one `_` (`"DB_PASSWORD"`);
5. is a placeholder wrapper or a variable reference with nothing in it but a name: `<…>`, `{…}`, `{{…}}`, `%…%`, `#{…}`, `$(…)`, `$NAME`, and `${…}` with no default or an empty one;
6. is made of one filler: only `x`s, or only `0`s and `-`;
7. has a value word that says it is not real, in any case: `test`, `tests`, `fake`, `dummy`, `example`, `sample`, `placeholder`, `changeme`, `mock`, `stub`, `redacted`, `your`;
8. is a URL with no `@` in it, or a path (`"/oauth/token"`).

A value that passes all eight is flagged: `"hunter2"`, a lower-case hex value, a mixed-case random string.

These eight filters are for the named form only. The two forms below read the literal as it is, under any name.

### The private key form

A string literal, under any name or none, that holds a `-----BEGIN … PRIVATE KEY-----` line, then at least one line of key, then an `-----END … PRIVATE KEY-----` line, on any lines of the literal. A line break is a real one or an escaped one: `\n` and `\r\n` written inside the literal count, so the one-line key of a service-account file, `"-----BEGIN PRIVATE KEY-----\n…\n-----END PRIVATE KEY-----\n"`, is a finding in every language, and so is a Java text block, a C# raw string, a TypeScript template with no `${}` and a Rust string over several lines. `RSA`, `EC`, `OPENSSH`, `ENCRYPTED` and a bare `PRIVATE KEY` all count.

A header alone is not a finding: `const PEM_HEADER = "-----BEGIN RSA PRIVATE KEY-----"` and `pem.replace("-----BEGIN PRIVATE KEY-----", "")` are how code that reads a key from the environment strips it. A header and a footer with no line of key between them are not a finding. A public key or a certificate (`BEGIN PUBLIC KEY`, `BEGIN CERTIFICATE`) is not a private key. A key that is split over several concatenated literals is not found.

### The header form

A string literal, under any name or none, that is `Bearer ` or `Basic ` (in any case) followed by a credential: at least 16 characters from `A-Z a-z 0-9 . _ ~ + / - =`, with at least one letter and one digit. Filters 6 and 7 apply to the credential, so `"Bearer your-aaaa1111bbbb2222"` and `"Bearer sample-aaaa1111bbbb2222"` are not a finding. `"Bearer "` alone, `` `Bearer ${token}` `` and `"Bearer <token>"` are not a finding either.

A literal that is the value of a key, an annotation element or a named argument called `example` or `examples` is not a finding: it documents a sample header, as in Springdoc's `@Parameter(name = "Authorization", example = "Bearer …")` or NestJS's `@ApiHeader({ example: 'Bearer …' })`. The same holds for a C# attribute argument or object initialiser element, for a Rust field called `example` and for `example = ".."` in the tokens of a Rust attribute. The name is read in any case in C# and in lower case elsewhere.

## Test code is skipped

Test code is where fake secrets live, and no filter can tell a fake key in a test from a real one. So this rule does not run on a file under a test path. Other rules still run there. The list of test paths is on the `skips test code` line above. A repository adds its own conventions with `check.test-paths` and takes a wrong glob away with `check.drop-test-paths`.

In Rust, the rule also skips a match inside an item that has a test attribute among all the attributes and doc comments before it: `#[test]`; a `cfg` whose predicate holds `test` outside any `not(…)` (`#[cfg(test)]`, `#[cfg(all(test, unix))]`, but not `#[cfg(not(test))]`, which marks code that exists only outside tests); an attribute whose path ends in `test` (`#[tokio::test]`); `#[rstest]`; and `#[test_case(..)]`.

An `allow` for this rule in a skipped file suppresses nothing, so it is an A3 finding, as any stale `allow` is.

The skip holds for all three forms. The rule is for Rust, Java, TypeScript (and TSX) and C#. It leaves out no language.

## Why it matters

*Secure by Design* (Sawano and others), section 10.2.1, "Don't put environment configuration in code": "But from a security perspective, it's a disaster, because placing credentials in code makes them more or less public." And section 10.2: "Secrets should be provided at runtime, and the responsibility for managing them should rest with a limited set of people, not everyone with access to the codebase."

Secret scanners such as gitleaks and detect-secrets find keys in the formats they know, and strings that look random. This rule checks by name, so it finds a secret in no known format, in the same `proctor check` that runs the other rules. It does not replace a scanner of history.

## False alarms and what to do

- **A key that is public by design.** A browser analytics project key, a payment provider's client token, a web app's map or Firebase `apiKey`. They ship to every browser, under names that say key or token. Answer: an `allow` that says it is public, or read it from the build's environment like any other setting.
- **A word that means something else here.** A share code or an invitation code called a token, a lexer's token. Answer: a name that says what it is (`shareCode`), or an `allow`.
- **Fake values outside the test paths:** a seed script, a demo, a local development default, a Spring placeholder's default. Answer: an `allow` that says so, a placeholder from the list above, or a glob in `check.test-paths` for a folder of them.
- **A header or a key of a test account or a sample, outside the test paths:** a demo, a documentation snippet, a seed script. Answer: an `allow` that says so, or a glob in `check.test-paths` for the folder.
- **A local development default that is meant to be in the code,** such as the password of a database in a throwaway container. Answer: an `allow` with that reason. It reads as a secret to anyone who copies the code to production, so it should say why it is not one.

## What it misses, by design

- A secret under a name that the list does not hold (`dbPass`, `auth`, `pin`, `credentials`, `conn`), or in a connection string (`"postgres://user:pass@host"`) under a name that is not secret.
- A secret made only of letters and the separators of filter 3, with no digit inside a word (`"letmein"`, `"SuperSecret"`, `"correct-horse-battery-staple"`): filter 3 reads it as a name.
- A secret with a placeholder word in it: a payment provider's test-mode key (`sk_test_…`) has `test`.
- A secret passed by position (`getConnection(url, "sa", "…")`), or compared rather than stored (`if (password.equals("…"))`).
- A secret given to a builder method named after it (`.password("…")`): a method name can not tell a builder from a lookup, as `getToken("user-1")` takes a key, not a value.
- A known key format under any name (`AKIA…`, `ghp_…`, `xoxb-…`). Secret scanners keep those lists current.
- Test code, by the skip, including a real key pasted into a test. A production folder named `fixtures` or `e2e` is skipped too, until the repository names that glob in `check.drop-test-paths`.
- A key in a file that proctor does not read: `.env`, `application.yml`, a `.pem` file.
- A byte string in Rust (`b"…"`), and a C# interpolated string.
- A PEM key split over several concatenated literals, and a PGP key block (`BEGIN PGP PRIVATE KEY BLOCK`).
- A credential in a header that is not `Bearer` or `Basic` (`Token …`, `ApiKey …`, `Digest …`), and an `Authorization` value built from parts.

## What a trial means for this rule

In a repository that is clean, this rule has no true finding to set against a false one, so a ratio of false alarms means nothing. A trial means: read each finding, and answer it. A fix, and a rotated key, if it is real; an `allow` that says why if it is not; a placeholder or a better name if that is clearer. When every finding has an answer, move `reviewed` on.

## Bad

```java
class PaymentClient {
    private static final String DB_PASSWORD = "hunter2";
    private final String apiKey = settings.getOrDefault("api.key", "aaaa1111bbbb2222");
}
```

## Good

```java
class PaymentClient {
    private static final String DB_PASSWORD_ENV = "DB_PASSWORD";
    private final String dbPassword = System.getenv(DB_PASSWORD_ENV);
    private final String passwordLabel = "Password";
}
```

## The fix

Read the secret at runtime, from the environment or a secret store, and write no value in the code as a fallback. If the value is not a secret, such as a placeholder or a key that is public by design, say why in an `allow` comment above it.
