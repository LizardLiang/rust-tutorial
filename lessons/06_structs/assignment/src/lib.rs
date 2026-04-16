// Lesson 06: Structs
//
// Implement the Rectangle struct and its methods.
// Run `rust-tutorial check 06_structs` to verify your solutions.

/// A rectangle with a width and height.
/// Should derive the Debug trait.
// TODO: define the Rectangle struct with width: f64 and height: f64
// Don't forget to derive Debug!
#[derive(Debug)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Creates a new Rectangle with the given width and height.
    ///
    /// Example: Rectangle::new(10.0, 5.0)
    pub fn new(width: f64, height: f64) -> Rectangle {
        // TODO: implement this function
        todo!()
    }

    /// Returns the area of the rectangle.
    ///
    /// Example: Rectangle::new(10.0, 5.0).area() returns 50.0
    pub fn area(&self) -> f64 {
        // TODO: implement this function
        todo!()
    }

    /// Returns the perimeter of the rectangle.
    ///
    /// Example: Rectangle::new(10.0, 5.0).perimeter() returns 30.0
    pub fn perimeter(&self) -> f64 {
        // TODO: implement this function
        todo!()
    }

    /// Returns true if the rectangle is a square (width equals height).
    ///
    /// Example: Rectangle::new(5.0, 5.0).is_square() returns true
    pub fn is_square(&self) -> bool {
        // TODO: implement this function
        todo!()
    }

    /// Returns true if this rectangle can completely contain the other rectangle.
    /// A rectangle can hold another if its width and height are both strictly greater.
    ///
    /// Example: Rectangle::new(10.0, 5.0).can_hold(&Rectangle::new(8.0, 3.0)) returns true
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        // TODO: implement this function
        todo!()
    }

    /// Scales both dimensions of the rectangle by the given factor.
    ///
    /// Example: A 10x5 rectangle scaled by 2.0 becomes 20x10
    pub fn scale(&mut self, factor: f64) {
        // TODO: implement this function
        todo!()
    }
}
