// Code that R7b no-call-without-timeout must leave alone. This file is test
// data: it is not compiled.

use std::time::Duration;

use reqwest::{Client, Url};

fn a_builder_with_a_timeout() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("example-agent")
        .timeout(Duration::from_secs(10))
        .build()
}

fn a_client_builder_with_a_timeout() -> reqwest::Result<reqwest::Client> {
    reqwest::ClientBuilder::new()
        .connect_timeout(Duration::from_secs(2))
        .timeout(Duration::from_secs(10))
        .build()
}

fn an_imported_builder_with_a_timeout() -> reqwest::Result<Client> {
    Client::builder().timeout(Duration::from_secs(10)).build()
}

fn an_imported_client_builder_with_a_timeout() -> reqwest::Result<Client> {
    ClientBuilder::new().timeout(Duration::from_secs(10)).build()
}

// The blocking client has a default timeout of 30 seconds.
fn a_blocking_call(url: Url) -> reqwest::Result<String> {
    reqwest::blocking::get(url)?.text()
}

fn a_blocking_client() -> reqwest::blocking::Client {
    reqwest::blocking::Client::new()
}

fn a_blocking_builder() -> reqwest::Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder().build()
}

// The same, with a leading `::`.
fn paths_from_the_crate_root(url: Url) -> reqwest::Result<reqwest::Client> {
    let _ = ::reqwest::blocking::get(url)?;
    let _ = ::reqwest::blocking::Client::new();
    ::reqwest::Client::builder().timeout(Duration::from_secs(10)).build()
}

// A request on a client sets its own timeout. The client is built elsewhere.
async fn a_request_with_a_timeout(client: &Client, url: Url) -> reqwest::Result<String> {
    client
        .get(url)
        .timeout(Duration::from_secs(5))
        .send()
        .await?
        .text()
        .await
}

// Other types and other functions with the same last names.
fn other_names(url: Url) -> Pool {
    let _ = other::get(url);
    let _ = other::Client::new();
    let _ = Builder::new();
    Pool::new()
}
