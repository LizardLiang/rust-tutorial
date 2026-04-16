use assignment_06_structs::*;

// --- Rectangle::new tests ---

#[test]
fn test_new_rectangle() {
    let rect = Rectangle::new(10.0, 5.0);
    assert_eq!(rect.width, 10.0);
    assert_eq!(rect.height, 5.0);
}

#[test]
fn test_new_rectangle_zero() {
    let rect = Rectangle::new(0.0, 0.0);
    assert_eq!(rect.width, 0.0);
    assert_eq!(rect.height, 0.0);
}

// --- area tests ---

#[test]
fn test_area_basic() {
    let rect = Rectangle::new(10.0, 5.0);
    assert!((rect.area() - 50.0).abs() < f64::EPSILON);
}

#[test]
fn test_area_square() {
    let rect = Rectangle::new(4.0, 4.0);
    assert!((rect.area() - 16.0).abs() < f64::EPSILON);
}

#[test]
fn test_area_zero() {
    let rect = Rectangle::new(10.0, 0.0);
    assert!((rect.area() - 0.0).abs() < f64::EPSILON);
}

// --- perimeter tests ---

#[test]
fn test_perimeter_basic() {
    let rect = Rectangle::new(10.0, 5.0);
    assert!((rect.perimeter() - 30.0).abs() < f64::EPSILON);
}

#[test]
fn test_perimeter_square() {
    let rect = Rectangle::new(3.0, 3.0);
    assert!((rect.perimeter() - 12.0).abs() < f64::EPSILON);
}

// --- is_square tests ---

#[test]
fn test_is_square_true() {
    let rect = Rectangle::new(5.0, 5.0);
    assert!(rect.is_square());
}

#[test]
fn test_is_square_false() {
    let rect = Rectangle::new(5.0, 3.0);
    assert!(!rect.is_square());
}

// --- can_hold tests ---

#[test]
fn test_can_hold_true() {
    let big = Rectangle::new(10.0, 8.0);
    let small = Rectangle::new(5.0, 4.0);
    assert!(big.can_hold(&small));
}

#[test]
fn test_can_hold_false_equal() {
    let r1 = Rectangle::new(5.0, 5.0);
    let r2 = Rectangle::new(5.0, 5.0);
    assert!(!r1.can_hold(&r2));
}

#[test]
fn test_can_hold_false_one_dimension() {
    let r1 = Rectangle::new(10.0, 3.0);
    let r2 = Rectangle::new(5.0, 4.0);
    assert!(!r1.can_hold(&r2));
}

// --- scale tests ---

#[test]
fn test_scale_up() {
    let mut rect = Rectangle::new(10.0, 5.0);
    rect.scale(2.0);
    assert!((rect.width - 20.0).abs() < f64::EPSILON);
    assert!((rect.height - 10.0).abs() < f64::EPSILON);
}

#[test]
fn test_scale_down() {
    let mut rect = Rectangle::new(10.0, 5.0);
    rect.scale(0.5);
    assert!((rect.width - 5.0).abs() < f64::EPSILON);
    assert!((rect.height - 2.5).abs() < f64::EPSILON);
}

// --- Debug trait test ---

#[test]
fn test_debug_trait() {
    let rect = Rectangle::new(3.0, 4.0);
    let debug_str = format!("{:?}", rect);
    assert!(debug_str.contains("Rectangle"));
}
