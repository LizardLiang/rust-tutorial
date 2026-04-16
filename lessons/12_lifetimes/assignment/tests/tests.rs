use assignment_12_lifetimes::*;

// --- longest_with_announcement tests ---

#[test]
fn test_longest_first_is_longer() {
    let result = longest_with_announcement("hello", "hi", "test");
    assert_eq!(result, "hello");
}

#[test]
fn test_longest_second_is_longer() {
    let result = longest_with_announcement("hi", "hello", "test");
    assert_eq!(result, "hello");
}

#[test]
fn test_longest_equal_length() {
    let result = longest_with_announcement("abc", "xyz", "test");
    assert_eq!(result, "abc");
}

#[test]
fn test_longest_with_integer_announcement() {
    let result = longest_with_announcement("long", "x", 42);
    assert_eq!(result, "long");
}

#[test]
fn test_longest_empty_and_nonempty() {
    let result = longest_with_announcement("", "hello", "test");
    assert_eq!(result, "hello");
}

// --- ImportantExcerpt tests ---

#[test]
fn test_important_excerpt_creation() {
    let text = String::from("Call me Ishmael.");
    let excerpt = ImportantExcerpt { part: &text };
    assert_eq!(excerpt.part, "Call me Ishmael.");
}

#[test]
fn test_level() {
    let excerpt = ImportantExcerpt { part: "test" };
    assert_eq!(excerpt.level(), 3);
}

#[test]
fn test_announce_and_return() {
    let excerpt = ImportantExcerpt { part: "important text" };
    let result = excerpt.announce_and_return("listen up");
    assert_eq!(result, "important text");
}

#[test]
fn test_announce_and_return_different_announcement() {
    let excerpt = ImportantExcerpt { part: "content" };
    let result = excerpt.announce_and_return("different announcement");
    assert_eq!(result, "content");
}

// --- first_sentence tests ---

#[test]
fn test_first_sentence_with_period() {
    assert_eq!(first_sentence("Hello world. More text."), "Hello world");
}

#[test]
fn test_first_sentence_no_period() {
    assert_eq!(first_sentence("No period here"), "No period here");
}

#[test]
fn test_first_sentence_period_at_start() {
    assert_eq!(first_sentence(".starts with period"), "");
}

#[test]
fn test_first_sentence_only_period() {
    assert_eq!(first_sentence("."), "");
}

#[test]
fn test_first_sentence_empty_string() {
    assert_eq!(first_sentence(""), "");
}

#[test]
fn test_first_sentence_multiple_periods() {
    assert_eq!(first_sentence("A.B.C"), "A");
}
