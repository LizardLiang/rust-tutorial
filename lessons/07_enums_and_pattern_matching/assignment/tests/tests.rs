use assignment_07_enums_and_pattern_matching::*;

// --- coin_value tests ---

#[test]
fn test_coin_value_penny() {
    assert_eq!(coin_value(&Coin::Penny), 1);
}

#[test]
fn test_coin_value_nickel() {
    assert_eq!(coin_value(&Coin::Nickel), 5);
}

#[test]
fn test_coin_value_dime() {
    assert_eq!(coin_value(&Coin::Dime), 10);
}

#[test]
fn test_coin_value_quarter() {
    assert_eq!(coin_value(&Coin::Quarter), 25);
}

// --- total_value tests ---

#[test]
fn test_total_value_mixed() {
    let coins = [Coin::Penny, Coin::Nickel, Coin::Dime, Coin::Quarter];
    assert_eq!(total_value(&coins), 41);
}

#[test]
fn test_total_value_empty() {
    let coins: Vec<Coin> = vec![];
    assert_eq!(total_value(&coins), 0);
}

#[test]
fn test_total_value_all_quarters() {
    let coins = [Coin::Quarter, Coin::Quarter, Coin::Quarter];
    assert_eq!(total_value(&coins), 75);
}

// --- shape_area tests ---

#[test]
fn test_shape_area_circle() {
    let area = shape_area(&Shape::Circle(1.0));
    assert!((area - std::f64::consts::PI).abs() < 1e-10);
}

#[test]
fn test_shape_area_circle_radius_5() {
    let area = shape_area(&Shape::Circle(5.0));
    let expected = std::f64::consts::PI * 25.0;
    assert!((area - expected).abs() < 1e-10);
}

#[test]
fn test_shape_area_rectangle() {
    let area = shape_area(&Shape::Rectangle(4.0, 6.0));
    assert!((area - 24.0).abs() < 1e-10);
}

#[test]
fn test_shape_area_rectangle_square() {
    let area = shape_area(&Shape::Rectangle(5.0, 5.0));
    assert!((area - 25.0).abs() < 1e-10);
}

#[test]
fn test_shape_area_triangle_345() {
    // 3-4-5 right triangle: area = 6.0
    let area = shape_area(&Shape::Triangle(3.0, 4.0, 5.0));
    assert!((area - 6.0).abs() < 1e-10);
}

#[test]
fn test_shape_area_equilateral_triangle() {
    // Equilateral triangle side 2: area = sqrt(3)
    let area = shape_area(&Shape::Triangle(2.0, 2.0, 2.0));
    let expected = 3.0_f64.sqrt();
    assert!((area - expected).abs() < 1e-10);
}

// --- find_largest tests ---

#[test]
fn test_find_largest_basic() {
    assert_eq!(find_largest(&[3, 7, 2, 9, 1]), Some(9));
}

#[test]
fn test_find_largest_empty() {
    assert_eq!(find_largest(&[]), None);
}

#[test]
fn test_find_largest_single() {
    assert_eq!(find_largest(&[42]), Some(42));
}

#[test]
fn test_find_largest_negative() {
    assert_eq!(find_largest(&[-5, -1, -10, -3]), Some(-1));
}

#[test]
fn test_find_largest_duplicates() {
    assert_eq!(find_largest(&[5, 5, 5]), Some(5));
}
