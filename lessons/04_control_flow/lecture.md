# Lesson 04: Control Flow

## Introduction

Control flow lets you decide which code runs based on conditions, and lets you
repeat code in loops. Rust has several control flow constructs, each with its
own strengths.

## if / else

The `if` expression works as you'd expect, but conditions don't need parentheses:

```rust
let number = 7;

if number > 5 {
    println!("greater than 5");
} else if number > 0 {
    println!("positive but not greater than 5");
} else {
    println!("zero or negative");
}
```

Since `if` is an expression in Rust, you can use it on the right side of a `let`:

```rust
let result = if condition { 5 } else { 10 };
```

## if let

`if let` is a convenient shorthand for pattern matching a single case:

```rust
let some_value: Option<i32> = Some(42);

if let Some(x) = some_value {
    println!("Got a value: {}", x);
}
```

## Loops

### loop

The `loop` keyword creates an infinite loop. Use `break` to exit:

```rust
let mut counter = 0;
let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;  // break with a value
    }
};
```

### while

A `while` loop runs as long as a condition is true:

```rust
let mut number = 3;
while number != 0 {
    println!("{}!", number);
    number -= 1;
}
```

### for

The `for` loop iterates over a collection or range:

```rust
// Iterating over a range
for i in 0..5 {
    println!("{}", i);  // 0, 1, 2, 3, 4
}

// Inclusive range
for i in 1..=5 {
    println!("{}", i);  // 1, 2, 3, 4, 5
}

// Iterating over an array
let arr = [10, 20, 30];
for element in &arr {
    println!("{}", element);
}
```

## match

`match` is Rust's powerful pattern matching construct:

```rust
let number = 13;

match number {
    1 => println!("one"),
    2..=12 => println!("between 2 and 12"),
    13 => println!("thirteen!"),
    _ => println!("something else"),
}
```

The `_` pattern matches anything and is used as a catch-all.

## String Operations

You'll often combine control flow with strings:

```rust
let result = String::from("hello");
let result = format!("{}", 42);  // "42"
let result = n.to_string();      // convert number to string
```

## Your Assignment

Open `workspace/04_control_flow/src/lib.rs` after running:

```
rust-tutorial init 04_control_flow
```

Implement the four functions described in the file, then check your work:

```
rust-tutorial check 04_control_flow
```
