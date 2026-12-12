# no-call-without-timeout (R7b)

An HTTP client or call has no timeout, and its library waits for a reply forever.

## What it catches

The rule flags an HTTP call only where the library's own default is to wait with no limit at all. A long default is still a limit, so it isn't flagged.

In Rust, with `reqwest`'s async client, whose default is no timeout:

- `reqwest::get(..)`, `reqwest::Client::new()` and `reqwest::Client::default()`;
- a `reqwest::Client::builder()` or `reqwest::ClientBuilder::new()` chain with no `.timeout(..)`. A `.connect_timeout(..)` limits only the time to open a connection, not the wait for a reply;
- each of these paths written from the crate root, such as `::reqwest::Client::new()`;
- `Client::new()`, `Client::default()`, `Client::builder()` and `ClientBuilder::new()` without the `reqwest::` prefix, in a file whose `use` lines import `reqwest::Client` or `reqwest::ClientBuilder`, alone or in a group such as `use reqwest::{Client, Url};`.

Nothing under `reqwest::blocking` is flagged: the blocking client has a default timeout of 30 seconds.

In Java, with `java.net.http`: an `HttpRequest.newBuilder(..)` chain that reaches `.build()` with no `.timeout(..)`, also when the class is written with its package name, `java.net.http.HttpRequest`. A request with no timeout waits forever for its reply. `HttpClient` itself isn't flagged: it has no reply timeout, only `connectTimeout`, which limits opening a connection.

In TypeScript and TSX, with `axios`, in a file that imports it as `import axios from "axios"`, `import axios = require("axios")` or `const axios = require("axios")`. axios's default `timeout` is `0`, which means none.

- These calls with no config: `axios.create()`, `axios(url)`, `axios.get`, `delete`, `head` and `options` with only a URL, and `axios.post`, `put` and `patch` with no third argument. The second argument of `post`, `put` and `patch` is the request body, not a config, so `axios.post(url, { timeout: 5 })` is flagged.
- These calls when their config is an object written out in place with no `timeout` key: `axios.create(config)`, `axios(config)`, the second argument of `axios(url, config)`, `axios.request(config)`, the second argument of `get`, `delete`, `head` and `options`, and the third argument of `post`, `put` and `patch`.

`fetch` isn't flagged: in Node its default limits are 300 seconds, and its defaults depend on where the code runs.

In C#, nothing is flagged, and the rule has no C# pattern. `HttpClient.Timeout` defaults to 100 seconds, so the problem this rule checks for doesn't exist there.

## Why it matters

A call with no timeout works in a demo and in every test. When the other service stops answering, the call waits for a reply that never comes, and so does everything that waits for the call. One slow service then stalls every caller. Michael Nygard's *Release It!* makes timeouts one of its core stability patterns for this reason.

## Recommended level

`required`: a call that can wait forever should fail the build.

proctor never turns a rule on by itself. Run the rule as `report-only` for about a week first, read the log, and move it to `required` only if false alarms are rare: fewer than one in ten findings.

## False alarms, and how to answer them

- **A Rust client built with no timeout, where every request sets its own** (`client.get(url).timeout(d)`). The rule flags the place where the client is built. Answer: an `allow` comment on the client, with the reason.
- **A builder kept in a variable, with `.timeout(..)` set in a later statement.** The rule reads one chain only. Answer: chain the `.timeout(..)` call onto the builder.
- **An axios setup that sets `axios.defaults.timeout` once.** The rule flags every call. Answer: make an instance with `const api = axios.create({ timeout })`, and call `api`.
- **An axios config kept in a variable and passed as the only argument**, as in `axios(options)`. It looks the same as `axios(url)`, so it's flagged. Answer: write the config out in place, or call an instance from `axios.create({ timeout })`.

## What it misses

- **An axios config that's a variable, or that holds a spread** (`{ ...options }`), where the call takes a config: the only argument of `create` and `request`, the second argument of `axios(url, config)`, `get`, `delete`, `head` and `options`, and the third argument of `post`, `put` and `patch`. The rule can't read it, so it isn't flagged. A variable as the only argument of `axios(..)` is the exception: it's flagged, as the false alarms above say. Answer: write the config out in place, so the rule can check it.
- **A call with a spread argument**, such as `axios.get(...args)`. The spread can hold a config, so the rule can't read the call, and it isn't flagged. Answer: write the arguments out.
- **Calls on an instance from `axios.create`.** The rule checks the `create` call instead. Answer: give `create` a `timeout`.
- **An import under another name**, such as `import http from "axios"` or `use reqwest::Client as Http;`. Answer: import the library under its own name.
- **A Java request builder kept in a variable.** Its chain doesn't reach `.build()`, so the rule can't see whether a later statement sets a timeout. Answer: build the request in one chain.
- **Code inside a Rust macro call**, such as `tokio::select! { .. }`. The rule doesn't see inside a macro. Answer: review such code by eye.
- **Other HTTP libraries**: Java's OkHttp, Apache HttpClient or Spring's `RestTemplate`; Node's `got` or `node-fetch`; Rust's `ureq` or `hyper`. They aren't covered yet. Answer: check their timeouts by eye.

## Bad

```rust
let client = reqwest::Client::new();
```

```java
HttpRequest request = HttpRequest.newBuilder(uri).build();
```

```typescript
const response = await axios.get(url);
```

## Good

```rust
let client = reqwest::Client::builder()
    .timeout(Duration::from_secs(10))
    .build()?;
```

```java
HttpRequest request = HttpRequest.newBuilder(uri)
    .timeout(Duration.ofSeconds(10))
    .build();
```

```typescript
const response = await axios.get(url, { timeout: 10_000 });
```

## The fix

Give it a timeout.
