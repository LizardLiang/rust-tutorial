// Example: Basic types in Rust
// Run with: rustc types.rs && ./types

fn tuple_example() {
    let person: (&str, i32, bool) = ("Alice", 30, true);
    let (name, age, active) = person;
    println!("{} is {} years old, active: {}", name, age, active);
    println!("Name via dot notation: {}", person.0);
}

fn array_example() {
    let numbers = [10, 20, 30, 40, 50];
    let mut sum = 0;
    for n in &numbers {
        sum += n;
    }
    println!("Array: {:?}", numbers);
    println!("Sum: {}", sum);
    println!("First: {}, Last: {}", numbers[0], numbers[4]);
}

fn numeric_types() {
    let small: i8 = 127;
    let medium: i32 = 2_000_000;
    let big: i64 = 9_000_000_000;
    let unsigned: u32 = 42;
    let float: f64 = 3.14159;

    println!("i8: {}, i32: {}, i64: {}", small, medium, big);
    println!("u32: {}, f64: {}", unsigned, float);
}

fn main() {
    tuple_example();
    array_example();
    numeric_types();
}
