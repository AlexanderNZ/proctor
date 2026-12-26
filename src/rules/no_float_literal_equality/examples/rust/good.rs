// Code that C17 no-float-literal-equality must not flag. This file is test data: it is not
// compiled.

fn zero(x: f64) -> bool {
    x == 0.0
}

fn zero_not_equal(x: f64) -> bool {
    x != 0.0
}

fn zero_on_the_left(x: f64) -> bool {
    0.0 == x
}

fn zero_with_a_trailing_dot(x: f64) -> bool {
    x == 0.
}

fn zero_with_an_exponent(x: f64) -> bool {
    x == 0e0
}

fn zero_with_an_exponent_and_a_fraction(x: f64) -> bool {
    x == 0.0e5
}

fn zero_with_a_suffix(x: f64) -> bool {
    x == 0.0_f64
}

fn zero_with_a_float_suffix(x: f32) -> bool {
    x == 0f32
}

fn zero_with_a_double_suffix(x: f64) -> bool {
    x == 0_f64
}

fn zero_with_separators(x: f64) -> bool {
    x == 0_0.0_0
}

fn negative_zero(x: f64) -> bool {
    x == -0.0
}

fn zero_in_parentheses(x: f64) -> bool {
    x == (0.0)
}

fn negative_zero_in_parentheses(x: f64) -> bool {
    x != (-0.0)
}

fn an_integer(x: i32) -> bool {
    x == 1
}

fn an_integer_not_equal(x: i32) -> bool {
    x != 10
}

fn a_hex_integer(x: u32) -> bool {
    x == 0x1f32
}

fn a_binary_integer(x: u32) -> bool {
    x == 0b101
}

fn an_integer_with_an_integer_suffix(x: u64) -> bool {
    x == 5u64
}

fn a_not_sign_is_not_a_minus_sign(x: bool) -> bool {
    x == !0.5
}

fn eq_method(x: f64) -> bool {
    x.eq(&0.5)
}

fn ne_method(x: f64) -> bool {
    x.ne(&0.5)
}

fn less_than(x: f64) -> bool {
    x < 0.1
}

fn less_or_equal(x: f64) -> bool {
    x <= 0.1
}

fn greater_than(x: f64) -> bool {
    x > 0.1
}

fn greater_or_equal(x: f64) -> bool {
    x >= 0.1
}

fn a_tolerance(x: f64) -> bool {
    (x - 0.1).abs() < 1e-9
}

fn two_variables(a: f64, b: f64) -> bool {
    a == b
}

fn a_named_constant(x: f64) -> bool {
    x == RATE
}

fn an_arithmetic_expression_with_a_literal(x: f64) -> bool {
    x * 0.5 == y
}

fn an_assignment_is_not_a_comparison(mut x: f64) -> f64 {
    x = 0.1;
    x
}

fn a_literal_added_in_a_comparison(x: f64, y: f64) -> bool {
    x == y + 0.1
}

fn a_literal_in_a_call_argument(x: f64) -> bool {
    x == round(0.1)
}

fn a_literal_in_a_comment(x: f64) -> bool {
    // x == 0.1 would be wrong here
    x < 0.1
}

fn a_literal_in_a_string(x: f64) -> bool {
    let text = "x == 0.1";
    text.len() as f64 == x
}

fn a_range_pattern(x: f64) -> bool {
    matches!(x, 0.1..=0.5)
}

fn a_match_arm(x: f64) -> u8 {
    match x {
        0.1 => 1,
        _ => 0,
    }
}

fn a_macro(x: f64) {
    assert_eq!(x, 0.1);
}

fn a_logical_operator(a: bool, b: bool) -> bool {
    a && b
}
