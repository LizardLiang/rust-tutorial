// Lesson 10: Traits
//
// Implement the traits, structs, and functions described below.
// Run `rust-tutorial check 10_traits` to verify your solutions.

/// A trait for types that can produce a text summary.
/// Define a trait called `Summary` with one required method:
///   fn summarize(&self) -> String
// TODO: define the Summary trait
pub trait Summary {
    fn summarize(&self) -> String;
}

/// An article with a title, author, and content.
/// Implement Summary for Article:
///   summarize() returns "{title} by {author}"
// TODO: define the Article struct and implement Summary
pub struct Article {
    pub title: String,
    pub author: String,
    pub content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        // TODO: implement this method
        todo!()
    }
}

/// A tweet with a username and content.
/// Implement Summary for Tweet:
///   summarize() returns "@{username}: {content}"
// TODO: define the Tweet struct and implement Summary
pub struct Tweet {
    pub username: String,
    pub content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        // TODO: implement this method
        todo!()
    }
}

/// Returns the summary of the given item.
/// This function accepts any type that implements Summary.
///
/// Example: print_summary(&article) returns article.summarize()
pub fn print_summary(item: &impl Summary) -> String {
    // TODO: implement this function
    todo!()
}

/// A trait for shapes that have a computable area.
/// Define a trait called `Area` with one required method:
///   fn area(&self) -> f64
// TODO: define the Area trait
pub trait Area {
    fn area(&self) -> f64;
}

/// A circle with a radius.
/// Implement Area for Circle: area() returns PI * radius * radius
// TODO: define Circle struct and implement Area
pub struct Circle {
    pub radius: f64,
}

impl Area for Circle {
    fn area(&self) -> f64 {
        // TODO: implement this method
        todo!()
    }
}

/// A square with a side length.
/// Implement Area for Square: area() returns side * side
// TODO: define Square struct and implement Area
pub struct Square {
    pub side: f64,
}

impl Area for Square {
    fn area(&self) -> f64 {
        // TODO: implement this method
        todo!()
    }
}

/// Returns the largest area among the given trait objects.
/// Returns 0.0 if the slice is empty.
///
/// Example: largest_area(&[&circle, &square]) returns the bigger area
pub fn largest_area(items: &[&dyn Area]) -> f64 {
    // TODO: implement this function
    todo!()
}
