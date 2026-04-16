# Assignment 06: Structs

Implement the `Rectangle` struct and its methods in `src/lib.rs`:

1. **`Rectangle`** struct - with `width: f64` and `height: f64` fields, deriving `Debug`
2. **`Rectangle::new(width, height)`** - associated function to create a new rectangle
3. **`rect.area()`** - return the area
4. **`rect.perimeter()`** - return the perimeter
5. **`rect.is_square()`** - return whether width equals height
6. **`rect.can_hold(&other)`** - return whether this rectangle can fully contain another
7. **`rect.scale(factor)`** - scale both dimensions by a factor

## How to check

```bash
rust-tutorial check 06_structs
```
