// Code that F2 no-flag-argument must flag. Each flagged line ends with the expect marker. The
// finding starts at `pub fn`, so the marker is on that line. This file is test data: it is not
// compiled.

pub fn save(overwrite: bool) { // proctor: expect
    if overwrite {
        write_over();
    } else {
        write_new();
    }
}

pub fn the_flag_is_negated(overwrite: bool) { // proctor: expect
    if !overwrite {
        write_new();
    } else {
        write_over();
    }
}

pub fn the_flag_is_the_second_boolean(verbose: bool, overwrite: bool) { // proctor: expect
    if overwrite {
        write_over();
    } else {
        write_new();
    }
}

pub fn the_negated_flag_is_the_second_boolean(verbose: bool, overwrite: bool) { // proctor: expect
    if !overwrite {
        write_new();
    } else {
        write_over();
    }
}

pub fn the_flag_follows_other_parameters(path: &str, retries: u32, overwrite: bool) { // proctor: expect
    if overwrite {
        write_over(path, retries);
    } else {
        write_new(path, retries);
    }
}

pub fn a_line_comment_comes_before_the_if(overwrite: bool) { // proctor: expect
    // Two ways to save, picked by the flag.
    if overwrite {
        write_over();
    } else {
        write_new();
    }
}

pub fn a_block_comment_comes_before_the_if(overwrite: bool) { // proctor: expect
    /* Two ways to save, picked by the flag. */
    if overwrite {
        write_over();
    } else {
        write_new();
    }
}

pub fn comments_come_before_and_after_the_if(overwrite: bool) { // proctor: expect
    // before
    if overwrite {
        write_over();
    } else {
        write_new();
    }
    // after
}

/// A doc comment and an attribute come before the function. The finding starts at `pub fn`.
#[must_use]
pub fn an_attribute_comes_first(overwrite: bool) -> u8 { // proctor: expect
    if overwrite { 1 } else { 2 }
}

#[must_use]
#[inline]
pub fn two_attributes_come_first(overwrite: bool) -> u8 { // proctor: expect
    if !overwrite { 1 } else { 2 }
}

pub fn the_whole_function_is_on_one_line(overwrite: bool) { if overwrite { write_over(); } else { write_new(); } } // proctor: expect

pub async fn an_async_function(overwrite: bool) { // proctor: expect
    if overwrite {
        write_over().await;
    } else {
        write_new().await;
    }
}

pub const fn a_const_function(flag: bool) -> u8 { // proctor: expect
    if flag { 1 } else { 0 }
}

pub unsafe fn an_unsafe_function(flag: bool) { // proctor: expect
    if flag {
        fast();
    } else {
        slow();
    }
}

pub fn a_generic_function<T: Store>(store: &T, overwrite: bool) { // proctor: expect
    if overwrite {
        store.write_over();
    } else {
        store.write_new();
    }
}

// An `else if` chain has an `else`, so the flag still picks the first branch against the rest.
pub fn an_else_if_chain(overwrite: bool) { // proctor: expect
    if overwrite {
        write_over();
    } else if cached() {
        write_cached();
    } else {
        write_new();
    }
}

pub fn an_else_if_with_no_last_else(overwrite: bool) { // proctor: expect
    if overwrite {
        write_over();
    } else if cached() {
        write_cached();
    }
}

impl Store {
    pub fn a_method(&self, overwrite: bool) { // proctor: expect
        if overwrite {
            self.write_over();
        } else {
            self.write_new();
        }
    }

    pub fn a_method_with_the_flag_second(&mut self, count: u8, overwrite: bool) { // proctor: expect
        if !overwrite {
            self.write_new(count);
        } else {
            self.write_over(count);
        }
    }
}

impl<T> Cache<T> {
    pub fn a_generic_type_method(&self, fresh: bool) -> u8 { // proctor: expect
        if fresh { 1 } else { 2 }
    }
}

// A `pub fn` in a private module is not public outside the crate. A pattern cannot tell, so it is
// flagged (a false alarm named in the explanation).
mod private_module {
    pub fn in_a_private_module(flag: bool) { // proctor: expect
        if flag {
            on();
        } else {
            off();
        }
    }
}
