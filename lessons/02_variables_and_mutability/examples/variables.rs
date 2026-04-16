// Example: Variables, mutability, constants, and shadowing
// Run with: rustc variables.rs && ./variables

const MAX_SCORE: i32 = 100;

fn shadowing_demo() -> i32 {
    let x = 5;
    let x = x + 1;  // shadow with 6
    let x = x * 2;  // shadow with 12
    x
}

fn mutability_demo() -> i32 {
    let mut counter = 0;
    counter += 1;
    counter += 1;
    counter += 1;
    counter
}

fn type_inference_demo() {
    let integer = 42;         // i32 inferred
    let float = 3.14;         // f64 inferred
    let flag = true;          // bool inferred
    let explicit: i64 = 100;  // explicitly typed

    println!("integer: {}", integer);
    println!("float: {}", float);
    println!("flag: {}", flag);
    println!("explicit i64: {}", explicit);
}

fn main() {
    println!("Shadowing result: {}", shadowing_demo());
    println!("Mutability counter: {}", mutability_demo());
    println!("MAX_SCORE constant: {}", MAX_SCORE);
    type_inference_demo();
}
