use assignment_08_error_handling::*;

// --- parse_number tests ---

#[test]
fn test_parse_number_valid() {
    assert_eq!(parse_number("42"), Ok(42));
}

#[test]
fn test_parse_number_negative() {
    assert_eq!(parse_number("-7"), Ok(-7));
}

#[test]
fn test_parse_number_zero() {
    assert_eq!(parse_number("0"), Ok(0));
}

#[test]
fn test_parse_number_invalid_text() {
    let result = parse_number("abc");
    assert!(result.is_err());
    assert!(result.unwrap_err().to_lowercase().contains("invalid"));
}

#[test]
fn test_parse_number_empty_string() {
    let result = parse_number("");
    assert!(result.is_err());
}

#[test]
fn test_parse_number_float_string() {
    let result = parse_number("3.14");
    assert!(result.is_err());
}

// --- divide tests ---

#[test]
fn test_divide_normal() {
    assert_eq!(divide(10.0, 2.0), Ok(5.0));
}

#[test]
fn test_divide_by_zero() {
    let result = divide(1.0, 0.0);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_lowercase().contains("zero"));
}

#[test]
fn test_divide_negative() {
    assert_eq!(divide(-10.0, 2.0), Ok(-5.0));
}

#[test]
fn test_divide_zero_numerator() {
    assert_eq!(divide(0.0, 5.0), Ok(0.0));
}

// --- find_element tests ---

#[test]
fn test_find_element_found() {
    assert_eq!(find_element(&[10, 20, 30], 20), Some(1));
}

#[test]
fn test_find_element_first() {
    assert_eq!(find_element(&[5, 10, 15], 5), Some(0));
}

#[test]
fn test_find_element_last() {
    assert_eq!(find_element(&[5, 10, 15], 15), Some(2));
}

#[test]
fn test_find_element_not_found() {
    assert_eq!(find_element(&[1, 2, 3], 99), None);
}

#[test]
fn test_find_element_empty_slice() {
    assert_eq!(find_element(&[], 1), None);
}

#[test]
fn test_find_element_duplicates_returns_first() {
    assert_eq!(find_element(&[1, 2, 2, 3], 2), Some(1));
}

// --- safe_average tests ---

#[test]
fn test_safe_average_normal() {
    assert_eq!(safe_average(&[1.0, 2.0, 3.0]), Ok(2.0));
}

#[test]
fn test_safe_average_single() {
    assert_eq!(safe_average(&[5.0]), Ok(5.0));
}

#[test]
fn test_safe_average_empty() {
    let result = safe_average(&[]);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_lowercase().contains("empty"));
}

#[test]
fn test_safe_average_negative() {
    assert_eq!(safe_average(&[-2.0, -4.0]), Ok(-3.0));
}
