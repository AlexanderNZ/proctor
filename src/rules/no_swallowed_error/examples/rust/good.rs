// Code that R1 no-swallowed-error must leave alone. This file is test data: it
// is not compiled.

use std::fs;

fn returns_the_error(charge: Charge) -> Result<Receipt, RefundError> {
    let receipt = charge.refund()?;
    Ok(receipt)
}

fn handles_the_error(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => format!("cannot read {path}: {error}"),
    }
}

fn logs_and_returns_the_error(path: &str) -> Result<Vec<u8>, std::io::Error> {
    match fs::read(path) {
        Ok(bytes) => Ok(bytes),
        Err(error) => {
            log::warn!("cannot read {path}: {error}");
            Err(error)
        }
    }
}

fn logs_and_stops(queue: &Queue, job: Job) {
    if let Err(error) = queue.push(job) {
        eprintln!("the job is lost: {error}");
        std::process::exit(1);
    }
}

fn ignores_on_purpose(path: &str) {
    // `let _ =` says "ignored on purpose"; whether that is allowed is R2.
    let _ = fs::remove_file(path);
}

fn keeps_the_option(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok();
    text.map(|t| t.trim().to_owned())
}

fn returns_the_option(path: &str) -> Option<String> {
    fs::read_to_string(path).ok()
}

fn passes_the_option_on(path: &str) -> Option<usize> {
    let size = fs::read_to_string(path).ok()?.len();
    Some(size)
}

fn empty_arms_that_are_not_errors(input: Option<u32>, result: Result<u32, String>) {
    match input {
        Some(_) => {}
        None => (),
    }
    match result {
        Ok(_) => {}
        Err(message) => panic!("{message}"),
    }
    if let Ok(_) = result {}
}

fn handles_the_error_after_a_print(path: &str) -> u32 {
    if let Err(error) = fs::remove_file(path) {
        println!("cannot remove {path}: {error}");
        return 1;
    }
    0
}
