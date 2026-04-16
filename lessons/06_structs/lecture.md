# Lesson 06: Structs

## Introduction

Structs let you create custom data types by grouping related values together.
Combined with `impl` blocks, they form the foundation of data modeling in Rust.

## Defining Structs

A struct groups named fields together:

```rust
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}
```

Create an instance by specifying values for each field:

```rust
let user = User {
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    active: true,
    sign_in_count: 1,
};
```

## Impl Blocks and Methods

Methods are functions defined inside an `impl` block. They receive `&self`,
`&mut self`, or `self` as their first parameter:

```rust
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // Method: called on an instance with rect.area()
    fn area(&self) -> f64 {
        self.width * self.height
    }

    // Method that mutates the struct
    fn double(&mut self) {
        self.width *= 2.0;
        self.height *= 2.0;
    }
}
```

## Associated Functions

Functions in an `impl` block that do **not** take `self` are called
**associated functions**. They are often used as constructors:

```rust
impl Rectangle {
    fn new(width: f64, height: f64) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: f64) -> Rectangle {
        Rectangle { width: size, height: size }
    }
}

// Called with :: syntax
let rect = Rectangle::new(10.0, 5.0);
let sq = Rectangle::square(4.0);
```

## Tuple Structs

Tuple structs have fields but no named keys:

```rust
struct Color(i32, i32, i32);
struct Point(f64, f64, f64);

let black = Color(0, 0, 0);
let origin = Point(0.0, 0.0, 0.0);
println!("Red component: {}", black.0);
```

## The Debug Trait

Derive `Debug` to enable printing structs with `{:?}`:

```rust
#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

fn main() {
    let rect = Rectangle { width: 3.0, height: 4.0 };
    println!("rect is {:?}", rect);
    // Output: rect is Rectangle { width: 3.0, height: 4.0 }
}
```

## Your Assignment

Open `workspace/06_structs/src/lib.rs` after running:

```
rust-tutorial init 06_structs
```

Implement the `Rectangle` struct and its methods, then check your work:

```
rust-tutorial check 06_structs
```
