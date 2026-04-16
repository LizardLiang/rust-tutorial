# Lesson 05: Ownership and Borrowing

## Introduction

Ownership is Rust's most distinctive feature. It enables Rust to make memory
safety guarantees without needing a garbage collector. In this lesson, you'll
learn how ownership works, how to borrow values, and how to use slices.

## Ownership Rules

Rust enforces three ownership rules at compile time:

1. Each value in Rust has a single **owner**.
2. There can only be **one owner** at a time.
3. When the owner goes out of scope, the value is **dropped** (freed).

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 is MOVED to s2 — s1 is no longer valid!
    // println!("{}", s1); // ERROR: value used after move
    println!("{}", s2);    // OK
}
```

## Move Semantics

When you assign one variable to another (for heap-allocated types like `String`),
Rust **moves** the value rather than copying it. The original variable becomes
invalid. Stack-only types like `i32` implement `Copy` and are duplicated instead.

```rust
fn takes_ownership(s: String) {
    println!("{}", s);
}   // s is dropped here

fn makes_copy(n: i32) {
    println!("{}", n);
}   // n goes out of scope, nothing special happens

fn main() {
    let s = String::from("hello");
    takes_ownership(s);
    // s is no longer valid here

    let x = 5;
    makes_copy(x);
    // x is still valid here because i32 implements Copy
}
```

## Borrowing with References

Instead of transferring ownership, you can **borrow** a value using references:

- `&T` — an immutable (shared) reference. You can have many at once.
- `&mut T` — a mutable (exclusive) reference. Only one at a time.

```rust
fn calculate_length(s: &String) -> usize {
    s.len()
}   // s goes out of scope, but it doesn't own the String, so nothing happens

fn change(s: &mut String) {
    s.push_str(", world");
}

fn main() {
    let mut s = String::from("hello");
    let len = calculate_length(&s);
    println!("Length of '{}' is {}", s, len);

    change(&mut s);
    println!("Now s is: {}", s);
}
```

## The Borrow Checker Rules

The compiler enforces these rules:

- You can have **either** any number of `&T` **or** exactly one `&mut T` at a time.
- References must always be **valid** (no dangling references).

## Slices

Slices let you reference a contiguous sequence of elements without owning them:

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn sum_of_slice(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}
```

- `&str` is a string slice — a reference to part of a `String` (or a string literal).
- `&[i32]` is a slice of integers — a reference to part of a `Vec<i32>` or array.

## Lifetimes (Brief Introduction)

When a function returns a reference, Rust needs to know how long that reference
is valid. **Lifetime annotations** like `'a` tell the compiler the relationship
between input and output references:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}
```

The `'a` annotation says: the returned reference will live at least as long as
the shorter of `x` and `y`.

## Your Assignment

Open `workspace/05_ownership_and_borrowing/src/lib.rs` after running:

```
rust-tutorial init 05_ownership_and_borrowing
```

Implement the four functions described in the file, then check your work:

```
rust-tutorial check 05_ownership_and_borrowing
```
