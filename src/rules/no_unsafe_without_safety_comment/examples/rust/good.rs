// Code that C14 no-unsafe-without-safety-comment must leave alone. This file is
// test data: it is not compiled.

use std::ptr;

fn above_a_let(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    let byte = unsafe { *pointer };
    byte
}

fn above_a_statement(pointer: *mut u8) {
    // SAFETY: the caller passes a pointer to a byte that no other thread uses.
    unsafe { pointer.write(0) };
}

fn above_a_statement_without_a_semicolon(pointer: *mut u8) {
    // SAFETY: the caller passes a pointer to a byte that no other thread uses.
    unsafe { pointer.write(0) }
    finish();
}

fn above_a_tail_expression(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    unsafe { *pointer }
}

fn above_a_match_arm(pointer: *const u8, mode: u8) -> u8 {
    match mode {
        // SAFETY: the caller passes a pointer to a live byte.
        0 => unsafe { *pointer },
        _ => 0,
    }
}

fn above_the_body_of_a_match_arm(pointer: *const u8, mode: u8) -> u8 {
    match mode {
        0 =>
        // SAFETY: the caller passes a pointer to a live byte.
        unsafe { *pointer },
        _ => 0,
    }
}

fn above_an_argument_on_its_own_line(pointer: *const u8) -> u8 {
    combine(
        1,
        // SAFETY: the caller passes a pointer to a live byte.
        unsafe { *pointer },
    )
}

fn above_the_first_argument(pointer: *const u8) -> u8 {
    combine(
        // SAFETY: the caller passes a pointer to a live byte.
        unsafe { *pointer },
        1,
    )
}

fn a_comment_of_several_lines(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte, and
    // the byte is not written while this function runs, because
    // the caller holds the lock of the buffer.
    let byte = unsafe { *pointer };
    byte
}

fn a_block_comment(pointer: *const u8) -> u8 {
    /* SAFETY: the caller passes a pointer to a live byte. */
    let byte = unsafe { *pointer };
    byte
}

fn no_space_after_the_slashes(pointer: *const u8) -> u8 {
    //SAFETY: the caller passes a pointer to a live byte.
    let byte = unsafe { *pointer };
    byte
}

fn an_attribute_between(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    #[allow(unused_unsafe)]
    let byte = unsafe { *pointer };
    byte
}

fn an_attribute_and_a_comment_between(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    #[allow(unused_unsafe)]
    // The attribute only quiets a lint.
    let byte = unsafe { *pointer };
    byte
}

fn a_blank_line_between(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.

    let byte = unsafe { *pointer };
    byte
}

fn another_comment_after_the_proof(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    // TODO: use `read_volatile`.
    let byte = unsafe { *pointer };
    byte
}

fn the_proof_starts_the_block(pointer: *const u8) -> u8 {
    let byte = unsafe {
        // SAFETY: the caller passes a pointer to a live byte.
        *pointer
    };
    byte
}

fn the_proof_starts_a_block_with_a_statement(pointer: *mut u8) {
    unsafe {
        // SAFETY: the caller passes a pointer to a byte that no other thread uses.
        pointer.write(0);
    }
}

fn the_proof_is_a_block_comment_at_the_start(pointer: *const u8) -> u8 {
    let byte = unsafe {
        /* SAFETY: the caller passes a pointer to a live byte. */
        *pointer
    };
    byte
}

fn above_the_statement_that_holds_the_block(pointer: *const u8, ready: bool) -> u8 {
    // SAFETY: the caller passes a pointer to a live byte.
    let byte = if ready { unsafe { *pointer } } else { 0 };
    byte
}

fn above_the_statement_that_holds_two_blocks(pointer: *const u8) -> u8 {
    // SAFETY: the caller passes a pointer to two live bytes.
    let sum = unsafe { *pointer } + unsafe { *pointer.add(1) };
    sum
}

// SAFETY: the caller passes a pointer to a live byte.
fn above_the_fn_with_a_tail_block(pointer: *const u8) -> u8 {
    unsafe { *pointer }
}

// SAFETY: the caller passes a pointer to a live byte.
fn above_the_fn_with_a_line_comment_after_the_tail(pointer: *const u8) -> u8 {
    unsafe { *pointer } // the byte is read once
}

// SAFETY: the caller passes a pointer to a live byte.
fn above_the_fn_with_a_block_comment_after_the_tail(pointer: *const u8) -> u8 {
    unsafe { *pointer } /* the byte is read once */
}

fn above_a_loop_that_holds_a_tail_block(pointer: *const u8, count: usize) {
    // SAFETY: the caller passes a pointer to `count` live bytes.
    for index in 0..count {
        unsafe { pointer.add(index).read() }
    }
}

// SAFETY: a `Handle` owns its byte, and nothing in it is tied to a thread.
unsafe impl Send for Handle {}

// SAFETY: a `Handle` has no shared state that a method could change.
#[allow(clippy::non_send_fields_in_send_ty)]
unsafe impl Sync for Handle {}

/// A cell that is shared between threads.
// SAFETY: the cell is only changed while its lock is held.
unsafe impl<T: Send> Sync for Cell<T> {}

mod inner {
    // SAFETY: the type is only moved between threads.
    unsafe impl Send for Other {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_test_has_its_proof_too() {
        let value = 1u8;
        // SAFETY: the pointer comes from a live reference.
        let byte = unsafe { *(&value as *const u8) };
        assert_eq!(byte, 1);
    }
}

// The declarations below hold no block and no impl. An `unsafe fn` and an
// `unsafe trait` state a promise in their docs, and an `unsafe extern` block
// and `#[unsafe(...)]` are other syntax.

/// # Safety
///
/// The pointer must point to a live byte.
unsafe fn read(pointer: *const u8) -> u8 {
    *pointer
}

unsafe trait Zeroable {}

unsafe extern "C" {
    fn strlen(text: *const u8) -> usize;
}

#[unsafe(no_mangle)]
pub extern "C" fn exported() {}

// The word in a comment, a string or a name is not a block.
fn words() -> &'static str {
    let unsafe_count = 0; // not an unsafe block
    let text = "unsafe { }";
    text
}
