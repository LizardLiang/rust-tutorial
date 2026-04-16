// Example: Basic Rust functions
// Run with: rustc hello.rs && ./hello

fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

fn main() {
    println!("{}", greet("World"));
    println!("2 + 3 = {}", add(2, 3));
    println!("4 is even: {}", is_even(4));
    println!("7 is even: {}", is_even(7));
}
