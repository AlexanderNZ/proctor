// Code that R7a no-endless-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

fn plain_loop() {
    loop { // proctor: expect
        poll();
    }
}

fn while_true() {
    while true { // proctor: expect
        poll();
    }
}

fn a_break_is_not_a_limit(ready: &Ready) {
    loop { // proctor: expect
        if ready.is_set() {
            break;
        }
    }
}

fn while_true_with_a_break(ready: &Ready) {
    while true { // proctor: expect
        if ready.is_set() {
            break;
        }
    }
}

fn labelled_loop() {
    'outer: loop { // proctor: expect
        loop { // proctor: expect
            break 'outer;
        }
    }
}

fn a_loop_in_a_closure() {
    let worker = || {
        loop { // proctor: expect
            poll();
        }
    };
    worker();
}

fn a_loop_that_gives_a_value() -> u32 {
    let value = loop { // proctor: expect
        break 3;
    };
    value
}

async fn an_async_loop() {
    loop { // proctor: expect
        poll().await;
    }
}

impl Server {
    fn a_loop_in_a_method(&self) {
        while true { // proctor: expect
            self.serve();
        }
    }
}
