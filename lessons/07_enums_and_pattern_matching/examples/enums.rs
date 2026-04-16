// Example: Enums, pattern matching, and Option
// Run with: rustc enums.rs && ./enums

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn coin_value(coin: &Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

fn shape_area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => w * h,
        Shape::Triangle(a, b, c) => {
            let s = (a + b + c) / 2.0;
            (s * (s - a) * (s - b) * (s - c)).sqrt()
        }
    }
}

fn find_largest(values: &[i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    let mut max = values[0];
    for &v in &values[1..] {
        if v > max {
            max = v;
        }
    }
    Some(max)
}

fn main() {
    // Coins
    let coins = [Coin::Penny, Coin::Quarter, Coin::Dime, Coin::Nickel];
    for coin in &coins {
        println!("{:?} = {} cents", coin, coin_value(coin));
    }

    // Shapes
    let circle = Shape::Circle(5.0);
    let rect = Shape::Rectangle(4.0, 6.0);
    let tri = Shape::Triangle(3.0, 4.0, 5.0);
    println!("Circle area: {:.2}", shape_area(&circle));
    println!("Rectangle area: {:.2}", shape_area(&rect));
    println!("Triangle area: {:.2}", shape_area(&tri));

    // Option
    let nums = [3, 7, 2, 9, 1];
    match find_largest(&nums) {
        Some(max) => println!("Largest: {}", max),
        None => println!("Empty slice!"),
    }

    let empty: &[i32] = &[];
    if let Some(max) = find_largest(empty) {
        println!("Largest: {}", max);
    } else {
        println!("No largest in empty slice");
    }
}
