# Assignment 12: Lifetimes

Implement the functions and structs in `src/lib.rs`:

1. **`longest_with_announcement(x, y, ann)`** - Print the announcement, then return the longer string slice
2. **`ImportantExcerpt<'a>` struct** - A struct holding a `&'a str` reference
3. **`ImportantExcerpt::level()`** - Return 3 (demonstrates lifetime elision)
4. **`ImportantExcerpt::announce_and_return(announcement)`** - Return `self.part`
5. **`first_sentence(text)`** - Return text up to the first `'.'` or the whole string

## How to check

```bash
rust-tutorial check 12_lifetimes
```
