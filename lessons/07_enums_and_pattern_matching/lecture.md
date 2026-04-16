# Lesson 07: Enums and Pattern Matching

## Introduction

Enums let you define a type by listing its possible variants. Combined with
Rust's powerful `match` expression, enums provide a safe and expressive way
to handle different cases.

## Defining Enums

A simple enum lists its variants:

```rust
enum Direction {
    North,
    South,
    East,
    West,
}

let heading = Direction::North;
```

## Enums with Data

Enum variants can hold data of different types:

```rust
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },   // named fields (like a struct)
    Write(String),              // a single String
    ChangeColor(i32, i32, i32), // three i32 values
}
```

## Pattern Matching with `match`

The `match` expression compares a value against a series of patterns:

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

`match` is **exhaustive** — you must handle every variant. The compiler will
error if you forget one.

## Destructuring Enum Data

You can extract data from enum variants in a match arm:

```rust
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rectangle(w, h) => w * h,
    }
}
```

## The `Option<T>` Type

Rust has no null values. Instead, it uses the `Option<T>` enum:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Use it to represent values that may or may not exist:

```rust
fn find_first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}
```

## `if let` for Single-Pattern Matching

When you only care about one variant, `if let` is more concise than `match`:

```rust
let value: Option<i32> = Some(42);

if let Some(n) = value {
    println!("Got: {}", n);
} else {
    println!("Got nothing");
}
```

## Your Assignment

Open `workspace/07_enums_and_pattern_matching/src/lib.rs` after running:

```
rust-tutorial init 07_enums_and_pattern_matching
```

Implement the enums and functions described in the file, then check your work:

```
rust-tutorial check 07_enums_and_pattern_matching
```
