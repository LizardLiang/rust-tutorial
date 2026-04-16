# Lesson 01: Hello World - Your First Rust Program

## Introduction

Welcome to your first Rust lesson! In this lesson, you'll learn the absolute basics
of Rust: how to write functions, return values, and use basic types.

## Functions

In Rust, functions are declared with the `fn` keyword:

```rust
fn main() {
    println!("Hello, world!");
}
```

Functions can take parameters and return values:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // no semicolon = this is the return value
}
```

Notice that the last expression in a function (without a semicolon) is
implicitly returned. You can also use the `return` keyword explicitly.

## Types

Rust has several basic types:

- `i32` - 32-bit signed integer
- `f64` - 64-bit floating point
- `bool` - boolean (true/false)
- `String` - owned string
- `&str` - string slice (reference to a string)

## String Formatting

Use `format!()` to create formatted strings:

```rust
fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}
```

The `println!()` macro works the same way but prints to the console instead
of returning a String.

## Your Assignment

Open `workspace/01_hello_world/src/lib.rs` after running:

```
rust-tutorial init 01_hello_world
```

Implement the three functions described in the file, then check your work:

```
rust-tutorial check 01_hello_world
```
