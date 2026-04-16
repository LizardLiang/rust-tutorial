use assignment_01_hello_world::*;

#[test]
fn test_greet_world() {
    assert_eq!(greet("World"), "Hello, World!");
}

#[test]
fn test_greet_alice() {
    assert_eq!(greet("Alice"), "Hello, Alice!");
}

#[test]
fn test_greet_empty() {
    assert_eq!(greet(""), "Hello, !");
}

#[test]
fn test_add_positive() {
    assert_eq!(add(2, 3), 5);
}

#[test]
fn test_add_negative() {
    assert_eq!(add(-1, -1), -2);
}

#[test]
fn test_add_zero() {
    assert_eq!(add(0, 0), 0);
}

#[test]
fn test_add_mixed() {
    assert_eq!(add(-5, 10), 5);
}

#[test]
fn test_is_even_true() {
    assert_eq!(is_even(4), true);
}

#[test]
fn test_is_even_false() {
    assert_eq!(is_even(7), false);
}

#[test]
fn test_is_even_zero() {
    assert_eq!(is_even(0), true);
}

#[test]
fn test_is_even_negative() {
    assert_eq!(is_even(-2), true);
}

#[test]
fn test_is_even_negative_odd() {
    assert_eq!(is_even(-3), false);
}
