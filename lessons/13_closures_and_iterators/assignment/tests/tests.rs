use assignment_13_closures_and_iterators::*;

// --- apply_twice tests ---

#[test]
fn test_apply_twice_double() {
    assert_eq!(apply_twice(|x| x * 2, 3), 12);
}

#[test]
fn test_apply_twice_add() {
    assert_eq!(apply_twice(|x| x + 10, 5), 25);
}

#[test]
fn test_apply_twice_square() {
    assert_eq!(apply_twice(|x| x * x, 2), 16);
}

#[test]
fn test_apply_twice_identity() {
    assert_eq!(apply_twice(|x| x, 42), 42);
}

// --- count_if tests ---

#[test]
fn test_count_if_even() {
    assert_eq!(count_if(&[1, 2, 3, 4, 5, 6], |x| x % 2 == 0), 3);
}

#[test]
fn test_count_if_none_match() {
    assert_eq!(count_if(&[1, 3, 5], |x| x % 2 == 0), 0);
}

#[test]
fn test_count_if_all_match() {
    assert_eq!(count_if(&[2, 4, 6], |x| x % 2 == 0), 3);
}

#[test]
fn test_count_if_empty() {
    assert_eq!(count_if::<i32, _>(&[], |_| true), 0);
}

#[test]
fn test_count_if_strings() {
    let words = vec!["apple", "banana", "avocado", "cherry"];
    assert_eq!(count_if(&words, |w| w.starts_with('a')), 2);
}

// --- sum_of_squares tests ---

#[test]
fn test_sum_of_squares_basic() {
    assert_eq!(sum_of_squares(&[1, 2, 3]), 14);
}

#[test]
fn test_sum_of_squares_single() {
    assert_eq!(sum_of_squares(&[5]), 25);
}

#[test]
fn test_sum_of_squares_empty() {
    assert_eq!(sum_of_squares(&[]), 0);
}

#[test]
fn test_sum_of_squares_negative() {
    assert_eq!(sum_of_squares(&[-1, -2, -3]), 14);
}

// --- flatten_and_sort tests ---

#[test]
fn test_flatten_and_sort_basic() {
    assert_eq!(flatten_and_sort(&[vec![3, 1], vec![4, 1, 5]]), vec![1, 1, 3, 4, 5]);
}

#[test]
fn test_flatten_and_sort_already_sorted() {
    assert_eq!(flatten_and_sort(&[vec![1, 2], vec![3, 4]]), vec![1, 2, 3, 4]);
}

#[test]
fn test_flatten_and_sort_empty_vecs() {
    assert_eq!(flatten_and_sort(&[vec![], vec![1], vec![]]), vec![1]);
}

#[test]
fn test_flatten_and_sort_all_empty() {
    let empty: &[Vec<i32>] = &[];
    assert_eq!(flatten_and_sort(empty), Vec::<i32>::new());
}

#[test]
fn test_flatten_and_sort_negative() {
    assert_eq!(flatten_and_sort(&[vec![3, -1], vec![-4, 2]]), vec![-4, -1, 2, 3]);
}

// --- running_total tests ---

#[test]
fn test_running_total_basic() {
    assert_eq!(running_total(&[1, 2, 3, 4]), vec![1, 3, 6, 10]);
}

#[test]
fn test_running_total_single() {
    assert_eq!(running_total(&[5]), vec![5]);
}

#[test]
fn test_running_total_empty() {
    assert_eq!(running_total(&[]), Vec::<i32>::new());
}

#[test]
fn test_running_total_negative() {
    assert_eq!(running_total(&[5, -3, 2]), vec![5, 2, 4]);
}

#[test]
fn test_running_total_all_same() {
    assert_eq!(running_total(&[1, 1, 1, 1]), vec![1, 2, 3, 4]);
}
