use assignment_11_generics::*;

// --- largest tests ---

#[test]
fn test_largest_integers() {
    assert_eq!(largest(&[1, 5, 3, 9, 2]), Some(&9));
}

#[test]
fn test_largest_single_element() {
    assert_eq!(largest(&[42]), Some(&42));
}

#[test]
fn test_largest_empty_slice() {
    assert_eq!(largest::<i32>(&[]), None);
}

#[test]
fn test_largest_chars() {
    assert_eq!(largest(&['a', 'z', 'm']), Some(&'z'));
}

#[test]
fn test_largest_strings() {
    assert_eq!(largest(&["apple", "banana", "cherry"]), Some(&"cherry"));
}

#[test]
fn test_largest_duplicates() {
    assert_eq!(largest(&[5, 5, 5]), Some(&5));
}

// --- Pair tests ---

#[test]
fn test_pair_new() {
    let p = Pair::new(1, 2);
    assert_eq!(p.x, 1);
    assert_eq!(p.y, 2);
}

#[test]
fn test_pair_new_strings() {
    let p = Pair::new(String::from("hello"), String::from("world"));
    assert_eq!(p.x, "hello");
    assert_eq!(p.y, "world");
}

#[test]
fn test_cmp_display_x_larger() {
    let p = Pair::new(10, 5);
    assert_eq!(p.cmp_display(), "x is larger");
}

#[test]
fn test_cmp_display_y_larger() {
    let p = Pair::new(3, 7);
    assert_eq!(p.cmp_display(), "y is larger");
}

#[test]
fn test_cmp_display_equal() {
    let p = Pair::new(4, 4);
    assert_eq!(p.cmp_display(), "equal");
}

// --- filter_by tests ---

#[test]
fn test_filter_by_even() {
    let nums = vec![1, 2, 3, 4, 5, 6];
    let result = filter_by(&nums, |x| x % 2 == 0);
    assert_eq!(result, vec![&2, &4, &6]);
}

#[test]
fn test_filter_by_none_match() {
    let nums = vec![1, 3, 5];
    let result = filter_by(&nums, |x| x % 2 == 0);
    assert!(result.is_empty());
}

#[test]
fn test_filter_by_all_match() {
    let nums = vec![2, 4, 6];
    let result = filter_by(&nums, |x| x % 2 == 0);
    assert_eq!(result, vec![&2, &4, &6]);
}

#[test]
fn test_filter_by_strings() {
    let words = vec!["apple", "banana", "avocado", "blueberry"];
    let result = filter_by(&words, |w| w.starts_with('a'));
    assert_eq!(result, vec![&"apple", &"avocado"]);
}

#[test]
fn test_filter_by_empty() {
    let nums: Vec<i32> = vec![];
    let result = filter_by(&nums, |_| true);
    assert!(result.is_empty());
}
