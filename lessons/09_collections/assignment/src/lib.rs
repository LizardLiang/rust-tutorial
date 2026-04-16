// Lesson 09: Collections
//
// Implement the following four functions.
// Run `rust-tutorial check 09_collections` to verify your solutions.

use std::collections::HashMap;

/// Counts the occurrences of each word in the given text.
/// Words should be compared case-insensitively (convert to lowercase).
/// Split on whitespace using split_whitespace().
///
/// Example: word_count("Hello hello world") -> {"hello": 2, "world": 1}
pub fn word_count(text: &str) -> HashMap<String, usize> {
    // TODO: implement this function
    todo!()
}

/// Returns a new Vec containing only the unique elements from the input,
/// preserving the order of their first appearance.
///
/// Example: unique_elements(&[1, 2, 3, 2, 1]) -> [1, 2, 3]
pub fn unique_elements(vec: &[i32]) -> Vec<i32> {
    // TODO: implement this function
    todo!()
}

/// Returns the most frequently occurring element in the slice.
/// If the slice is empty, returns None.
/// If there is a tie, returning any of the most frequent elements is acceptable.
///
/// Example: most_frequent(&[1, 2, 2, 3, 3, 3]) -> Some(3)
pub fn most_frequent(vec: &[i32]) -> Option<i32> {
    // TODO: implement this function
    todo!()
}

/// Merges two sorted slices into a single sorted Vec.
/// Both input slices are guaranteed to be sorted in ascending order.
///
/// Example: merge_vecs(&[1, 3, 5], &[2, 4, 6]) -> [1, 2, 3, 4, 5, 6]
pub fn merge_vecs(a: &[i32], b: &[i32]) -> Vec<i32> {
    // TODO: implement this function
    todo!()
}
