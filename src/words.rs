/// Splits a string into words using case, digits, and separators.
///
/// # Arguments
/// * `str_input` - String to split.
///
/// # Returns
/// * `Vec<String>` - The extracted words.
///
/// # Examples
/// ```rust
/// use lowdash::words;
///
/// let result = words("Int8Value");
/// assert_eq!(result, vec!["Int", "8", "Value"]);
///
/// let result = words("hello_world");
/// assert_eq!(result, vec!["hello", "world"]);
///
/// let result = words("fooBarBazHello");
/// assert_eq!(result, vec!["foo", "Bar", "Baz", "Hello"]);
/// ```
#[cfg(not(verus_only))]
pub fn words(str_input: &str) -> Vec<String> {
    if str_input.is_empty() {
        return Vec::new();
    }

    let mut words = Vec::with_capacity(str_input.len() / 2 + 1);
    let mut current_word = String::new();
    let mut prev_char = '\0';

    let mut chars = str_input.chars().peekable();

    while let Some(c) = chars.next() {
        let next_char = chars.peek().copied();

        if c.is_uppercase() {
            if prev_char.is_lowercase()
                || prev_char.is_ascii_digit()
                || prev_char == ' '
                || prev_char == '-'
                || prev_char == '_'
            {
                if !current_word.is_empty() {
                    words.push(std::mem::take(&mut current_word));
                }
            } else if let Some(next) = next_char {
                if next.is_lowercase() && !current_word.is_empty() {
                    words.push(std::mem::take(&mut current_word));
                }
            }
        } else if c.is_ascii_digit() && !prev_char.is_ascii_digit() {
            if !current_word.is_empty() {
                words.push(std::mem::take(&mut current_word));
            }
        } else if !c.is_alphanumeric() {
            if !current_word.is_empty() {
                words.push(std::mem::take(&mut current_word));
            }
            prev_char = c;
            continue;
        }

        if c.is_alphanumeric() {
            current_word.push(c);
        }

        prev_char = c;
    }

    if !current_word.is_empty() {
        words.push(current_word);
    }

    words
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub open spec fn words_ascii_upper_spec(c: char) -> bool {
        'A' <= c && c <= 'Z'
    }

    pub open spec fn words_ascii_lower_spec(c: char) -> bool {
        'a' <= c && c <= 'z'
    }

    pub open spec fn words_ascii_digit_spec(c: char) -> bool {
        '0' <= c && c <= '9'
    }

    pub open spec fn words_ascii_alphanumeric_spec(c: char) -> bool {
        words_ascii_upper_spec(c)
            || words_ascii_lower_spec(c)
            || words_ascii_digit_spec(c)
    }

    pub open spec fn words_string_views(words: Seq<String>) -> Seq<Seq<char>> {
        words.map(|_index: int, word: String| word@)
    }

    pub open spec fn words_ascii_step(
        state: (Seq<Seq<char>>, Seq<char>, char),
        c: char,
        next: Option<char>,
    ) -> (Seq<Seq<char>>, Seq<char>, char) {
        let output = state.0;
        let current = state.1;
        let prev = state.2;
        let uppercase_boundary = words_ascii_upper_spec(c)
            && (words_ascii_lower_spec(prev)
                || words_ascii_digit_spec(prev)
                || prev == ' '
                || prev == '-'
                || prev == '_');
        let acronym_boundary = words_ascii_upper_spec(c)
            && !uppercase_boundary
            && current.len() > 0
            && match next {
                Some(next_char) => words_ascii_lower_spec(next_char),
                None => false,
            };
        let digit_boundary = words_ascii_digit_spec(c) && !words_ascii_digit_spec(prev);
        let separator = !words_ascii_alphanumeric_spec(c);
        let flush = current.len() > 0
            && (uppercase_boundary || acronym_boundary || digit_boundary || separator);
        let output = if flush { output.push(current) } else { output };
        let current = if flush { Seq::<char>::empty() } else { current };
        let current = if words_ascii_alphanumeric_spec(c) {
            current.push(c)
        } else {
            current
        };
        (output, current, c)
    }

    pub open spec fn words_ascii_state(
        input: Seq<char>,
        processed: nat,
    ) -> (Seq<Seq<char>>, Seq<char>, char)
        decreases processed,
    {
        if processed == 0 || processed > input.len() {
            (Seq::<Seq<char>>::empty(), Seq::<char>::empty(), '\0')
        } else {
            let previous = words_ascii_state(input, (processed - 1nat) as nat);
            let next = if processed < input.len() {
                Some(input[processed as int])
            } else {
                None
            };
            words_ascii_step(previous, input[(processed - 1nat) as int], next)
        }
    }

    pub open spec fn words_ascii_finish(
        state: (Seq<Seq<char>>, Seq<char>, char),
    ) -> Seq<Seq<char>> {
        if state.1.len() == 0 {
            state.0
        } else {
            state.0.push(state.1)
        }
    }

    fn words_ascii_upper_exec(c: char) -> (result: bool)
        ensures result == words_ascii_upper_spec(c),
    {
        'A' <= c && c <= 'Z'
    }

    fn words_ascii_lower_exec(c: char) -> (result: bool)
        ensures result == words_ascii_lower_spec(c),
    {
        'a' <= c && c <= 'z'
    }

    fn words_ascii_digit_exec(c: char) -> (result: bool)
        ensures result == words_ascii_digit_spec(c),
    {
        '0' <= c && c <= '9'
    }

    fn words_ascii_alphanumeric_exec(c: char) -> (result: bool)
        ensures result == words_ascii_alphanumeric_spec(c),
    {
        words_ascii_upper_exec(c) || words_ascii_lower_exec(c) || words_ascii_digit_exec(c)
    }

    fn words_ascii_apply(
        result: &mut Vec<String>,
        current_word: &mut String,
        prev_char: &mut char,
        c: char,
        next: Option<char>,
    )
        ensures
            (
                words_string_views(final(result)@),
                final(current_word)@,
                *final(prev_char),
            )
                == words_ascii_step(
                    (
                        words_string_views(old(result)@),
                        old(current_word)@,
                        *old(prev_char),
                    ),
                    c,
                    next,
                ),
    {
        if words_ascii_upper_exec(c) {
            let uppercase_boundary = words_ascii_lower_exec(*prev_char)
                || words_ascii_digit_exec(*prev_char)
                || *prev_char == ' '
                || *prev_char == '-'
                || *prev_char == '_';
            if uppercase_boundary {
                if !current_word.is_empty() {
                    result.push(current_word.clone());
                    current_word.clear();
                }
            } else if let Some(next_char) = next {
                if words_ascii_lower_exec(next_char) && !current_word.is_empty() {
                    result.push(current_word.clone());
                    current_word.clear();
                }
            }
        } else if words_ascii_digit_exec(c) && !words_ascii_digit_exec(*prev_char) {
            if !current_word.is_empty() {
                result.push(current_word.clone());
                current_word.clear();
            }
        } else if !words_ascii_alphanumeric_exec(c) {
            if !current_word.is_empty() {
                result.push(current_word.clone());
                current_word.clear();
            }
        }

        if words_ascii_alphanumeric_exec(c) {
            current_word.push(c);
        }
        *prev_char = c;
    }

    pub fn words(str_input: &str) -> (result: Vec<String>)
        requires
            forall|i: int| 0 <= i < str_input@.len()
                ==> (str_input@[i] as u32) <= 127u32,
        ensures
            words_string_views(result@) == words_ascii_finish(
                words_ascii_state(str_input@, str_input@.len()),
            ),
    {
        let mut result: Vec<String> = Vec::new();
        let mut current_word = String::new();
        let mut prev_char = '\0';
        let mut pending: Option<char> = None;

        for c in iter: str_input.chars()
            invariant
                iter.seq() == str_input@,
                (words_string_views(result@), current_word@, prev_char)
                    == words_ascii_state(
                        str_input@,
                        if iter.index() == 0 {
                            0nat
                        } else {
                            (iter.index() - 1) as nat
                        },
                    ),
                pending == if iter.index() == 0 {
                    None
                } else {
                    Some(str_input@[(iter.index() - 1) as int])
                },
        {
            let previous_pending = pending;
            if let Some(pending_char) = previous_pending {
                words_ascii_apply(
                    &mut result,
                    &mut current_word,
                    &mut prev_char,
                    pending_char,
                    Some(c),
                );
            }
            pending = Some(c);

            proof {
                let i = iter.index();
                reveal(words_ascii_state);
                assert(c == str_input@[i as int]);
                if i > 0 {
                    assert(previous_pending == Some(str_input@[(i - 1) as int]));
                    assert((words_string_views(result@), current_word@, prev_char)
                        == words_ascii_state(str_input@, i as nat));
                } else {
                    assert((words_string_views(result@), current_word@, prev_char)
                        == words_ascii_state(str_input@, 0nat));
                }
                assert(pending == Some(str_input@[i as int]));
            }
        }

        if let Some(pending_char) = pending {
            words_ascii_apply(
                &mut result,
                &mut current_word,
                &mut prev_char,
                pending_char,
                None,
            );
        }
        if !current_word.is_empty() {
            result.push(current_word);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_string() {
        let result = words("");
        let expected: Vec<String> = vec![];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_single_word() {
        let result = words("hello");
        let expected = vec!["hello".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_space_separated() {
        let result = words("hello world");
        let expected = vec!["hello".to_string(), "world".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_hyphen_separated() {
        let result = words("foo-bar");
        let expected = vec!["foo".to_string(), "bar".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_underscore_separated() {
        let result = words("lorem_ipsum");
        let expected = vec!["lorem".to_string(), "ipsum".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_mixed_separators() {
        let result = words("foo-bar_baz hello");
        let expected = vec![
            "foo".to_string(),
            "bar".to_string(),
            "baz".to_string(),
            "hello".to_string(),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_pascal_case() {
        let result = words("FooBarBazHello");
        let expected = vec![
            "Foo".to_string(),
            "Bar".to_string(),
            "Baz".to_string(),
            "Hello".to_string(),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_camel_case() {
        let result = words("fooBarBazHello");
        let expected = vec![
            "foo".to_string(),
            "Bar".to_string(),
            "Baz".to_string(),
            "Hello".to_string(),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_with_numbers() {
        let result = words("Int8Value");
        let expected = vec!["Int".to_string(), "8".to_string(), "Value".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_with_special_characters() {
        let result = words("hello@world#2023");
        let expected = vec!["hello".to_string(), "world".to_string(), "2023".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_unicode_characters() {
        let result = words("こんにちは世界");
        let expected = vec!["こんにちは世界".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_multiple_uppercase_letters() {
        let result = words("HTTPRequest");
        let expected = vec!["HTTP".to_string(), "Request".to_string()];
        assert_eq!(result, expected);
    }

    #[test]
    fn keeps_a_trailing_uppercase_acronym_together() {
        assert_eq!(words("ABC"), vec!["ABC".to_string()]);
    }

    #[test]
    fn test_acronym_before_word() {
        let result = words("XMLParser");
        assert_eq!(result, vec!["XML", "Parser"]);
    }

    #[test]
    fn test_consecutive_digits() {
        let result = words("version2Release10");
        let expected = vec![
            "version".to_string(),
            "2".to_string(),
            "Release".to_string(),
            "10".to_string(),
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_leading_and_trailing_separators() {
        let result = words("_startMiddle_end_");
        let expected = vec!["start".to_string(), "Middle".to_string(), "end".to_string()];
        assert_eq!(result, expected);
    }
}
