// Example: Lifetimes in Rust
// Run with: rustc lifetimes.rs && ./lifetimes

use std::fmt::Display;

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn longest_with_announcement<'a, T: Display>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str {
    println!("Announcement: {}", ann);
    if x.len() > y.len() { x } else { y }
}

struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    fn announce_and_return(&self, announcement: &str) -> &str {
        println!("Attention: {}", announcement);
        self.part
    }
}

fn first_sentence(text: &str) -> &str {
    match text.find('.') {
        Some(pos) => &text[..pos],
        None => text,
    }
}

fn main() {
    let string1 = String::from("long string");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("Longest: {}", result);
    }

    let novel = String::from("Call me Ishmael. Some years ago...");
    let excerpt = ImportantExcerpt {
        part: first_sentence(&novel),
    };
    println!("Excerpt: {}", excerpt.part);
    println!("Level: {}", excerpt.level());
    println!("{}", excerpt.announce_and_return("important!"));

    let result = longest_with_announcement("hello", "hi", "comparing strings");
    println!("Longest: {}", result);
}
