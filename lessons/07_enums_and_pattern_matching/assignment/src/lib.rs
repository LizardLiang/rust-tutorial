// Lesson 07: Enums and Pattern Matching
//
// Implement the enums and functions below.
// Run `rust-tutorial check 07_enums_and_pattern_matching` to verify your solutions.

/// An enum representing US coins.
#[derive(Debug)]
pub enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

/// Returns the cent value of a coin.
///
/// Example: coin_value(&Coin::Quarter) should return 25
pub fn coin_value(coin: &Coin) -> u32 {
    // TODO: implement this function using match
    todo!()
}

/// Returns the total value in cents of a slice of coins.
///
/// Example: total_value(&[Coin::Penny, Coin::Dime]) should return 11
pub fn total_value(coins: &[Coin]) -> u32 {
    // TODO: implement this function
    todo!()
}

/// An enum representing geometric shapes with their dimensions.
#[derive(Debug)]
pub enum Shape {
    /// Circle with radius
    Circle(f64),
    /// Rectangle with width and height
    Rectangle(f64, f64),
    /// Triangle with three side lengths
    Triangle(f64, f64, f64),
}

/// Returns the area of a shape.
/// - Circle: PI * r^2
/// - Rectangle: width * height
/// - Triangle: use Heron's formula: s = (a+b+c)/2, area = sqrt(s*(s-a)*(s-b)*(s-c))
///
/// Example: shape_area(&Shape::Circle(1.0)) should return PI (approximately 3.14159)
pub fn shape_area(shape: &Shape) -> f64 {
    // TODO: implement this function using match
    todo!()
}

/// Returns the largest value in a slice, or None if the slice is empty.
///
/// Example: find_largest(&[3, 7, 2]) should return Some(7)
/// Example: find_largest(&[]) should return None
pub fn find_largest(values: &[i32]) -> Option<i32> {
    // TODO: implement this function
    todo!()
}
