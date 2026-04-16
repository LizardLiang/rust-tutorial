// Lesson 08: Error Handling
//
// Implement the following four functions.
// Run `rust-tutorial check 08_error_handling` to verify your solutions.

/// Parses a string into an i32.
/// Returns Ok(number) on success, or Err with a descriptive message on failure.
/// The error message should contain "invalid" (case-insensitive).
///
/// Example: parse_number("42") -> Ok(42)
/// Example: parse_number("abc") -> Err(String containing "invalid")
pub fn parse_number(s: &str) -> Result<i32, String> {
    // TODO: implement this function
    todo!()
}

/// Divides a by b.
/// Returns Err with a message containing "zero" if b is zero.
/// Returns Ok(a / b) otherwise.
///
/// Example: divide(10.0, 2.0) -> Ok(5.0)
/// Example: divide(1.0, 0.0) -> Err(String containing "zero")
pub fn divide(a: f64, b: f64) -> Result<f64, String> {
    // TODO: implement this function
    todo!()
}

/// Finds the index of the target element in the slice.
/// Returns Some(index) if found, None otherwise.
///
/// Example: find_element(&[1, 2, 3], 2) -> Some(1)
/// Example: find_element(&[1, 2, 3], 5) -> None
pub fn find_element(slice: &[i32], target: i32) -> Option<usize> {
    // TODO: implement this function
    todo!()
}

/// Computes the average of a slice of f64 values.
/// Returns Err with a message containing "empty" if the slice is empty.
/// Returns Ok(average) otherwise.
///
/// Example: safe_average(&[1.0, 2.0, 3.0]) -> Ok(2.0)
/// Example: safe_average(&[]) -> Err(String containing "empty")
pub fn safe_average(numbers: &[f64]) -> Result<f64, String> {
    // TODO: implement this function
    todo!()
}
