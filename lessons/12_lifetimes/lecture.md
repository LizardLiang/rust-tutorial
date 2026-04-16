# Lesson 12: Lifetimes - Ensuring References Are Valid

## Introduction

Lifetimes are Rust's way of ensuring that references are always valid. Every
reference in Rust has a lifetime — the scope for which that reference is valid.
Most of the time, lifetimes are inferred, just like types. But sometimes we need
to annotate them explicitly.

## Why Lifetimes?

Consider this function:

```rust
fn longest(x: &str, y: &str) -> &str {  // ERROR: missing lifetime
    if x.len() > y.len() { x } else { y }
}
```

The compiler can't tell whether the returned reference comes from `x` or `y`,
so it doesn't know how long the return value is valid. We fix this with
lifetime annotations.

## Lifetime Annotations

Lifetime annotations describe the relationships between lifetimes of references.
They don't change how long references live — they just help the compiler verify
correctness.

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

The `'a` says: "the returned reference will be valid for at least as long as
both `x` and `y` are valid."

## Lifetime Elision Rules

The compiler applies three rules to infer lifetimes so you don't always have to
write them:

1. Each parameter that is a reference gets its own lifetime parameter.
2. If there is exactly one input lifetime parameter, that lifetime is assigned
   to all output lifetime parameters.
3. If one of the parameters is `&self` or `&mut self`, the lifetime of `self`
   is assigned to all output lifetime parameters.

These rules cover most cases. When they don't, you must annotate explicitly.

## Struct Lifetimes

Structs can hold references, but they need lifetime annotations:

```rust
struct ImportantExcerpt<'a> {
    part: &'a str,
}
```

This means an `ImportantExcerpt` cannot outlive the reference it holds in `part`.

## The Static Lifetime

The `'static` lifetime means the reference can live for the entire duration of
the program. All string literals have the `'static` lifetime:

```rust
let s: &'static str = "I live forever!";
```

## Combining Lifetimes with Generics

You can mix lifetime parameters with generic type parameters:

```rust
fn longest_with_announcement<'a, T: std::fmt::Display>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str {
    println!("Announcement: {}", ann);
    if x.len() > y.len() { x } else { y }
}
```

## Your Assignment

Open `workspace/12_lifetimes/src/lib.rs` after running:

```
rust-tutorial init 12_lifetimes
```

Implement the functions and structs described in the file, then check your work:

```
rust-tutorial check 12_lifetimes
```
