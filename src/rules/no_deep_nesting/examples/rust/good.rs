// X2 `no-deep-nesting`: near misses. Nothing here is nested past the default limit of four by
// the rule's count.

// A block at exactly level 4 is at the limit, and the limit passes.
fn at_the_limit(order: &Order) {
    if order.is_open() {
        for line in order.lines() {
            while line.has_more() {
                if line.is_valid() {
                    line.close();
                }
            }
        }
    }
}

// An `else if` chain of ten arms is one level. An `else` is the level of its `if`.
fn a_chain(code: u32) -> u32 {
    if code == 0 {
        10
    } else if code == 1 {
        11
    } else if code == 2 {
        12
    } else if code == 3 {
        13
    } else if code == 4 {
        14
    } else if code == 5 {
        15
    } else if code == 6 {
        16
    } else if code == 7 {
        17
    } else if code == 8 {
        18
    } else if code == 9 {
        19
    } else {
        20
    }
}

// A `match` with many arms is one level, and each arm that holds an `if` is at level 2. A guard
// is no level.
fn arms(kind: Kind, order: &Order) {
    match kind {
        Kind::Rush if order.is_open() => {
            if order.is_cold() {
                order.warm();
            }
        }
        Kind::Slow => {
            if order.is_cold() {
                order.warm();
            }
        }
        Kind::Bulk => {
            if order.is_cold() {
                order.warm();
            }
        }
        _ => {}
    }
}

// A bare block and an `unsafe` block are no level: with them counted, the `if` would be level 6.
fn blocks_that_do_not_count(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                unsafe {
                    {
                        if order.is_late() {
                            order.alert();
                        }
                    }
                }
            }
        }
    }
}

// A macro call is tokens in the tree: the rule does not read inside it.
fn in_a_macro(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    let label = format!("{}", if a { if b { if c { 1 } else { 2 } } else { 3 } } else { 4 });
                    order.tag(label);
                }
            }
        }
    }
}

// A nested `fn` starts the count at 0: its own body nests four levels, and the `fn` stands at level 4.
fn outer(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    fn inner(order: &Order) {
                        if order.is_open() {
                            if order.is_paid() {
                                if order.is_shipped() {
                                    if order.is_late() {
                                        order.alert();
                                    }
                                }
                            }
                        }
                    }
                    inner(order);
                }
            }
        }
    }
}

// A closure starts the count at 0, at level 4 of its function.
fn with_a_closure(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    let check = |line: &Line| {
                        if line.is_open() {
                            if line.is_paid() {
                                if line.is_shipped() {
                                    if line.is_late() {
                                        line.alert();
                                    }
                                }
                            }
                        }
                    };
                    order.lines().for_each(check);
                }
            }
        }
    }
}

// An `async` block starts the count at 0, at level 4 of its function.
fn with_an_async_block(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                if order.is_late() {
                    let task = async {
                        if order.is_open() {
                            if order.is_paid() {
                                if order.is_shipped() {
                                    if order.is_late() {
                                        order.alert();
                                    }
                                }
                            }
                        }
                    };
                    spawn(task);
                }
            }
        }
    }
}

// The code after a `let … else` is not inside it: a guard adds no level to the rest of the function.
fn guards(order: &Order) {
    let Some(a) = order.first() else {
        return;
    };
    let Some(b) = order.second() else {
        return;
    };
    let Some(c) = order.third() else {
        return;
    };
    let Some(d) = order.fourth() else {
        return;
    };
    let Some(e) = order.fifth() else {
        return;
    };
    if a.is_open() {
        if b.is_open() {
            if c.is_open() {
                if d.is_open() {
                    e.close();
                }
            }
        }
    }
}

// A `let … else` at level 3 has its `else` at level 4: the limit passes.
fn guard_at_the_limit(order: &Order) {
    if order.is_open() {
        if order.is_paid() {
            if order.is_shipped() {
                let Some(note) = order.note() else {
                    return;
                };
                note.print();
            }
        }
    }
}

// A function that holds nothing nested.
fn flat(order: &Order) {
    order.close();
}
