// Example: Control flow in Rust
// Run with: rustc control.rs && ./control

fn classify_number(n: i32) -> &'static str {
    if n > 0 {
        "positive"
    } else if n < 0 {
        "negative"
    } else {
        "zero"
    }
}

fn countdown(from: i32) {
    let mut n = from;
    while n > 0 {
        println!("{}...", n);
        n -= 1;
    }
    println!("Liftoff!");
}

fn sum_with_for(up_to: i32) -> i32 {
    let mut sum = 0;
    for i in 1..=up_to {
        sum += i;
    }
    sum
}

fn describe_number(n: i32) -> String {
    match n {
        1 => String::from("one"),
        2 => String::from("two"),
        3..=9 => String::from("several"),
        10..=99 => String::from("many"),
        _ => String::from("a lot"),
    }
}

fn main() {
    println!("5 is {}", classify_number(5));
    println!("-3 is {}", classify_number(-3));
    println!("0 is {}", classify_number(0));

    countdown(3);

    println!("Sum 1..=10 = {}", sum_with_for(10));

    println!("1 is {}", describe_number(1));
    println!("7 is {}", describe_number(7));
    println!("42 is {}", describe_number(42));
    println!("1000 is {}", describe_number(1000));
}
