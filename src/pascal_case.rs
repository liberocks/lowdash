/// Converts a string to `PascalCase` using word boundaries and ASCII case mapping.
/// Non-ASCII characters are preserved.
///
/// # Arguments
/// * `str_input` - String to convert.
///
/// # Returns
/// * `String` - The converted string.
///
/// # Examples
/// ```rust
/// use lowdash::pascal_case;
///
/// assert_eq!(pascal_case("hello world"), "HelloWorld");
/// assert_eq!(pascal_case("foo-bar"), "FooBar");
/// assert_eq!(pascal_case("lorem_ipsum"), "LoremIpsum");
/// ```
#[cfg(not(verus_only))]
pub fn pascal_case(str_input: &str) -> String {
    if str_input.is_empty() {
        return String::new();
    }

    let mut result = String::with_capacity(str_input.len());
    let mut in_word = false;

    for c in str_input.chars() {
        if c.is_whitespace() || c == '-' || c == '_' {
            in_word = false;
        } else {
            if !in_word {
                result.push(crate::common::ascii_uppercase(c));
                in_word = true;
            } else {
                result.push(c);
            }
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
pub open spec fn pascal_case_step(
    state: (Seq<char>, bool),
    c: char,
) -> (Seq<char>, bool) {
    let result = state.0;
    let in_word = state.1;
    if c.is_whitespace() || c == '-' || c == '_' {
        (result, false)
    } else if !in_word {
        (result.push(crate::common::ascii_uppercase_spec(c)), true)
    } else {
        (result.push(c), true)
    }
}

pub open spec fn pascal_case_state(
    input: Seq<char>,
    processed: nat,
) -> (Seq<char>, bool)
    decreases processed,
{
    if processed == 0 || processed > input.len() {
        (Seq::<char>::empty(), false)
    } else {
        pascal_case_step(
            pascal_case_state(input, (processed - 1nat) as nat),
            input[processed - 1nat],
        )
    }
}

pub fn pascal_case(str_input: &str) -> (result: String)
    ensures result@ == pascal_case_state(str_input@, str_input@.len()).0,
{
    if str_input.is_empty() {
        return String::new();
    }

    let mut result = String::new();
    let mut in_word = false;

    for c in iter: str_input.chars()
        invariant
            iter.seq() == str_input@,
            (result@, in_word) == pascal_case_state(str_input@, iter.index() as nat),
    {
        if c.is_whitespace() || c == '-' || c == '_' {
            in_word = false;
        } else {
            if !in_word {
                result.push(crate::common::ascii_uppercase(c));
                in_word = true;
            } else {
                result.push(c);
            }
        }
        proof {
            reveal(pascal_case_step);
            reveal(pascal_case_state);
            assert(pascal_case_state(
                str_input@,
                (iter.index() + 1) as nat,
            ) == pascal_case_step(
                pascal_case_state(str_input@, iter.index() as nat),
                c,
            ));
            assert((result@, in_word)
                == pascal_case_step(
                    pascal_case_state(str_input@, iter.index() as nat),
                    c,
                ));
        }
    }

    result
}

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_space_separated() {
        assert_eq!(pascal_case("hello world"), "HelloWorld");
    }

    #[test]
    fn test_hyphen_separated() {
        assert_eq!(pascal_case("foo-bar"), "FooBar");
    }

    #[test]
    fn test_underscore_separated() {
        assert_eq!(pascal_case("lorem_ipsum"), "LoremIpsum");
    }

    #[test]
    fn test_mixed_separators() {
        assert_eq!(pascal_case("foo-bar_baz hello"), "FooBarBazHello");
    }

    #[test]
    fn test_empty_string() {
        assert_eq!(pascal_case(""), "");
    }

    #[test]
    fn test_single_word() {
        assert_eq!(pascal_case("hello"), "Hello");
    }

    #[test]
    fn test_already_pascal_case() {
        assert_eq!(pascal_case("HelloWorld"), "HelloWorld");
    }

    #[test]
    fn test_multiple_spaces() {
        assert_eq!(pascal_case("hello   world"), "HelloWorld");
    }

    #[test]
    fn test_multiple_separators() {
        assert_eq!(pascal_case("hello---world___test"), "HelloWorldTest");
    }

    #[test]
    fn test_with_numbers() {
        assert_eq!(pascal_case("hello2world"), "Hello2world");
    }

    #[test]
    fn test_with_special_characters() {
        assert_eq!(pascal_case("hello!world"), "Hello!world");
    }

    #[test]
    fn test_unicode_characters() {
        assert_eq!(pascal_case("hello_世界"), "Hello世界");
    }
}
