// Lesson 13: Closures and Iterators
//
// Implement the following functions.
// Run `rust-tutorial check 13_closures_and_iterators` to verify your solutions.

/// Applies function f to x twice: f(f(x)).
///
/// Example:
///   apply_twice(|x| x * 2, 3) => 12
///   apply_twice(|x| x + 10, 5) => 25
pub fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    // TODO: implement this function
    todo!()
}

/// Counts the number of elements in the slice for which the predicate returns true.
///
/// Example:
///   count_if(&[1, 2, 3, 4], |x| x % 2 == 0) => 2
pub fn count_if<T, F: Fn(&T) -> bool>(list: &[T], predicate: F) -> usize {
    // TODO: implement this function
    todo!()
}

/// Computes the sum of squares of all numbers using iterators.
///
/// Example:
///   sum_of_squares(&[1, 2, 3]) => 14  (1 + 4 + 9)
pub fn sum_of_squares(numbers: &[i32]) -> i32 {
    // TODO: implement this function using iterator adaptors (map, sum)
    todo!()
}

/// Flattens a slice of Vecs into a single sorted Vec.
///
/// Example:
///   flatten_and_sort(&[vec![3, 1], vec![4, 1, 5]]) => vec![1, 1, 3, 4, 5]
pub fn flatten_and_sort(nested: &[Vec<i32>]) -> Vec<i32> {
    // TODO: implement this function using iterator adaptors (flat_map, collect, sort)
    todo!()
}

/// Returns a vector of cumulative sums (running totals).
///
/// Example:
///   running_total(&[1, 2, 3, 4]) => vec![1, 3, 6, 10]
///   running_total(&[5, -3, 2]) => vec![5, 2, 4]
pub fn running_total(numbers: &[i32]) -> Vec<i32> {
    // TODO: implement this function using iterators (scan, fold, or map with state)
    todo!()
}
