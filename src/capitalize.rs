/// Applies ASCII case mapping to the first character and the rest of the string.
/// Non-ASCII characters are preserved.
///
/// # Arguments
/// * `str_input` - String to capitalize.
///
/// # Returns
/// * `String` - The capitalized string.
///
/// # Examples
/// ```rust
/// use lowdash::capitalize;
///
/// assert_eq!(capitalize("hello"), "Hello");
/// assert_eq!(capitalize("WORLD"), "World");
/// assert_eq!(capitalize("rUsT"), "Rust");
/// ```
#[cfg(not(verus_only))]
pub fn capitalize(str_input: &str) -> String {
    let mut chars = str_input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => {
            let mut result = String::with_capacity(str_input.len());
            result.push(crate::common::ascii_uppercase(first));
            for character in chars {
                result.push(crate::common::ascii_lowercase(character));
            }
            result
        }
    }
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn capitalize(str_input: &str) -> String {
        let mut chars = str_input.chars();
        match chars.next() {
            None => String::new(),
            Some(first) => {
                let mut result = String::new();
                result.push(crate::common::ascii_uppercase(first));
                for character in chars {
                    result.push(crate::common::ascii_lowercase(character));
                }
                result
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_capitalize_lowercase() {
        assert_eq!(capitalize("hello"), "Hello");
    }

    #[test]
    fn test_capitalize_uppercase() {
        assert_eq!(capitalize("WORLD"), "World");
    }

    #[test]
    fn test_capitalize_mixed_case() {
        assert_eq!(capitalize("rUsT"), "Rust");
    }

    #[test]
    fn test_capitalize_single_character() {
        assert_eq!(capitalize("a"), "A");
    }

    #[test]
    fn test_capitalize_empty_string() {
        assert_eq!(capitalize(""), "");
    }

    #[test]
    fn test_capitalize_with_numbers() {
        assert_eq!(capitalize("123abc"), "123abc");
    }

    #[test]
    fn test_capitalize_with_special_characters() {
        assert_eq!(capitalize("!hello"), "!hello");
    }

    #[test]
    fn test_capitalize_unicode() {
        assert_eq!(capitalize("こんにちは"), "こんにちは");
        assert_eq!(capitalize("éCLAIR"), "éclair");
        assert_eq!(capitalize("ßETA"), "ßeta");
    }

    #[test]
    fn test_capitalize_with_whitespace() {
        assert_eq!(capitalize(" hello"), " hello");
    }
}
