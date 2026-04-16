// Example: Error handling patterns in Rust
// Run with: rustc error_handling.rs && ./error_handling

fn parse_age(input: &str) -> Result<u32, String> {
    let age: u32 = input.parse().map_err(|e: std::num::ParseIntError| e.to_string())?;
    if age > 150 {
        Err(String::from("Age seems unrealistic"))
    } else {
        Ok(age)
    }
}

fn find_first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    // Result examples
    match parse_age("25") {
        Ok(age) => println!("Age: {}", age),
        Err(e) => println!("Error: {}", e),
    }

    match parse_age("abc") {
        Ok(age) => println!("Age: {}", age),
        Err(e) => println!("Error: {}", e),
    }

    // Option examples
    let numbers = vec![1, 3, 5, 8, 10];
    match find_first_even(&numbers) {
        Some(n) => println!("First even: {}", n),
        None => println!("No even numbers found"),
    }

    // unwrap and expect
    let result = safe_divide(10.0, 3.0).unwrap();
    println!("10 / 3 = {:.2}", result);

    let result = safe_divide(10.0, 0.0);
    println!("10 / 0 = {:?}", result);
}
