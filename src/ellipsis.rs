/// Trims a string and appends `"..."` when it exceeds `length`.
/// If truncation is needed and either length is below 3, returns `"..."`.
///
/// # Arguments
///
/// * `s` - String to trim and truncate.
/// * `length` - Maximum output length.
///
/// # Returns
///
/// * `String` - The trimmed or truncated string.
///
/// # Examples
///
/// ```rust
/// use lowdash::ellipsis;
///
/// let result = ellipsis("Hello, World!", 10);
/// assert_eq!(result, "Hello, ...");
///
/// let result = ellipsis("Short", 10);
/// assert_eq!(result, "Short");
///
/// let result = ellipsis("ExactLength", 11);
/// assert_eq!(result, "ExactLength");
///
/// let result = ellipsis("  Trimmed  ", 6);
/// assert_eq!(result, "Tri...");
///
/// let result = ellipsis("Hi", 2);
/// assert_eq!(result, "Hi");
/// ```
#[cfg(not(verus_only))]
pub fn ellipsis(s: &str, length: usize) -> String {
    let trimmed = s.trim();
    if length <= 3 {
        let trimmed_len = trimmed.chars().count();
        return if trimmed_len > length {
            "...".to_string()
        } else {
            trimmed.to_string()
        };
    }

    let trunc_length = length.saturating_sub(3);
    let mut trunc_end = None;

    for (index, (byte_index, _)) in trimmed.char_indices().enumerate() {
        if index == trunc_length {
            trunc_end = Some(byte_index);
        }
        if index == length {
            let end = trunc_end.expect("truncation boundary must exist");
            let mut result = String::with_capacity(end.saturating_add(3));
            result.push_str(&trimmed[..end]);
            result.push_str("...");
            return result;
        }
    }

    trimmed.to_owned()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    fn copy_str(s: &str) -> (result: String)
        ensures result@ == s@,
    {
        let mut result = String::new();
        proof { assert(result@ == Seq::<char>::empty()); }
        for character in iter: s.chars()
            invariant
                iter.seq() == s@,
                result@ == iter.seq().take(iter.index()),
        {
            result.push(character);
        }
        result
    }

    pub fn ellipsis(s: &str, length: usize) -> (result: String)
        ensures result@.len() <= if length <= 3 { 3 } else { length },
    {
        proof { reveal_strlit("..."); }

        let mut first = 0usize;
        let mut end = 0usize;
        let mut found_non_whitespace = false;
        let mut source_index = 0usize;
        for character in iter: s.chars()
            invariant
                source_index == iter.index(),
                iter.seq() == s@,
                end <= source_index,
                !found_non_whitespace ==> end == 0,
                found_non_whitespace ==> first < end,
        {
            if !character.is_whitespace() {
                if !found_non_whitespace {
                    first = source_index;
                    found_non_whitespace = true;
                }
                end = source_index + 1;
            }
            source_index += 1;
        }

        let mut trimmed = String::new();
        let mut character_count = 0usize;
        let mut source_index = 0usize;
        for character in iter: s.chars()
            invariant
                source_index == iter.index(),
                iter.seq() == s@,
                trimmed@.len() <= source_index,
                trimmed@.len() == character_count as nat,
                character_count <= source_index,
                found_non_whitespace ==> first < end && end <= s@.len(),
        {
            if found_non_whitespace && first <= source_index && source_index < end {
                trimmed.push(character);
                character_count += 1;
            }
            source_index += 1;
        }

        assert(trimmed@.len() == character_count as nat);
        if length <= 3 {
            if character_count > length {
                let result = copy_str("...");
                assert(result@.len() == 3nat);
                result
            } else {
                assert(trimmed@.len() <= length as nat);
                assert(length <= 3);
                assert(trimmed@.len() <= 3);
                copy_str(&trimmed)
            }
        } else if character_count <= length {
            assert(trimmed@.len() <= length as nat);
            copy_str(&trimmed)
        } else {
            let keep = length - 3;
            let mut result = String::new();
            let mut index = 0usize;
            for character in iter: trimmed.chars()
                invariant
                    index == iter.index(),
                    iter.seq() == trimmed@,
                    result@.len() <= index,
                    result@.len() <= keep,
            {
                if index < keep {
                    result.push(character);
                }
                index += 1;
            }
            result.push('.');
            result.push('.');
            result.push('.');
            assert(result@.len() <= keep as nat + 3nat);
            assert(keep + 3 == length);
            assert(result@.len() <= length as nat);
            result
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ellipsis_truncate() {
        let result = ellipsis("Hello, World!", 10);
        assert_eq!(result, "Hello, ...");
    }

    #[test]
    fn test_ellipsis_no_truncate() {
        let result = ellipsis("Short", 10);
        assert_eq!(result, "Short");
    }

    #[test]
    fn test_ellipsis_exact_length() {
        let result = ellipsis("ExactLength", 11);
        assert_eq!(result, "ExactLength");
    }

    #[test]
    fn test_ellipsis_with_whitespace() {
        let result = ellipsis("  Trimmed  ", 6);
        assert_eq!(result, "Tri...");
    }

    #[test]
    fn test_ellipsis_short_length() {
        let result = ellipsis("Hi", 2);
        assert_eq!(result, "Hi");
    }

    #[test]
    fn test_ellipsis_length_less_than_three() {
        let result = ellipsis("Hello", 2);
        assert_eq!(result, "...");
    }

    #[test]
    fn test_ellipsis_empty_string() {
        let result = ellipsis("   ", 5);
        assert_eq!(result, "");
    }

    #[test]
    fn test_ellipsis_length_zero() {
        let result = ellipsis("Hello", 0);
        assert_eq!(result, "...");
    }

    #[test]
    fn test_ellipsis_unicode_characters() {
        let result = ellipsis("こんにちは世界", 5);
        assert_eq!(result, "こん...");
    }

    #[test]
    fn test_ellipsis_multibyte_characters() {
        let result = ellipsis("😀😃😄😁😆", 4);
        assert_eq!(result, "😀...");
    }
}
