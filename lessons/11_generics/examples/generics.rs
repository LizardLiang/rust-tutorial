// Example: Generics in Rust
// Run with: rustc generics.rs && ./generics

use std::fmt::Display;

fn largest<T: PartialOrd>(list: &[T]) -> Option<&T> {
    if list.is_empty() {
        return None;
    }
    let mut max = &list[0];
    for item in &list[1..] {
        if item > max {
            max = item;
        }
    }
    Some(max)
}

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Pair<T> {
        Pair { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) -> String {
        if self.x > self.y {
            format!("x = {} is larger", self.x)
        } else if self.y > self.x {
            format!("y = {} is larger", self.y)
        } else {
            format!("x and y are equal: {}", self.x)
        }
    }
}

fn filter_by<T, F>(list: &[T], predicate: F) -> Vec<&T>
where
    F: Fn(&T) -> bool,
{
    list.iter().filter(|item| predicate(item)).collect()
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {:?}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {:?}", largest(&chars));

    let pair = Pair::new(10, 20);
    println!("{}", pair.cmp_display());

    let evens = filter_by(&numbers, |n| n % 2 == 0);
    println!("Even numbers: {:?}", evens);
}
