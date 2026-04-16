// Example: Traits in Rust
// Run with: rustc traits.rs && ./traits

trait Describe {
    fn describe(&self) -> String;
}

struct Dog {
    name: String,
    breed: String,
}

struct Cat {
    name: String,
    indoor: bool,
}

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("{} is a {}", self.name, self.breed)
    }
}

impl Describe for Cat {
    fn describe(&self) -> String {
        let location = if self.indoor { "indoor" } else { "outdoor" };
        format!("{} is an {} cat", self.name, location)
    }
}

// Using impl Trait
fn print_description(item: &impl Describe) {
    println!("{}", item.describe());
}

// Using dyn Trait
fn longest_description(items: &[&dyn Describe]) -> String {
    items.iter()
        .map(|item| item.describe())
        .max_by_key(|s| s.len())
        .unwrap_or_default()
}

fn main() {
    let dog = Dog {
        name: String::from("Rex"),
        breed: String::from("Labrador"),
    };
    let cat = Cat {
        name: String::from("Whiskers"),
        indoor: true,
    };

    print_description(&dog);
    print_description(&cat);

    let items: Vec<&dyn Describe> = vec![&dog, &cat];
    println!("Longest: {}", longest_description(&items));
}
