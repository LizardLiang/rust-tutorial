# Lesson 08: Error Handling in Rust

## Introduction

Rust takes a unique approach to error handling. Instead of exceptions, Rust uses
the type system to represent errors as values. This makes error handling explicit
and forces you to deal with potential failures at compile time.

## panic! - Unrecoverable Errors

When something goes catastrophically wrong, you can use `panic!` to crash the program:

```rust
fn main() {
    panic!("Something went terribly wrong!");
}
```

Use `panic!` only for truly unrecoverable situations. For expected errors, use
`Result` or `Option` instead.

## Option<T> - Representing Absence

`Option<T>` represents a value that might or might not exist:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

Use it when a value is legitimately optional:

```rust
fn find_char(s: &str, c: char) -> Option<usize> {
    for (i, ch) in s.chars().enumerate() {
        if ch == c {
            return Some(i);
        }
    }
    None
}
```

## Result<T, E> - Recoverable Errors

`Result<T, E>` represents an operation that can succeed or fail:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Example:

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}
```

## unwrap() and expect()

These methods extract the value from `Option` or `Result`, but panic if there's
no value or an error:

```rust
let value = some_option.unwrap();           // panics with generic message
let value = some_option.expect("missing!"); // panics with your message
```

They're fine for prototyping but should be replaced with proper error handling
in production code.

## The ? Operator

The `?` operator is syntactic sugar for propagating errors. It returns the error
early if present, or unwraps the success value:

```rust
fn read_and_parse(s: &str) -> Result<i32, String> {
    let number = s.parse::<i32>().map_err(|e| e.to_string())?;
    Ok(number * 2)
}
```

This is equivalent to:

```rust
fn read_and_parse(s: &str) -> Result<i32, String> {
    let number = match s.parse::<i32>() {
        Ok(n) => n,
        Err(e) => return Err(e.to_string()),
    };
    Ok(number * 2)
}
```

## Custom Errors

You can define your own error types:

```rust
#[derive(Debug)]
enum AppError {
    NotFound(String),
    ParseError(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            AppError::NotFound(msg) => write!(f, "Not found: {}", msg),
            AppError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}
```

## Your Assignment

Open `workspace/08_error_handling/src/lib.rs` after running:

```
rust-tutorial init 08_error_handling
```

Implement the four functions described in the file, then check your work:

```
rust-tutorial check 08_error_handling
```
