# Assignment 08: Error Handling

Implement the four functions in `src/lib.rs`:

1. **`parse_number(s)`** - Parse a string to i32, return `Err` with a message containing "invalid" on failure
2. **`divide(a, b)`** - Divide two floats, return `Err` with a message containing "zero" on division by zero
3. **`find_element(slice, target)`** - Return `Some(index)` if found, `None` otherwise
4. **`safe_average(numbers)`** - Compute average, return `Err` with a message containing "empty" if slice is empty

## How to check

```bash
rust-tutorial check 08_error_handling
```
