use assignment_05_ownership_and_borrowing::*;

// --- first_word tests ---

#[test]
fn test_first_word_two_words() {
    assert_eq!(first_word("hello world"), "hello");
}

#[test]
fn test_first_word_single_word() {
    assert_eq!(first_word("single"), "single");
}

#[test]
fn test_first_word_multiple_words() {
    assert_eq!(first_word("the quick brown fox"), "the");
}

#[test]
fn test_first_word_empty_string() {
    assert_eq!(first_word(""), "");
}

#[test]
fn test_first_word_leading_space() {
    assert_eq!(first_word(" leading"), "");
}

// --- longest tests ---

#[test]
fn test_longest_first_is_longer() {
    assert_eq!(longest("abcdef", "abc"), "abcdef");
}

#[test]
fn test_longest_second_is_longer() {
    assert_eq!(longest("hi", "hello"), "hello");
}

#[test]
fn test_longest_equal_length() {
    assert_eq!(longest("abc", "xyz"), "abc");
}

// --- push_to_vec tests ---

#[test]
fn test_push_to_vec_basic() {
    let mut v = vec![1, 2, 3];
    push_to_vec(&mut v, 4);
    assert_eq!(v, vec![1, 2, 3, 4]);
}

#[test]
fn test_push_to_vec_empty() {
    let mut v: Vec<i32> = vec![];
    push_to_vec(&mut v, 42);
    assert_eq!(v, vec![42]);
}

// --- sum_slice tests ---

#[test]
fn test_sum_slice_basic() {
    assert_eq!(sum_slice(&[1, 2, 3, 4]), 10);
}

#[test]
fn test_sum_slice_empty() {
    assert_eq!(sum_slice(&[]), 0);
}

#[test]
fn test_sum_slice_single() {
    assert_eq!(sum_slice(&[99]), 99);
}

#[test]
fn test_sum_slice_negative() {
    assert_eq!(sum_slice(&[-1, -2, -3]), -6);
}

#[test]
fn test_sum_slice_mixed() {
    assert_eq!(sum_slice(&[-5, 5, -10, 10]), 0);
}
