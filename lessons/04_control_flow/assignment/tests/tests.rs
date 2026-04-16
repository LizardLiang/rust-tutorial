use assignment_04_control_flow::*;

// --- fizzbuzz tests ---

#[test]
fn test_fizzbuzz_fizz() {
    assert_eq!(fizzbuzz(3), "Fizz");
}

#[test]
fn test_fizzbuzz_buzz() {
    assert_eq!(fizzbuzz(5), "Buzz");
}

#[test]
fn test_fizzbuzz_fizzbuzz() {
    assert_eq!(fizzbuzz(15), "FizzBuzz");
}

#[test]
fn test_fizzbuzz_number() {
    assert_eq!(fizzbuzz(7), "7");
}

#[test]
fn test_fizzbuzz_one() {
    assert_eq!(fizzbuzz(1), "1");
}

#[test]
fn test_fizzbuzz_30() {
    assert_eq!(fizzbuzz(30), "FizzBuzz");
}

#[test]
fn test_fizzbuzz_9() {
    assert_eq!(fizzbuzz(9), "Fizz");
}

#[test]
fn test_fizzbuzz_20() {
    assert_eq!(fizzbuzz(20), "Buzz");
}

// --- sum_range tests ---

#[test]
fn test_sum_range_1_to_5() {
    assert_eq!(sum_range(1, 5), 15);
}

#[test]
fn test_sum_range_1_to_1() {
    assert_eq!(sum_range(1, 1), 1);
}

#[test]
fn test_sum_range_negative() {
    assert_eq!(sum_range(-2, 2), 0);
}

#[test]
fn test_sum_range_start_greater_than_end() {
    assert_eq!(sum_range(5, 1), 0);
}

#[test]
fn test_sum_range_1_to_100() {
    assert_eq!(sum_range(1, 100), 5050);
}

// --- count_vowels tests ---

#[test]
fn test_count_vowels_hello() {
    assert_eq!(count_vowels("Hello World"), 3);
}

#[test]
fn test_count_vowels_empty() {
    assert_eq!(count_vowels(""), 0);
}

#[test]
fn test_count_vowels_all_vowels() {
    assert_eq!(count_vowels("aeiou"), 5);
}

#[test]
fn test_count_vowels_uppercase() {
    assert_eq!(count_vowels("AEIOU"), 5);
}

#[test]
fn test_count_vowels_no_vowels() {
    assert_eq!(count_vowels("rhythm"), 0);
}

#[test]
fn test_count_vowels_mixed_case() {
    assert_eq!(count_vowels("Rust Is Amazing"), 5);
}

// --- collatz_steps tests ---

#[test]
fn test_collatz_steps_1() {
    assert_eq!(collatz_steps(1), 0);
}

#[test]
fn test_collatz_steps_2() {
    assert_eq!(collatz_steps(2), 1);
}

#[test]
fn test_collatz_steps_6() {
    assert_eq!(collatz_steps(6), 8);
}

#[test]
fn test_collatz_steps_10() {
    assert_eq!(collatz_steps(10), 6);
}

#[test]
fn test_collatz_steps_27() {
    assert_eq!(collatz_steps(27), 111);
}
