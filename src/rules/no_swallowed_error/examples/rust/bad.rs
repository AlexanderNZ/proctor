// Code that R1 no-swallowed-error must catch. Each line that it must flag ends
// with the expect marker. This file is test data: it is not compiled.

use std::fs;

fn empty_err_arm(charge: Charge) {
    match charge.refund() {
        Ok(receipt) => send(receipt),
        Err(_) => {} // proctor: expect
    }
}

fn unit_err_arm(path: &str) {
    match fs::remove_file(path) {
        Ok(()) => {}
        Err(_) => (), // proctor: expect
    }
}

fn err_arm_over_three_lines_with_a_comment(path: &str) {
    match fs::read_to_string(path) {
        Ok(text) => show(&text),
        Err(error) => { // proctor: expect
            // The file is optional.
        }
    }
}

fn err_arm_among_many(input: &str) -> u32 {
    match input.parse::<u32>() {
        Ok(0) => 1,
        Ok(n) => n,
        Err(e) if input.is_empty() => {} // proctor: expect
        Err(_) => 0,
    }
}

fn qualified_err_arm(result: Result<u32, String>) {
    match result {
        Result::Ok(n) => use_it(n),
        Result::Err(_) => {} // proctor: expect
    }
}

fn empty_if_let_err(cache: &mut Cache, key: &str) {
    if let Err(_) = cache.remove(key) {} // proctor: expect
}

fn empty_if_let_err_with_an_else(cache: &mut Cache, key: &str) {
    if let Err(_) = cache.remove(key) { // proctor: expect
    } else {
        cache.compact();
    }
}

fn err_arm_that_only_prints(path: &str) {
    match fs::read(path) {
        Ok(bytes) => store(bytes),
        Err(error) => println!("cannot read {path}: {error}"), // proctor: expect
    }
}

fn err_arm_that_only_prints_to_stderr(path: &str) {
    match fs::read(path) {
        Ok(bytes) => store(bytes),
        Err(error) => { // proctor: expect
            eprintln!("cannot read {path}: {error}");
        }
    }
}

fn err_arm_that_only_logs(path: &str) {
    match fs::read(path) {
        Ok(bytes) => store(bytes),
        Err(error) => { // proctor: expect
            log::warn!("cannot read {path}: {error}");
            log::debug!("the cache stays cold");
        }
    }
}

fn if_let_err_that_only_traces(queue: &Queue, job: Job) {
    if let Err(error) = queue.push(job) { // proctor: expect
        // Retrying is someone else's job.
        tracing::error!(%error, "the job is lost");
    }
}

fn if_let_err_that_only_logs_its_last_expression(queue: &Queue, job: Job) {
    if let Err(error) = queue.push(job) { // proctor: expect
        log::error!("the job is lost: {error}")
    }
}

fn ok_on_its_own_line(path: &str) {
    fs::remove_file(path).ok(); // proctor: expect
}

fn ok_at_the_end_of_a_chain(dir: &str) {
    fs::read_dir(dir) // proctor: expect
        .and_then(|mut entries| entries.next().transpose())
        .ok();
}
