// Example: Closures and Iterators in Rust
// Run with: rustc closures_iterators.rs && ./closures_iterators

fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

fn count_if<T, F: Fn(&T) -> bool>(list: &[T], predicate: F) -> usize {
    list.iter().filter(|item| predicate(item)).count()
}

fn sum_of_squares(numbers: &[i32]) -> i32 {
    numbers.iter().map(|x| x * x).sum()
}

fn flatten_and_sort(nested: &[Vec<i32>]) -> Vec<i32> {
    let mut result: Vec<i32> = nested.iter().flat_map(|v| v.iter().copied()).collect();
    result.sort();
    result
}

fn running_total(numbers: &[i32]) -> Vec<i32> {
    let mut sum = 0;
    numbers
        .iter()
        .map(|x| {
            sum += x;
            sum
        })
        .collect()
}

fn main() {
    // Closures
    let double = |x| x * 2;
    println!("apply_twice(double, 3) = {}", apply_twice(double, 3));
    println!("apply_twice(|x| x + 10, 5) = {}", apply_twice(|x| x + 10, 5));

    // Counting with predicates
    let numbers = vec![1, 2, 3, 4, 5, 6];
    println!("Even count: {}", count_if(&numbers, |x| x % 2 == 0));

    // Sum of squares
    println!("Sum of squares [1,2,3]: {}", sum_of_squares(&[1, 2, 3]));

    // Flatten and sort
    let nested = vec![vec![3, 1], vec![4, 1], vec![5, 9]];
    println!("Flattened and sorted: {:?}", flatten_and_sort(&nested));

    // Running total
    println!("Running total [1,2,3,4]: {:?}", running_total(&[1, 2, 3, 4]));
}
