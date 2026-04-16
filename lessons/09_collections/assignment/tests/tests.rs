use std::collections::HashMap;
use assignment_09_collections::*;

// --- word_count tests ---

#[test]
fn test_word_count_basic() {
    let result = word_count("hello world hello");
    assert_eq!(result.get("hello"), Some(&2));
    assert_eq!(result.get("world"), Some(&1));
}

#[test]
fn test_word_count_case_insensitive() {
    let result = word_count("Hello HELLO hello");
    assert_eq!(result.get("hello"), Some(&3));
    assert_eq!(result.len(), 1);
}

#[test]
fn test_word_count_empty() {
    let result = word_count("");
    assert!(result.is_empty());
}

#[test]
fn test_word_count_single_word() {
    let result = word_count("rust");
    assert_eq!(result.get("rust"), Some(&1));
    assert_eq!(result.len(), 1);
}

// --- unique_elements tests ---

#[test]
fn test_unique_elements_with_duplicates() {
    assert_eq!(unique_elements(&[1, 2, 3, 2, 1]), vec![1, 2, 3]);
}

#[test]
fn test_unique_elements_no_duplicates() {
    assert_eq!(unique_elements(&[4, 5, 6]), vec![4, 5, 6]);
}

#[test]
fn test_unique_elements_empty() {
    let empty: Vec<i32> = vec![];
    assert_eq!(unique_elements(&[]), empty);
}

#[test]
fn test_unique_elements_all_same() {
    assert_eq!(unique_elements(&[7, 7, 7, 7]), vec![7]);
}

#[test]
fn test_unique_elements_preserves_order() {
    assert_eq!(unique_elements(&[3, 1, 2, 1, 3]), vec![3, 1, 2]);
}

// --- most_frequent tests ---

#[test]
fn test_most_frequent_basic() {
    assert_eq!(most_frequent(&[1, 2, 2, 3, 3, 3]), Some(3));
}

#[test]
fn test_most_frequent_single() {
    assert_eq!(most_frequent(&[42]), Some(42));
}

#[test]
fn test_most_frequent_empty() {
    assert_eq!(most_frequent(&[]), None);
}

#[test]
fn test_most_frequent_all_same() {
    assert_eq!(most_frequent(&[5, 5, 5]), Some(5));
}

// --- merge_vecs tests ---

#[test]
fn test_merge_vecs_basic() {
    assert_eq!(merge_vecs(&[1, 3, 5], &[2, 4, 6]), vec![1, 2, 3, 4, 5, 6]);
}

#[test]
fn test_merge_vecs_first_empty() {
    assert_eq!(merge_vecs(&[], &[1, 2, 3]), vec![1, 2, 3]);
}

#[test]
fn test_merge_vecs_second_empty() {
    assert_eq!(merge_vecs(&[1, 2, 3], &[]), vec![1, 2, 3]);
}

#[test]
fn test_merge_vecs_both_empty() {
    let empty: Vec<i32> = vec![];
    assert_eq!(merge_vecs(&[], &[]), empty);
}

#[test]
fn test_merge_vecs_with_duplicates() {
    assert_eq!(merge_vecs(&[1, 2, 3], &[2, 3, 4]), vec![1, 2, 2, 3, 3, 4]);
}

#[test]
fn test_merge_vecs_negative_numbers() {
    assert_eq!(merge_vecs(&[-5, -1, 0], &[-3, 2, 4]), vec![-5, -3, -1, 0, 2, 4]);
}
