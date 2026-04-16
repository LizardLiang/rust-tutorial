use assignment_02_variables_and_mutability::*;

#[test]
fn test_shadow_example_returns_12() {
    assert_eq!(shadow_example(), 12);
}

#[test]
fn test_shadow_example_not_zero() {
    assert_ne!(shadow_example(), 0);
}

#[test]
fn test_shadow_example_not_5() {
    // If someone just returns the initial value
    assert_ne!(shadow_example(), 5);
}

#[test]
fn test_shadow_example_not_6() {
    // If someone only shadows once
    assert_ne!(shadow_example(), 6);
}

#[test]
fn test_mutate_example_returns_30() {
    assert_eq!(mutate_example(), 30);
}

#[test]
fn test_mutate_example_not_10() {
    // If someone just returns the initial value
    assert_ne!(mutate_example(), 10);
}

#[test]
fn test_mutate_example_not_15() {
    // If someone only does the first mutation
    assert_ne!(mutate_example(), 15);
}

#[test]
fn test_const_multiply_by_3() {
    assert_eq!(const_multiply(3), 300);
}

#[test]
fn test_const_multiply_by_1() {
    assert_eq!(const_multiply(1), 100);
}

#[test]
fn test_const_multiply_by_0() {
    assert_eq!(const_multiply(0), 0);
}

#[test]
fn test_const_multiply_negative() {
    assert_eq!(const_multiply(-2), -200);
}

#[test]
fn test_const_multiply_by_10() {
    assert_eq!(const_multiply(10), 1000);
}
