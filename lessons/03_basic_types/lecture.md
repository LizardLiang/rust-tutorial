# Lesson 03: Basic Types

## Introduction

Rust is a statically typed language, which means every value has a type known
at compile time. In this lesson, you'll learn about Rust's fundamental data types.

## Integer Types

Rust has signed and unsigned integers of various sizes:

| Signed | Unsigned | Size    |
|--------|----------|---------|
| i8     | u8       | 8-bit   |
| i16    | u16      | 16-bit  |
| i32    | u32      | 32-bit  |
| i64    | u64      | 64-bit  |
| i128   | u128     | 128-bit |
| isize  | usize    | pointer |

The default integer type is `i32`. You can use underscores for readability:

```rust
let million = 1_000_000;
let hex = 0xff;
let binary = 0b1010;
```

## Floating-Point Types

Rust has two floating-point types: `f32` and `f64` (the default):

```rust
let x = 2.0;       // f64
let y: f32 = 3.0;  // f32
```

## Boolean

The `bool` type has two values: `true` and `false`:

```rust
let is_active = true;
let is_done: bool = false;
```

## Character

The `char` type represents a single Unicode scalar value:

```rust
let c = 'z';
let heart = '\u{2764}';
let emoji = '\u{1F600}';
```

## Tuples

Tuples group multiple values of different types into one compound type:

```rust
let tup: (i32, f64, bool) = (500, 6.4, true);

// Destructuring
let (x, y, z) = tup;

// Dot notation access
let five_hundred = tup.0;
let six_point_four = tup.1;
```

## Arrays

Arrays contain multiple values of the **same** type with a fixed length:

```rust
let arr = [1, 2, 3, 4, 5];
let first = arr[0];
let len = arr.len();

// Type annotation: [type; length]
let zeros: [i32; 3] = [0, 0, 0];

// Initialize all elements to the same value
let fives = [5; 10];  // [5, 5, 5, 5, 5, 5, 5, 5, 5, 5]
```

You can pass arrays by reference using `&[i32; N]`:

```rust
fn sum(arr: &[i32; 3]) -> i32 {
    arr[0] + arr[1] + arr[2]
}
```

## Your Assignment

Open `workspace/03_basic_types/src/lib.rs` after running:

```
rust-tutorial init 03_basic_types
```

Implement the four functions described in the file, then check your work:

```
rust-tutorial check 03_basic_types
```
