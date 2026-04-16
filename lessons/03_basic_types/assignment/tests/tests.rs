use assignment_03_basic_types::*;

#[test]
fn test_tuple_destructure_positive() {
    assert_eq!(tuple_destructure((42, 3.14, true)), 42);
}

#[test]
fn test_tuple_destructure_negative() {
    assert_eq!(tuple_destructure((-10, 0.0, false)), -10);
}

#[test]
fn test_tuple_destructure_zero() {
    assert_eq!(tuple_destructure((0, 99.9, true)), 0);
}

#[test]
fn test_array_sum_sequential() {
    assert_eq!(array_sum(&[1, 2, 3, 4, 5]), 15);
}

#[test]
fn test_array_sum_zeros() {
    assert_eq!(array_sum(&[0, 0, 0, 0, 0]), 0);
}

#[test]
fn test_array_sum_negatives() {
    assert_eq!(array_sum(&[-1, -2, -3, -4, -5]), -15);
}

#[test]
fn test_array_sum_mixed() {
    assert_eq!(array_sum(&[10, -5, 3, -8, 20]), 20);
}

#[test]
fn test_celsius_to_fahrenheit_freezing() {
    let result = celsius_to_fahrenheit(0.0);
    assert!((result - 32.0).abs() < 1e-10);
}

#[test]
fn test_celsius_to_fahrenheit_boiling() {
    let result = celsius_to_fahrenheit(100.0);
    assert!((result - 212.0).abs() < 1e-10);
}

#[test]
fn test_celsius_to_fahrenheit_body_temp() {
    let result = celsius_to_fahrenheit(37.0);
    assert!((result - 98.6).abs() < 0.1);
}

#[test]
fn test_celsius_to_fahrenheit_negative() {
    let result = celsius_to_fahrenheit(-40.0);
    assert!((result - (-40.0)).abs() < 1e-10);
}

#[test]
fn test_first_and_last_sequential() {
    assert_eq!(first_and_last(&[10, 20, 30, 40, 50]), (10, 50));
}

#[test]
fn test_first_and_last_same() {
    assert_eq!(first_and_last(&[7, 1, 2, 3, 7]), (7, 7));
}

#[test]
fn test_first_and_last_negatives() {
    assert_eq!(first_and_last(&[-5, 0, 0, 0, -10]), (-5, -10));
}

#[test]
fn test_first_and_last_zeros() {
    assert_eq!(first_and_last(&[0, 1, 2, 3, 0]), (0, 0));
}
