# Assignment 10: Traits

Implement the traits, structs, and functions in `src/lib.rs`:

1. **`Summary` trait** - with `summarize(&self) -> String`
2. **`Article` struct** - implements Summary returning `"{title} by {author}"`
3. **`Tweet` struct** - implements Summary returning `"@{username}: {content}"`
4. **`print_summary(item)`** - accepts `&impl Summary`, returns the summary string
5. **`Area` trait** - with `area(&self) -> f64`
6. **`Circle` struct** - implements Area with `PI * radius * radius`
7. **`Square` struct** - implements Area with `side * side`
8. **`largest_area(items)`** - return the largest area from a slice of `&dyn Area`, or 0.0 if empty

## How to check

```bash
rust-tutorial check 10_traits
```
