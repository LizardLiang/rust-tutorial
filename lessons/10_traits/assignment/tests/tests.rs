use assignment_10_traits::*;

// --- Summary trait tests ---

#[test]
fn test_article_summarize() {
    let article = Article {
        title: String::from("Rust is Great"),
        author: String::from("Alice"),
        content: String::from("Some long content here..."),
    };
    assert_eq!(article.summarize(), "Rust is Great by Alice");
}

#[test]
fn test_article_summarize_different_values() {
    let article = Article {
        title: String::from("Breaking News"),
        author: String::from("Bob"),
        content: String::from("Something happened"),
    };
    assert_eq!(article.summarize(), "Breaking News by Bob");
}

#[test]
fn test_tweet_summarize() {
    let tweet = Tweet {
        username: String::from("rustlang"),
        content: String::from("Rust 2024 is here!"),
    };
    assert_eq!(tweet.summarize(), "@rustlang: Rust 2024 is here!");
}

#[test]
fn test_tweet_summarize_different_values() {
    let tweet = Tweet {
        username: String::from("user42"),
        content: String::from("Hello world"),
    };
    assert_eq!(tweet.summarize(), "@user42: Hello world");
}

#[test]
fn test_print_summary_article() {
    let article = Article {
        title: String::from("Traits"),
        author: String::from("Carol"),
        content: String::from("Content"),
    };
    assert_eq!(print_summary(&article), "Traits by Carol");
}

#[test]
fn test_print_summary_tweet() {
    let tweet = Tweet {
        username: String::from("dev"),
        content: String::from("coding"),
    };
    assert_eq!(print_summary(&tweet), "@dev: coding");
}

// --- Area trait tests ---

#[test]
fn test_circle_area() {
    let circle = Circle { radius: 1.0 };
    let expected = std::f64::consts::PI;
    assert!((circle.area() - expected).abs() < 1e-10);
}

#[test]
fn test_circle_area_radius_5() {
    let circle = Circle { radius: 5.0 };
    let expected = std::f64::consts::PI * 25.0;
    assert!((circle.area() - expected).abs() < 1e-10);
}

#[test]
fn test_square_area() {
    let square = Square { side: 4.0 };
    assert!((square.area() - 16.0).abs() < 1e-10);
}

#[test]
fn test_square_area_unit() {
    let square = Square { side: 1.0 };
    assert!((square.area() - 1.0).abs() < 1e-10);
}

#[test]
fn test_largest_area_circle_wins() {
    let circle = Circle { radius: 10.0 };
    let square = Square { side: 5.0 };
    let items: Vec<&dyn Area> = vec![&circle, &square];
    let result = largest_area(&items);
    let expected = std::f64::consts::PI * 100.0;
    assert!((result - expected).abs() < 1e-10);
}

#[test]
fn test_largest_area_square_wins() {
    let circle = Circle { radius: 1.0 };
    let square = Square { side: 10.0 };
    let items: Vec<&dyn Area> = vec![&circle, &square];
    let result = largest_area(&items);
    assert!((result - 100.0).abs() < 1e-10);
}

#[test]
fn test_largest_area_empty() {
    let items: Vec<&dyn Area> = vec![];
    assert!((largest_area(&items) - 0.0).abs() < 1e-10);
}

#[test]
fn test_largest_area_single() {
    let square = Square { side: 3.0 };
    let items: Vec<&dyn Area> = vec![&square];
    assert!((largest_area(&items) - 9.0).abs() < 1e-10);
}
