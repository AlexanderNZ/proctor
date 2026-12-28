// Code that C17 no-float-literal-equality must flag. Each flagged line ends with the expect
// marker. This file is test data: it is not compiled.

fn plain_equal(x: f64) -> bool {
    x == 0.1 // proctor: expect
}

fn plain_not_equal(x: f64) -> bool {
    x != 0.1 // proctor: expect
}

fn literal_on_the_left(x: f64) -> bool {
    0.1 == x // proctor: expect
}

fn literal_on_the_left_not_equal(x: f64) -> bool {
    2.5 != x // proctor: expect
}

fn one_point_zero(x: f64) -> bool {
    x == 1.0 // proctor: expect
}

fn trailing_dot(x: f64) -> bool {
    x == 1. // proctor: expect
}

fn exponent(x: f64) -> bool {
    x == 2.5e3 // proctor: expect
}

fn exponent_without_a_point(x: f64) -> bool {
    x == 1e3 // proctor: expect
}

fn negative_exponent(x: f64) -> bool {
    x != 1.5e-3 // proctor: expect
}

fn float_suffix(x: f32) -> bool {
    x == 1.5_f32 // proctor: expect
}

fn double_suffix(x: f64) -> bool {
    x == 1.5f64 // proctor: expect
}

fn integer_with_a_float_suffix(x: f64) -> bool {
    x == 1f64 // proctor: expect
}

fn integer_with_a_float_suffix_and_a_separator(x: f32) -> bool {
    x == 1_0_f32 // proctor: expect
}

fn separators(x: f64) -> bool {
    x == 1_000.5 // proctor: expect
}

fn negated(x: f64) -> bool {
    x == -0.5 // proctor: expect
}

fn negated_on_the_left(x: f64) -> bool {
    -0.5 != x // proctor: expect
}

fn negated_integer_with_a_float_suffix(x: f64) -> bool {
    x == -2f64 // proctor: expect
}

fn in_parentheses(x: f64) -> bool {
    x == (0.5) // proctor: expect
}

fn negated_in_parentheses(x: f64) -> bool {
    x == (-0.5) // proctor: expect
}

fn a_negation_of_parentheses(x: f64) -> bool {
    x == -(0.5) // proctor: expect
}

fn nested_parentheses(x: f64) -> bool {
    x == ((0.5)) // proctor: expect
}

fn nested_negation(x: f64) -> bool {
    x == (-(0.5)) // proctor: expect
}

fn a_field(point: &Point) -> bool {
    point.scale == 0.75 // proctor: expect
}

fn a_call(point: &Point) -> bool {
    point.scale() != 0.75 // proctor: expect
}

fn a_computed_value(a: f64, b: f64) -> bool {
    a + b == 0.3 // proctor: expect
}

fn in_a_condition(x: f64) {
    if x == 0.1 { // proctor: expect
        reset();
    }
}

fn in_a_loop(x: f64) {
    while x != 1.5 { // proctor: expect
        step();
    }
}

fn in_a_match_guard(x: f64) -> u8 {
    match x {
        v if v == 0.5 => 1, // proctor: expect
        _ => 0,
    }
}

fn in_a_closure(values: &[f64]) -> usize {
    values.iter().filter(|v| **v == 0.25).count() // proctor: expect
}

fn two_in_one_line(x: f64, y: f64) -> bool {
    x == 0.1 && y == 0.2 // proctor: expect
}

fn on_both_sides_is_one_finding() -> bool {
    0.1 == 0.2 // proctor: expect
}

fn a_comparison_inside_a_comparison(x: f64, flag: bool) -> bool {
    (x == 0.1) == flag // proctor: expect
}

fn a_comparison_that_continues_on_the_next_line(x: f64) -> bool {
    x == // proctor: expect
        0.1
}

fn a_literal_a_zero_digit_before_the_point(x: f64) -> bool {
    x == 10.0 // proctor: expect
}

fn a_literal_with_a_leading_zero(x: f64) -> bool {
    x == 0.05 // proctor: expect
}

fn a_literal_that_ends_in_zero_in_the_fraction(x: f64) -> bool {
    x != 1.0e0 // proctor: expect
}

fn in_a_const(x: f64) -> bool {
    const LIMIT_IS_SET: bool = false;
    !LIMIT_IS_SET && x == 3.14 // proctor: expect
}
