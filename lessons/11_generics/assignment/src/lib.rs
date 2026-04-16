// Lesson 11: Generics
//
// Implement the following functions and structs.
// Run `rust-tutorial check 11_generics` to verify your solutions.

use std::fmt::Display;

/// Returns a reference to the largest element in a slice.
/// Returns None if the slice is empty.
///
/// Example:
///   largest(&[1, 5, 3]) => Some(&5)
///   largest::<i32>(&[]) => None
pub fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    // TODO: implement this function
    todo!()
}

/// A pair of two values of the same type.
pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    /// Creates a new Pair with the given x and y values.
    pub fn new(x: T, y: T) -> Pair<T> {
        // TODO: implement this function
        todo!()
    }
}

impl<T: PartialOrd + Display> Pair<T> {
    /// Compares x and y, returning a descriptive string.
    /// Returns "x is larger" if x > y.
    /// Returns "y is larger" if y > x.
    /// Returns "equal" if x == y (i.e., neither is greater).
    pub fn cmp_display(&self) -> String {
        // TODO: implement this function
        todo!()
    }
}

/// Filters elements of a slice by a predicate, returning a Vec of references
/// to elements for which the predicate returns true.
///
/// Example:
///   filter_by(&[1, 2, 3, 4], |x| x % 2 == 0) => vec![&2, &4]
pub fn filter_by<T, F>(list: &[T], predicate: F) -> Vec<&T>
where
    F: Fn(&T) -> bool,
{
    // TODO: implement this function
    todo!()
}
