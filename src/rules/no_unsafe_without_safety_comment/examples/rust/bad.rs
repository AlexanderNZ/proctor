// Code that C14 no-unsafe-without-safety-comment must catch. Each line that it
// must flag ends with the expect marker. This file is test data: it is not
// compiled.

use std::ptr;

fn read_in_a_let(pointer: *const u8) -> u8 {
    let byte = unsafe { *pointer }; // proctor: expect
    byte
}

fn write_in_a_statement(pointer: *mut u8) {
    unsafe { pointer.write(0) }; // proctor: expect
}

fn tail_expression(pointer: *const u8) -> u8 {
    unsafe { *pointer } // proctor: expect
}

fn match_arm(pointer: *const u8, mode: u8) -> u8 {
    match mode {
        0 => unsafe { *pointer }, // proctor: expect
        _ => 0,
    }
}

fn argument(pointer: *const u8) -> u8 {
    combine(
        1,
        unsafe { *pointer }, // proctor: expect
    )
}

fn block_over_several_lines(pointer: *const u8) -> u8 {
    let byte = unsafe { // proctor: expect
        *pointer
    };
    byte
}

fn an_ordinary_comment_is_not_a_proof(pointer: *const u8) -> u8 {
    // The pointer is valid here.
    let byte = unsafe { *pointer }; // proctor: expect
    byte
}

fn the_prefix_is_in_capitals_with_a_colon(pointer: *const u8) -> u8 {
    // safety: the pointer is valid.
    let first = unsafe { *pointer }; // proctor: expect
    // SAFETY the pointer is valid.
    let second = unsafe { *pointer }; // proctor: expect
    first + second
}

fn the_proof_comes_after_the_block(pointer: *const u8) -> u8 {
    let byte = unsafe { *pointer }; // proctor: expect
    // SAFETY: the pointer is valid.
    byte
}

fn the_comment_is_not_the_first_thing_in_the_block(pointer: *const u8) -> u8 {
    let byte = unsafe { // proctor: expect
        let offset = 0;
        // SAFETY: the pointer is valid.
        *pointer.add(offset)
    };
    byte
}

fn another_statement_lies_between(pointer: *const u8) -> u8 {
    // SAFETY: the pointer is valid.
    let size = 1;
    let byte = unsafe { *pointer.add(size) }; // proctor: expect
    byte
}

fn one_comment_for_two_blocks(pointer: *const u8) -> u8 {
    // SAFETY: the pointer is valid.
    let first = unsafe { *pointer };
    let second = unsafe { *pointer.add(1) }; // proctor: expect
    first + second
}

unsafe fn an_unsafe_fn_needs_a_proof_for_its_blocks(pointer: *const u8) -> u8 {
    let byte = unsafe { *pointer }; // proctor: expect
    byte
}

struct Handle(*mut u8);

unsafe impl Send for Handle {} // proctor: expect

unsafe impl<T> Sync for Wrapper<T> {} // proctor: expect

#[derive(Debug)]
struct Other(*mut u8);

unsafe impl Send for Other {} // proctor: expect

mod inner {
    // The type is only moved between threads.
    unsafe impl Send for Handle {} // proctor: expect
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_test_needs_its_proof_too() {
        let value = 1u8;
        let byte = unsafe { *(&value as *const u8) }; // proctor: expect
        assert_eq!(byte, 1);
    }
}

fn nested(pointer: *const u8) -> u8 {
    let first = unsafe { // proctor: expect
        *pointer
    };
    for index in 0..3 {
        if index > 1 {
            let second = unsafe { *pointer.add(index) }; // proctor: expect
            return first + second;
        }
    }
    first
}

fn after_an_attribute_without_a_proof(pointer: *const u8) -> u8 {
    #[allow(unused_unsafe)]
    let byte = unsafe { *pointer }; // proctor: expect
    byte
}

fn closure(pointer: *const u8) -> impl Fn() -> u8 {
    move || unsafe { *pointer } // proctor: expect
}

// SAFETY: the pointer is valid.
fn the_comment_is_above_the_fn_but_the_block_has_its_own_let(pointer: *const u8) -> u8 {
    let byte = unsafe { *pointer }; // proctor: expect
    byte
}

fn the_comment_is_above_an_if_but_the_block_is_a_statement(pointer: *mut u8, ready: bool) {
    // SAFETY: the pointer is valid.
    if ready {
        unsafe { pointer.write(0) }; // proctor: expect
    }
}

// SAFETY: the pointer is valid.
fn the_comment_is_above_the_fn_and_a_note_and_a_statement_follow_the_if(
    pointer: *mut u8,
    ready: bool,
) -> u8 {
    if ready {
        unsafe { pointer.write(0) } // proctor: expect
    }
    // a note
    other();
    1
}

// SAFETY: the pointer is valid.
fn the_comment_is_above_the_fn_and_a_statement_follows_the_block(pointer: *mut u8) -> u8 {
    unsafe { pointer.write(0) } // proctor: expect
    // a note
    other();
    1
}
