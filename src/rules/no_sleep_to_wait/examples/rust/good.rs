// Code that F7 no-sleep-to-wait must leave alone. This file is test data: it is
// not compiled.
//
// It has no `use` line that imports a `sleep` function, so the bare `sleep(..)`
// below is a function of this file, not a pause.

use std::sync::mpsc::Receiver;
use std::time::Duration;

fn sleep(label: &str) {
    println!("{label} is a name in this file, not a pause");
}

fn a_bare_sleep_with_no_matching_import() {
    sleep("worker");
}

async fn gives_up_after_a_limit(work: Work) -> Result<Reply, Elapsed> {
    tokio::time::timeout(Duration::from_secs(5), work).await
}

fn waits_for_the_signal(ready: Receiver<()>) {
    ready.recv().unwrap();
}

fn waits_for_the_signal_with_a_limit(ready: Receiver<()>) -> bool {
    ready.recv_timeout(Duration::from_secs(5)).is_ok()
}

fn a_method_that_is_named_sleep(limiter: &RateLimiter) {
    limiter.sleep();
}

fn mentions_a_pause_in_text() -> &'static str {
    // thread::sleep(Duration::from_secs(1)) is only a comment here.
    "std::thread::sleep(Duration::from_secs(1)) is only text here"
}
