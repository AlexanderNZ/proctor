// Code that R7b no-call-without-timeout must catch: an async reqwest client
// or call with no time limit. Each line that it must flag ends with the expect
// marker. This file is test data: it is not compiled.

use std::time::Duration;

// A grouped import makes the names without the `reqwest::` prefix count.
use reqwest::{Client, Url};

async fn one_call(url: Url) -> reqwest::Result<String> {
    reqwest::get(url).await?.text().await // proctor: expect
}

fn a_new_client() -> reqwest::Client {
    reqwest::Client::new() // proctor: expect
}

fn a_default_client() -> reqwest::Client {
    reqwest::Client::default() // proctor: expect
}

fn a_builder_with_no_timeout() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder() // proctor: expect
        .user_agent("example-agent")
        .build()
}

// `connect_timeout` limits only the time to open a connection, not the wait
// for a reply.
fn a_client_builder_with_only_a_connect_timeout() -> reqwest::Result<reqwest::Client> {
    reqwest::ClientBuilder::new() // proctor: expect
        .connect_timeout(Duration::from_secs(5))
        .build()
}

// A builder kept in a variable, with the timeout set in a later statement.
fn a_builder_in_a_variable() -> reqwest::Result<reqwest::Client> {
    let builder = reqwest::Client::builder(); // proctor: expect
    builder.timeout(Duration::from_secs(5)).build()
}

fn an_imported_new_client() -> Client {
    Client::new() // proctor: expect
}

fn an_imported_default_client() -> Client {
    Client::default() // proctor: expect
}

fn an_imported_builder_with_no_timeout() -> reqwest::Result<Client> {
    Client::builder().build() // proctor: expect
}

fn an_imported_client_builder_with_no_timeout() -> reqwest::Result<Client> {
    ClientBuilder::new().build() // proctor: expect
}

// The client is built in an argument of a call that has a timeout. That
// timeout is not part of the chain that builds the client.
fn a_timeout_on_another_call() -> Pool {
    Pool::register(Client::builder().build()) // proctor: expect
        .timeout(Duration::from_secs(5))
}

// The paths written from the crate root, with a leading `::`.
async fn paths_from_the_crate_root(url: Url) -> reqwest::Result<()> {
    ::reqwest::get(url).await?; // proctor: expect
    let _ = ::reqwest::Client::new(); // proctor: expect
    let _ = ::reqwest::Client::default(); // proctor: expect
    let _ = ::reqwest::Client::builder().build()?; // proctor: expect
    let _ = ::reqwest::ClientBuilder::new().build()?; // proctor: expect
    Ok(())
}
