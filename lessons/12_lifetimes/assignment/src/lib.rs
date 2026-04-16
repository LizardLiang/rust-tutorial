// Lesson 12: Lifetimes
//
// Implement the following functions and structs.
// Run `rust-tutorial check 12_lifetimes` to verify your solutions.

use std::fmt::Display;

/// Prints the announcement, then returns the longer of the two string slices.
/// If they are the same length, return x.
///
/// The announcement should be printed as: "Announcement: {ann}"
///
/// Example:
///   longest_with_announcement("hello", "hi", "comparing") => "hello"
///   // also prints "Announcement: comparing"
pub fn longest_with_announcement<'a, T: Display>(x: &'a str, y: &'a str, ann: T) -> &'a str {
    // TODO: implement this function
    todo!()
}

/// A struct that holds a reference to a string slice.
pub struct ImportantExcerpt<'a> {
    pub part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    /// Returns the level of importance (always 3).
    /// This method demonstrates lifetime elision - no explicit annotations needed.
    pub fn level(&self) -> i32 {
        // TODO: implement this function
        todo!()
    }

    /// Prints the announcement and returns self.part.
    /// Demonstrates the third lifetime elision rule (self as parameter).
    ///
    /// Example:
    ///   let e = ImportantExcerpt { part: "hello" };
    ///   e.announce_and_return("listen up") => "hello"
    pub fn announce_and_return(&self, announcement: &str) -> &str {
        // TODO: implement this function
        todo!()
    }
}

/// Returns the text up to the first '.' character.
/// If there is no '.', returns the entire string.
///
/// Example:
///   first_sentence("Hello world. More text.") => "Hello world"
///   first_sentence("No period here") => "No period here"
pub fn first_sentence(text: &str) -> &str {
    // TODO: implement this function
    todo!()
}
