# Lesson 09: Collections in Rust

## Introduction

Rust's standard library provides several powerful collection types. Unlike arrays
and tuples, these collections store data on the heap and can grow or shrink at
runtime.

## Vec<T> - Growable Arrays

A `Vec<T>` is a growable, heap-allocated array:

```rust
let mut v: Vec<i32> = Vec::new();
v.push(1);
v.push(2);
v.push(3);

// Or use the vec! macro:
let v = vec![1, 2, 3];

// Access elements
let third = v[2];         // panics if out of bounds
let third = v.get(2);     // returns Option<&T>
```

Iterating over a Vec:

```rust
for value in &v {
    println!("{}", value);
}
```

## String

`String` is a growable, UTF-8 encoded string type:

```rust
let mut s = String::new();
s.push_str("hello");
s.push(' ');
s.push_str("world");

// Or from a literal
let s = String::from("hello world");
let s = "hello world".to_string();
```

Useful string methods:

```rust
let words: Vec<&str> = "hello world".split_whitespace().collect();
let lower = "HELLO".to_lowercase();
let trimmed = "  hello  ".trim();
```

## HashMap<K, V>

A `HashMap` stores key-value pairs with O(1) average lookup:

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(String::from("Alice"), 100);
scores.insert(String::from("Bob"), 85);

// Access values
if let Some(score) = scores.get("Alice") {
    println!("Alice's score: {}", score);
}
```

## The Entry API

The entry API lets you handle the case where a key may or may not exist:

```rust
use std::collections::HashMap;

let text = "hello world hello";
let mut word_count = HashMap::new();

for word in text.split_whitespace() {
    let count = word_count.entry(word.to_string()).or_insert(0);
    *count += 1;
}
// word_count: {"hello": 2, "world": 1}
```

`or_insert()` inserts a default value if the key doesn't exist, and returns
a mutable reference to the value in either case.

## Iterating Collections

Rust iterators are powerful and composable:

```rust
let v = vec![1, 2, 3, 4, 5];

// Filter and collect
let evens: Vec<i32> = v.iter().filter(|&&x| x % 2 == 0).cloned().collect();

// Map and collect
let doubled: Vec<i32> = v.iter().map(|&x| x * 2).collect();

// Sum
let total: i32 = v.iter().sum();
```

## Your Assignment

Open `workspace/09_collections/src/lib.rs` after running:

```
rust-tutorial init 09_collections
```

Implement the four functions described in the file, then check your work:

```
rust-tutorial check 09_collections
```
