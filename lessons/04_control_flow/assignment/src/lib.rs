// Lesson 04: Control Flow
//
// Implement the following four functions.
// Run `rust-tutorial check 04_control_flow` to verify your solutions.

/// Classic FizzBuzz for a single number.
/// - If n is divisible by both 3 and 5, return "FizzBuzz"
/// - If n is divisible by 3 only, return "Fizz"
/// - If n is divisible by 5 only, return "Buzz"
/// - Otherwise, return the number as a string
/// Example: fizzbuzz(15) should return "FizzBuzz"
pub fn fizzbuzz(n: u32) -> String {
    // TODO: implement this function
    todo!()
}

/// Sum all integers from start to end (inclusive).
/// Example: sum_range(1, 5) should return 15 (1+2+3+4+5)
/// If start > end, return 0.
pub fn sum_range(start: i32, end: i32) -> i32 {
    // TODO: implement this function
    todo!()
}

/// Count the number of vowels (a, e, i, o, u) in a string.
/// Should be case-insensitive (count both uppercase and lowercase).
/// Example: count_vowels("Hello World") should return 3
pub fn count_vowels(s: &str) -> usize {
    // TODO: implement this function
    todo!()
}

/// Count the number of steps in the Collatz sequence to reach 1.
/// Rules: if n is even, next = n / 2; if n is odd, next = 3 * n + 1.
/// Example: collatz_steps(6) -> 8 (6 -> 3 -> 10 -> 5 -> 16 -> 8 -> 4 -> 2 -> 1)
/// collatz_steps(1) should return 0 (already at 1).
pub fn collatz_steps(n: u64) -> u64 {
    // TODO: implement this function
    todo!()
}
