# Assignment 11: Generics

Implement the functions and structs in `src/lib.rs`:

1. **`largest(list)`** - Return a reference to the largest element, or `None` for empty slices
2. **`Pair<T>` struct** - A pair of two values of the same type with fields `x` and `y`
3. **`Pair::new(x, y)`** - Create a new Pair
4. **`Pair::cmp_display()`** - Return `"x is larger"`, `"y is larger"`, or `"equal"`
5. **`filter_by(list, predicate)`** - Return references to elements matching the predicate

## How to check

```bash
rust-tutorial check 11_generics
```
