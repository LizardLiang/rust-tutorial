# Lesson 11: Generics - Writing Flexible, Reusable Code

## Introduction

Generics let you write code that works with many different types without
duplicating logic. Instead of writing separate functions for `i32`, `f64`,
`String`, etc., you write the function once with a type parameter.

## Generic Functions

A generic function declares one or more type parameters in angle brackets:

```rust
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
```

The `T: PartialOrd` is a **trait bound** — it means "T can be any type, as
long as it implements `PartialOrd`." Without this bound, the compiler wouldn't
know that `>` works on `T`.

## Generic Structs

Structs can also have type parameters:

```rust
struct Point<T> {
    x: T,
    y: T,
}

let integer_point = Point { x: 5, y: 10 };
let float_point = Point { x: 1.0, y: 4.0 };
```

You can have multiple type parameters:

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}
```

## Implementing Methods on Generic Structs

```rust
impl<T> Point<T> {
    fn new(x: T, y: T) -> Point<T> {
        Point { x, y }
    }
}
```

You can also constrain methods to only work when `T` satisfies certain bounds:

```rust
impl<T: std::fmt::Display + PartialOrd> Point<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("x = {} is largest", self.x);
        } else {
            println!("y = {} is largest", self.y);
        }
    }
}
```

## Generic Enums

You've already used generic enums! `Option<T>` and `Result<T, E>` are generic:

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

## Where Clauses

For complex trait bounds, use a `where` clause for clarity:

```rust
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    // ...
}
```

This is equivalent to putting the bounds inline but is much more readable
when you have multiple parameters with multiple bounds.

## Your Assignment

Open `workspace/11_generics/src/lib.rs` after running:

```
rust-tutorial init 11_generics
```

Implement the functions and structs described in the file, then check your work:

```
rust-tutorial check 11_generics
```
