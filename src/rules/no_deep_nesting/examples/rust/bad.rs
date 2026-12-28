// X2 `no-deep-nesting`: each kind of block that adds a level, as the first block past the
// default limit of four. The finding starts at the block, so its keyword is on the marked line.

// `if` at level 5. The blocks inside it are not findings of their own.
fn pay(order: &Order) {
    if order.is_open() {
        for line in order.lines() {
            if line.is_taxed() {
                while line.has_more() {
                    if line.is_valid() { // proctor: expect
                        if line.is_large() {
                            if line.is_split() {
                                line.close();
                            }
                        }
                    }
                }
            }
        }
    }
}

// `if let` at level 5.
fn if_let(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    if let Some(note) = order.note() { // proctor: expect
                        note.print();
                    }
                }
            }
        }
    }
}

// `match` at level 5. Its arms are no level of their own: the `if` in an arm is inside the `match`.
fn a_match(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    match order.kind() { // proctor: expect
                        Kind::Rush => {
                            if order.is_cold() {
                                order.warm();
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

// `for` at level 5.
fn a_for(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    for line in order.lines() { // proctor: expect
                        line.close();
                    }
                }
            }
        }
    }
}

// `while` at level 5.
fn a_while(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    while order.is_busy() { // proctor: expect
                        order.wait();
                    }
                }
            }
        }
    }
}

// `while let` at level 5.
fn a_while_let(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    while let Some(line) = order.next_line() { // proctor: expect
                        line.close();
                    }
                }
            }
        }
    }
}

// `loop` at level 5.
fn a_loop(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    loop { // proctor: expect
                        order.wait();
                    }
                }
            }
        }
    }
}

// The `else` block of a `let … else` is a level: here it is the fifth. The finding starts at `let`.
fn let_else(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    let Some(note) = order.note() else { // proctor: expect
                        return;
                    };
                    note.print();
                }
            }
        }
    }
}

// A level inside the `else` of a `let … else`: the `else` is level 4, so the `if` in it is the fifth.
fn level_in_let_else(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                let Some(note) = order.note() else {
                    if order.is_late() { // proctor: expect
                        return;
                    }
                    return;
                };
                note.print();
            }
        }
    }
}

// An `else { if … }` has the `if` in a block of its own, and it is a real level: the fifth.
fn else_block(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    order.alert();
                } else {
                    if order.is_lost() { // proctor: expect
                        order.search();
                    }
                }
            }
        }
    }
}

// An `if` used as a value counts: here the fifth level.
fn value_if(order: &Order) -> u32 {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    let days = if order.is_rush() { 1 } else { 5 }; // proctor: expect
                    return days;
                }
            }
        }
    }
    0
}

// Two separate regions past the limit in one function give two findings.
fn two_regions(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    if order.is_lost() { // proctor: expect
                        order.search();
                    }
                }
            }
        }
    }
    for line in order.lines() {
        while line.has_more() {
            if line.is_taxed() {
                match line.kind() {
                    Kind::Rush => {
                        if line.is_cold() { // proctor: expect
                            line.warm();
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

// Code outside any function counts from 0: the fifth level of a `const` initialiser.
const BAND: u32 = {
    let mut band = 0;
    if A {
        if B {
            if C {
                if D {
                    if E { // proctor: expect
                        band = 1;
                    }
                }
            }
        }
    }
    band
};

// A closure starts the count again, so its own fifth level is a finding.
fn in_a_closure(orders: &[Order]) {
    let check = |order: &Order| {
        if order.is_open() {
            if order.is_paid() {
                if order.is_shipped() {
                    if order.is_late() {
                        if order.is_lost() { // proctor: expect
                            order.search();
                        }
                    }
                }
            }
        }
    };
    orders.iter().for_each(|order| check(order));
}
