# Lesson 13: Closures and Iterators - Functional Programming in Rust

## Introduction

Closures and iterators are two of Rust's most powerful features for writing
concise, expressive code. Closures are anonymous functions that can capture
their environment. Iterators provide a way to process sequences of elements
lazily and efficiently.

## Closure Syntax

Closures look like lambda functions in other languages:

```rust
let add_one = |x| x + 1;
let sum = |a, b| a + b;

// With type annotations:
let add_one = |x: i32| -> i32 { x + 1 };
```

Unlike functions, closures can capture variables from their enclosing scope:

```rust
let offset = 10;
let add_offset = |x| x + offset;
println!("{}", add_offset(5)); // 15
```

## Fn, FnMut, and FnOnce

Closures implement one or more of these traits based on how they capture values:

- **`Fn`** - borrows values immutably. Can be called multiple times.
- **`FnMut`** - borrows values mutably. Can be called multiple times.
- **`FnOnce`** - takes ownership of captured values. Can only be called once.

```rust
fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

let double = |x| x * 2;
println!("{}", apply_twice(double, 3)); // 12
```

## The Iterator Trait

Iterators implement the `Iterator` trait, which requires a `next()` method:

```rust
let v = vec![1, 2, 3];
let mut iter = v.iter();
assert_eq!(iter.next(), Some(&1));
assert_eq!(iter.next(), Some(&2));
assert_eq!(iter.next(), Some(&3));
assert_eq!(iter.next(), None);
```

## Iterator Adaptors

Iterator adaptors transform iterators into new iterators. They are lazy -
nothing happens until you consume the iterator.

```rust
let v = vec![1, 2, 3, 4, 5];

// map: transform each element
let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();

// filter: keep elements that match a predicate
let evens: Vec<&i32> = v.iter().filter(|x| *x % 2 == 0).collect();

// fold: reduce to a single value
let sum: i32 = v.iter().fold(0, |acc, x| acc + x);

// chain multiple adaptors
let result: i32 = v.iter()
    .filter(|x| *x % 2 == 0)
    .map(|x| x * x)
    .sum();
```

## Collecting Results

The `collect()` method consumes an iterator and collects results into a
collection. It can produce different collection types:

```rust
let v: Vec<i32> = (1..=5).collect();
let s: String = vec!['h', 'i'].into_iter().collect();
```

## Flat Map

`flat_map` maps each element to an iterator, then flattens the results:

```rust
let nested = vec![vec![1, 2], vec![3, 4]];
let flat: Vec<i32> = nested.iter().flat_map(|v| v.iter().copied()).collect();
// [1, 2, 3, 4]
```

## Your Assignment

Open `workspace/13_closures_and_iterators/src/lib.rs` after running:

```
rust-tutorial init 13_closures_and_iterators
```

Implement the functions described in the file, then check your work:

```
rust-tutorial check 13_closures_and_iterators
```
