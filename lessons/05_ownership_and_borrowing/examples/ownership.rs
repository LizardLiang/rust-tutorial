// Example: Ownership, borrowing, and slices
// Run with: rustc ownership.rs && ./ownership

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

fn push_to_vec(vec: &mut Vec<i32>, value: i32) {
    vec.push(value);
}

fn sum_slice(slice: &[i32]) -> i32 {
    slice.iter().sum()
}

fn main() {
    // first_word
    let sentence = "hello world";
    println!("First word of '{}': '{}'", sentence, first_word(sentence));
    println!("First word of 'single': '{}'", first_word("single"));

    // longest
    let s1 = "long string";
    let s2 = "hi";
    println!("Longest of '{}' and '{}': '{}'", s1, s2, longest(s1, s2));

    // push_to_vec
    let mut v = vec![1, 2, 3];
    push_to_vec(&mut v, 4);
    println!("After push: {:?}", v);

    // sum_slice
    let nums = [10, 20, 30, 40];
    println!("Sum of {:?}: {}", nums, sum_slice(&nums));
}
