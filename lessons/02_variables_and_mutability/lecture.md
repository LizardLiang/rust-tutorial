# Lesson 02: Variables and Mutability

## Introduction

In Rust, variables are immutable by default. This is one of Rust's key design
decisions that helps you write safe and concurrent code. In this lesson, you'll
learn about variable bindings, mutability, constants, shadowing, and type inference.

## Let Bindings

You declare variables with the `let` keyword:

```rust
let x = 5;
let name = "Alice";
```

By default, these variables are **immutable** - you cannot change their value
after they are bound:

```rust
let x = 5;
// x = 6;  // ERROR: cannot assign twice to immutable variable
```

## Mutability

To make a variable mutable, use the `mut` keyword:

```rust
let mut x = 5;
x = 6;      // OK!
x += 10;    // OK! x is now 16
x *= 2;     // OK! x is now 32
```

## Constants

Constants are declared with `const` and must always have a type annotation.
They can never be mutable and must be set to a constant expression:

```rust
const MAX_POINTS: i32 = 100_000;
const PI: f64 = 3.14159;
```

Constants differ from immutable variables in that:
- They must have a type annotation
- They can be declared in any scope, including global scope
- They can only be set to a constant expression (not computed at runtime)

## Shadowing

You can declare a new variable with the same name as a previous variable.
The new variable **shadows** the old one:

```rust
let x = 5;
let x = x + 1;   // x is now 6
let x = x * 2;   // x is now 12
```

Shadowing is different from `mut` because:
- You are creating a new variable each time (using `let` again)
- You can change the type of the value while keeping the same name

```rust
let spaces = "   ";        // &str
let spaces = spaces.len(); // usize - different type, same name!
```

## Type Inference

Rust can usually infer the type of a variable from its value:

```rust
let x = 5;       // i32 (default integer type)
let y = 2.0;     // f64 (default float type)
let active = true; // bool
```

You can also specify the type explicitly:

```rust
let x: i64 = 5;
let y: f32 = 2.0;
```

## Your Assignment

Open `workspace/02_variables_and_mutability/src/lib.rs` after running:

```
rust-tutorial init 02_variables_and_mutability
```

Implement the three functions described in the file, then check your work:

```
rust-tutorial check 02_variables_and_mutability
```
