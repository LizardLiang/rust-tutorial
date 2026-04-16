// Example: Using Rust collections
// Run with: rustc collections.rs && ./collections

use std::collections::HashMap;

fn count_chars(s: &str) -> HashMap<char, usize> {
    let mut counts = HashMap::new();
    for c in s.chars() {
        let count = counts.entry(c).or_insert(0);
        *count += 1;
    }
    counts
}

fn remove_duplicates(v: &[i32]) -> Vec<i32> {
    let mut seen = Vec::new();
    for &item in v {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    seen
}

fn main() {
    // Vec examples
    let mut fruits = vec!["apple", "banana", "cherry"];
    fruits.push("date");
    println!("Fruits: {:?}", fruits);

    // String examples
    let sentence = "the quick brown fox";
    let words: Vec<&str> = sentence.split_whitespace().collect();
    println!("Words: {:?}", words);

    // HashMap examples
    let counts = count_chars("hello");
    println!("Char counts in 'hello': {:?}", counts);

    // Remove duplicates
    let data = vec![1, 2, 3, 2, 1, 4];
    println!("Unique: {:?}", remove_duplicates(&data));
}
