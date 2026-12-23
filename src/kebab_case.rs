/// Converts a string to `kebab-case` using separators and case boundaries.
///
/// # Arguments
/// * `str_input` - String to convert.
///
/// # Returns
/// * `String` - The converted string.
///
/// # Examples
/// ```rust
/// use lowdash::kebab_case;
///
/// assert_eq!(kebab_case("hello world"), "hello-world");
/// assert_eq!(kebab_case("foo-bar"), "foo-bar");
/// assert_eq!(kebab_case("lorem_ipsum"), "lorem-ipsum");
/// assert_eq!(kebab_case("FooBarBazHello"), "foo-bar-baz-hello");
/// assert_eq!(kebab_case("helloWorld"), "hello-world");
/// ```
pub fn kebab_case(str_input: &str) -> String {
    if str_input.is_empty() {
        return String::new();
    }

    if str_input.is_ascii() {
        kebab_case_ascii(str_input)
    } else {
        kebab_case_unicode(str_input)
    }
}

fn kebab_case_ascii(str_input: &str) -> String {
    let mut result = String::with_capacity(str_input.len());
    let mut in_word = false;
    let mut needs_separator = false;
    let mut prev_char = b' ';

    for c in str_input.bytes() {
        if c.is_ascii_uppercase()
            && (prev_char.is_ascii_lowercase()
                || prev_char == b' '
                || prev_char == b'-'
                || prev_char == b'_')
        {
            if in_word {
                needs_separator = true;
            }
            if needs_separator && !result.is_empty() {
                result.push('-');
                needs_separator = false;
            }
            result.push(c.to_ascii_lowercase() as char);
            in_word = true;
        } else if is_ascii_whitespace(c) || c == b'-' || c == b'_' {
            if in_word {
                needs_separator = true;
                in_word = false;
            }
        } else {
            if needs_separator && !result.is_empty() {
                result.push('-');
                needs_separator = false;
            }
            result.push(c.to_ascii_lowercase() as char);
            in_word = true;
        }
        prev_char = c;
    }

    result
}

#[cfg(not(verus_only))]
fn is_ascii_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r')
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn is_ascii_whitespace(c: u8) -> (result: bool)
        ensures
            result == (
                c == b' '
                    || c == b'\t'
                    || c == b'\n'
                    || c == b'\x0b'
                    || c == b'\x0c'
                    || c == b'\r'
            ),
    {
        matches!(c, b' ' | b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r')
    }
}

// Unicode lowercasing can depend on the surrounding word, so retain the
// whole-word conversion used by 0.7 for non-ASCII input.
fn kebab_case_unicode(str_input: &str) -> String {
    let mut result = String::with_capacity(str_input.len());
    let mut current_word = String::new();
    let mut prev_char = ' ';

    for c in str_input.chars() {
        if c.is_uppercase()
            && (prev_char.is_lowercase()
                || prev_char == ' '
                || prev_char == '-'
                || prev_char == '_')
        {
            append_unicode_word(&mut result, &mut current_word);
            current_word.push(c);
        } else if c.is_whitespace() || c == '-' || c == '_' {
            append_unicode_word(&mut result, &mut current_word);
        } else {
            current_word.push(c);
        }
        prev_char = c;
    }

    append_unicode_word(&mut result, &mut current_word);

    result
}

fn append_unicode_word(result: &mut String, current_word: &mut String) {
    if current_word.is_empty() {
        return;
    }
    if !result.is_empty() {
        result.push('-');
    }
    result.push_str(&current_word.to_lowercase());
    current_word.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_space_separated() {
        assert_eq!(kebab_case("hello world"), "hello-world");
    }

    #[test]
    fn test_hyphen_separated() {
        assert_eq!(kebab_case("foo-bar"), "foo-bar");
    }

    #[test]
    fn test_underscore_separated() {
        assert_eq!(kebab_case("lorem_ipsum"), "lorem-ipsum");
    }

    #[test]
    fn test_mixed_separators() {
        assert_eq!(kebab_case("foo-bar_baz hello"), "foo-bar-baz-hello");
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(kebab_case(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(kebab_case("hello"), "hello");
    }

    #[test]
    fn teat_pascal_case() {
        assert_eq!(kebab_case("HelloWorld"), "hello-world");
    }

    #[test]
    fn teat_camel_case() {
        assert_eq!(kebab_case("helloWorld"), "hello-world");
    }

    #[test]
    fn test_already_kebab_case() {
        assert_eq!(kebab_case("hello-world"), "hello-world");
    }

    #[test]
    fn test_multiple_spaces() {
        assert_eq!(kebab_case("hello   world"), "hello-world");
    }

    #[test]
    fn test_multiple_separators() {
        assert_eq!(kebab_case("hello---world___test"), "hello-world-test");
    }

    #[test]
    fn test_with_numbers() {
        assert_eq!(kebab_case("hello2world"), "hello2world");
    }

    #[test]
    fn test_with_special_characters() {
        assert_eq!(kebab_case("hello!world"), "hello!world");
    }

    #[test]
    fn test_unicode_characters() {
        assert_eq!(kebab_case("hello_世界"), "hello-世界");
    }

    #[test]
    fn test_unicode_contextual_lowercase() {
        assert_eq!(kebab_case("ὈΔΥΣΣΕΎΣ"), "ὀδυσσεύς");
        assert_eq!(kebab_case("ὈΔΥΣΣΕΎΣ ἈΘΗΝΑ"), "ὀδυσσεύς-ἀθηνα");
    }

    #[test]
    fn test_unicode_word_boundaries() {
        assert_eq!(kebab_case("éclair déjàVu fin"), "éclair-déjà-vu-fin");
    }

    #[test]
    fn test_leading_separators() {
        assert_eq!(kebab_case("--hello-world"), "hello-world");
        assert_eq!(kebab_case("  foo-bar"), "foo-bar");
        assert_eq!(kebab_case("__test_case"), "test-case");
    }

    #[test]
    fn test_trailing_separators() {
        assert_eq!(kebab_case("hello-world--"), "hello-world");
        assert_eq!(kebab_case("foo-bar  "), "foo-bar");
    }

    #[test]
    fn test_leading_and_trailing_separators() {
        assert_eq!(kebab_case("--hello--"), "hello");
        assert_eq!(kebab_case("  foo bar  "), "foo-bar");
    }

    #[test]
    fn test_multiple_camel_case_words() {
        assert_eq!(kebab_case("fooBarBaz"), "foo-bar-baz");
        assert_eq!(kebab_case("helloWorldTest"), "hello-world-test");
    }

    #[test]
    fn test_multiple_pascal_case_words() {
        assert_eq!(kebab_case("FooBarBaz"), "foo-bar-baz");
        assert_eq!(kebab_case("HelloWorldTest"), "hello-world-test");
    }

    #[test]
    fn test_uppercase_after_separator() {
        assert_eq!(kebab_case("hello-World"), "hello-world");
        assert_eq!(kebab_case("hello_World"), "hello-world");
        assert_eq!(kebab_case("hello World"), "hello-world");
    }

    #[test]
    fn test_ascii_vertical_tab_separator() {
        assert_eq!(kebab_case("hello\x0bWorld"), "hello-world");
    }
}
