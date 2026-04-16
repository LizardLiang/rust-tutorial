# Lesson 10: Traits in Rust

## Introduction

Traits define shared behavior across types. They are similar to interfaces in
other languages but more powerful. Traits are one of Rust's most important
features for writing generic and reusable code.

## Defining a Trait

A trait defines a set of methods that a type must implement:

```rust
trait Greet {
    fn hello(&self) -> String;
}
```

## Implementing a Trait

You implement a trait for a specific type using `impl Trait for Type`:

```rust
struct Person {
    name: String,
}

impl Greet for Person {
    fn hello(&self) -> String {
        format!("Hi, I'm {}!", self.name)
    }
}
```

## Default Methods

Traits can provide default implementations:

```rust
trait Greet {
    fn name(&self) -> &str;

    fn hello(&self) -> String {
        format!("Hello, my name is {}", self.name())
    }
}
```

Types can override default methods or use them as-is.

## Trait Bounds

You can use traits to constrain generic types:

```rust
// Using impl Trait syntax (simpler)
fn print_greeting(item: &impl Greet) {
    println!("{}", item.hello());
}

// Using trait bound syntax (more flexible)
fn print_greeting<T: Greet>(item: &T) {
    println!("{}", item.hello());
}
```

## Trait Objects with dyn

For dynamic dispatch, use trait objects with `dyn`:

```rust
fn get_greeter(is_formal: bool) -> Box<dyn Greet> {
    if is_formal {
        Box::new(FormalPerson { name: "Dr. Smith".into() })
    } else {
        Box::new(CasualPerson { name: "Bob".into() })
    }
}
```

You can also use `&dyn Trait` for borrowed trait objects:

```rust
fn largest_greeting(items: &[&dyn Greet]) -> String {
    items.iter()
        .map(|item| item.hello())
        .max_by_key(|s| s.len())
        .unwrap_or_default()
}
```

## Derive Macros

Rust can automatically implement some common traits using `#[derive]`:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}
```

Common derivable traits: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`,
`Hash`, `Default`.

## Your Assignment

Open `workspace/10_traits/src/lib.rs` after running:

```
rust-tutorial init 10_traits
```

Implement the traits, structs, and functions described in the file, then check:

```
rust-tutorial check 10_traits
```
