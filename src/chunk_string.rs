/// Splits a string into character chunks of `size`. The last chunk may be shorter.
///
/// # Arguments
/// * `str_input` - The string to split.
/// * `size` - The chunk size.
///
/// # Returns
/// * `Vec<String>` - The character chunks.
///
/// # Panics
/// Panics if `size` is less than or equal to `0`.
///
/// # Examples
/// ```rust
/// use lowdash::chunk_string;
///
/// let result = chunk_string("hello", 2);
/// assert_eq!(result, vec!["he", "ll", "o"]);
/// ```
#[cfg(not(verus_only))]
pub fn chunk_string(str_input: &str, size: i32) -> Vec<String> {
    if size <= 0 {
        panic!("chunk_string: Size parameter must be greater than 0");
    }

    let size = size as usize;
    let mut result = Vec::new();
    let mut current = String::new();
    let mut current_len = 0usize;
    let mut saw_character = false;

    for character in str_input.chars() {
        current.push(character);
        current_len += 1;
        if current_len == size {
            result.push(current);
            current = String::new();
            current_len = 0;
        }
        saw_character = true;
    }

    if current_len > 0 || !saw_character {
        result.push(current);
    }
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn chunk_string(str_input: &str, size: i32) -> (result: Vec<String>)
        requires size > 0,
        ensures result.len() > 0,
    {
        let chunk_size = size as usize;
        let mut result: Vec<String> = Vec::new();
        let mut current = String::new();
        let mut current_len = 0usize;
        let mut saw_character = false;

        for character in str_input.chars()
            invariant
                current_len < chunk_size,
                saw_character ==> result.len() > 0 || current_len > 0,
        {
            current.push(character);
            current_len += 1;
            if current_len == chunk_size {
                result.push(current);
                current = String::new();
                current_len = 0;
            }
            saw_character = true;
        }

        if current_len > 0 || !saw_character {
            result.push(current);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_chunking() {
        let result = chunk_string("hello", 2);
        assert_eq!(result, vec!["he", "ll", "o"]);
    }

    #[test]
    fn test_exact_chunks() {
        let result = chunk_string("abcd", 2);
        assert_eq!(result, vec!["ab", "cd"]);
    }

    #[test]
    fn test_larger_than_string_size() {
        let result = chunk_string("rust", 10);
        assert_eq!(result, vec!["rust"]);
    }

    #[test]
    fn test_empty_string() {
        let result = chunk_string("", 2);
        assert_eq!(result, vec![""]);
    }

    #[test]
    fn test_single_character_chunks() {
        let result = chunk_string("rust", 1);
        assert_eq!(result, vec!["r", "u", "s", "t"]);
    }

    #[test]
    #[should_panic(expected = "chunk_string: Size parameter must be greater than 0")]
    fn test_zero_size_panic() {
        chunk_string("hello", 0);
    }

    #[test]
    #[should_panic(expected = "chunk_string: Size parameter must be greater than 0")]
    fn test_negative_size_panic() {
        chunk_string("hello", -1);
    }

    #[test]
    fn test_multibyte_characters() {
        let result = chunk_string("こんにちは", 2);
        assert_eq!(result, vec!["こん", "にち", "は"]);
    }

    #[test]
    fn test_mixed_ascii_unicode() {
        let result = chunk_string("ab🌟cde", 2);
        assert_eq!(result, vec!["ab", "🌟c", "de"]);
    }

    #[test]
    fn test_unicode_characters() {
        let result = chunk_string("hello🌍world!", 5);
        assert_eq!(result, vec!["hello", "🌍worl", "d!"]);
    }
}
