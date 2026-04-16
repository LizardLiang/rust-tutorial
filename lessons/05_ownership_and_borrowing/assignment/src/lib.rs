// Lesson 05: Ownership and Borrowing
//
// Implement the following four functions.
// Run `rust-tutorial check 05_ownership_and_borrowing` to verify your solutions.

/// Returns the first word of a string (up to the first space).
/// If there is no space, the entire string is returned.
///
/// Example: first_word("hello world") should return "hello"
/// Example: first_word("single") should return "single"
pub fn first_word(s: &str) -> &str {
    // TODO: implement this function
    todo!()
}

/// Returns the longer of two string slices.
/// If they are the same length, return the first one.
///
/// Example: longest("abc", "ab") should return "abc"
/// Example: longest("hi", "hello") should return "hello"
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    // TODO: implement this function
    todo!()
}

/// Pushes a value onto a mutable vector reference.
///
/// Example: given vec![1, 2] and value 3, the vec becomes [1, 2, 3]
pub fn push_to_vec(vec: &mut Vec<i32>, value: i32) {
    // TODO: implement this function
    todo!()
}

/// Returns the sum of all elements in a slice.
///
/// Example: sum_slice(&[1, 2, 3]) should return 6
pub fn sum_slice(slice: &[i32]) -> i32 {
    // TODO: implement this function
    todo!()
}
