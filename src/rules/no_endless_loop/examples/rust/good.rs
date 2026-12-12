// Code that R7a no-endless-loop must leave alone. This file is test data: it is not compiled.
//
// `while !done` can run forever too, but a pattern cannot tell: the rule misses it by design.
// It is here so that a change that starts to flag it is noticed.

fn a_bounded_for() {
    for attempt in 0..MAX_ATTEMPTS {
        try_once(attempt);
    }
}

fn a_for_over_items(items: &[Item]) {
    for item in items {
        handle(item);
    }
}

fn while_not_done(done: &AtomicBool) {
    while !done.load(Ordering::Relaxed) {
        poll();
    }
}

fn while_a_name_is_not_done() {
    let mut done = false;
    while !done {
        done = poll();
    }
}

fn while_a_condition(deadline: Instant) {
    while Instant::now() < deadline {
        poll();
    }
}

fn while_a_counter(limit: u32) {
    let mut count = 0;
    while count < limit {
        count += 1;
    }
}

fn while_let(queue: &mut Queue) {
    while let Some(job) = queue.pop() {
        run(job);
    }
}

fn while_a_constant_that_is_named_like_the_literal() {
    while TRUE_FOR_NOW {
        poll();
    }
}

fn while_a_call_that_returns_true() {
    while still_running() {
        poll();
    }
}

fn a_loop_word_in_text_and_comments() {
    // loop { } and while true { } in a comment are not loops.
    let text = "loop { } while true { }";
    println!("{text}");
}

fn a_name_that_holds_loop() {
    let loop_count = 3;
    let mut event_loop = EventLoop::new();
    event_loop.run_for(loop_count);
}
