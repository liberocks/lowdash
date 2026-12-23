/// Splits a collection around the first occurrence of `separator`.
///
/// The separator is omitted from the returned slices. An empty separator
/// matches at the beginning. The returned slices borrow from `collection`, so
/// this operation does not allocate.
///
/// **Time Complexity:** O(n * m), where `n` is the collection length and `m` is
/// the separator length.
/// **Space Complexity:** O(1) auxiliary space.
///
/// # Examples
/// ```rust
/// use lowdash::cut;
///
/// let result = cut(&[1, 2, 3, 4], &[2, 3]);
/// assert_eq!(result, Some((&[1][..], &[4][..])));
/// ```
#[cfg(not(verus_only))]
pub fn cut<'a, T>(collection: &'a [T], separator: &[T]) -> Option<(&'a [T], &'a [T])>
where
    T: PartialEq,
{
    if separator.is_empty() {
        return Some((&collection[..0], collection));
    }

    if separator.len() > collection.len() {
        return None;
    }

    let last_start = collection.len() - separator.len();
    for index in 0..=last_start {
        if collection[index] == separator[0]
            && collection[index + 1..index + separator.len()] == separator[1..]
        {
            return Some((&collection[..index], &collection[index + separator.len()..]));
        }
    }

    None
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn cut<'a, T>(
        collection: &'a [T],
        separator: &[T],
    ) -> (result: Option<(&'a [T], &'a [T])>)
    where
        T: PartialEq,
    {
        if separator.len() == 0 {
            return Some((&collection[0..0], collection));
        }
        if separator.len() > collection.len() {
            return None;
        }

        let length = collection.len();
        let separator_length = separator.len();
        let last_start = length - separator_length;
        let start_count = last_start + 1;
        let mut start = 0usize;
        while start < start_count
            invariant
                start <= start_count,
                start_count == last_start + 1,
                last_start + separator_length == length,
                length == collection.len(),
                separator_length == separator.len(),
            decreases start_count - start
        {
            assert(start + separator_length <= length);
            let mut offset = 0usize;
            let mut matches = true;
            while offset < separator_length && matches
                invariant
                    offset <= separator_length,
                    start + separator_length <= length,
                    start + offset <= length,
                    length == collection.len(),
                    separator_length == separator.len(),
                decreases separator_length - offset
            {
                assert(offset < separator_length);
                assert(start + offset < length);
                if collection[start + offset] != separator[offset] {
                    matches = false;
                }
                offset += 1;
            }

            if matches {
                return Some((&collection[0..start], &collection[start + separator_length..]));
            }
            start += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_the_first_separator() {
        assert_eq!(
            cut(&[1, 2, 3, 2, 4], &[2]),
            Some((&[1][..], &[3, 2, 4][..]))
        );
    }

    #[test]
    fn omits_a_multi_item_separator() {
        assert_eq!(cut(&[1, 2, 3, 4], &[2, 3]), Some((&[1][..], &[4][..])));
    }

    #[test]
    fn returns_none_when_separator_is_missing_or_too_large() {
        assert_eq!(cut(&[1, 2, 3], &[4]), None);
        assert_eq!(cut(&[1, 2], &[1, 2, 3]), None);
    }

    #[test]
    fn empty_separator_matches_at_the_beginning() {
        assert_eq!(cut(&[1, 2], &[]), Some((&[][..], &[1, 2][..])));
    }

    #[test]
    fn accepts_non_clone_values() {
        #[derive(Debug, PartialEq)]
        struct Item(u8);

        let values = [Item(1), Item(2), Item(3)];
        let (before, after) = cut(&values, &[Item(2)]).unwrap();

        assert_eq!(before, &[Item(1)]);
        assert_eq!(after, &[Item(3)]);
    }
}
