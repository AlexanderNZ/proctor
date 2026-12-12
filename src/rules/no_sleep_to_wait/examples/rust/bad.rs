// Code that F7 no-sleep-to-wait must flag. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.
//
// The bare `sleep(..)` calls are flagged because the `use` lines below import a
// `sleep` function.

use std::thread;
use std::thread::sleep;
use std::time::Duration;

fn waits_with_the_full_path() {
    std::thread::sleep(Duration::from_secs(2)); // proctor: expect
}

fn waits_with_the_thread_path() {
    thread::sleep(Duration::from_millis(500)); // proctor: expect
}

async fn waits_with_tokio() {
    tokio::time::sleep(Duration::from_secs(1)).await; // proctor: expect
}

async fn waits_with_async_std() {
    async_std::task::sleep(Duration::from_secs(1)).await; // proctor: expect
}

fn waits_with_the_imported_name() {
    sleep(Duration::from_secs(1)); // proctor: expect
}

fn polls_until_the_server_is_up() {
    while !server_is_up() {
        thread::sleep(Duration::from_millis(100)); // proctor: expect
    }
}

fn starts_on_the_first_line_of_a_long_call() {
    std::thread::sleep( // proctor: expect
        Duration::from_secs(2),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_waits_for_the_server_to_start() {
        start_server();
        thread::sleep(Duration::from_secs(3)); // proctor: expect
        assert!(server_is_up());
    }
}
