/// Returns `true` when two collections contain the same values with the same
/// multiplicities, regardless of order.
///
/// Equality uses `PartialEq`; duplicate values are matched one at a time.
///
/// **Time Complexity:** O(n²), where `n` is the collection length.
/// **Space Complexity:** O(n) for match tracking.
///
/// # Examples
/// ```rust
/// use lowdash::elements_match;
///
/// assert!(elements_match(&[1, 2, 1], &[1, 1, 2]));
/// assert!(!elements_match(&[1, 2], &[1, 1]));
/// ```
#[cfg(not(verus_only))]
pub fn elements_match<T>(left: &[T], right: &[T]) -> bool
where
    T: PartialEq,
{
    if left.len() != right.len() {
        return false;
    }

    let mut matched = vec![false; right.len()];

    for item in left {
        let mut index = 0;
        while index < right.len() {
            if !matched[index] && item == &right[index] {
                break;
            }
            index += 1;
        }

        if index == right.len() {
            return false;
        }
        matched[index] = true;
    }

    true
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn elements_match<T>(left: &[T], right: &[T]) -> (matches: bool)
    where
        T: PartialEq,
    {
        if left.len() != right.len() {
            return false;
        }

        let length = left.len();
        let mut left_index = 0usize;
        let mut matched: Vec<usize> = Vec::new();
        while left_index < length
            invariant
                left_index <= length,
                matched.len() == left_index,
                length == left.len(),
                length == right.len(),
            decreases length - left_index
        {
            let mut right_index = 0usize;
            let mut found = false;
            let mut selected = 0usize;
            while right_index < length && !found
                invariant
                    right_index <= length,
                    matched.len() == left_index,
                    left_index < length,
                    found ==> selected < length,
                    length == left.len(),
                    length == right.len(),
                decreases length - right_index
            {
                if !matched.contains(&right_index) && left[left_index] == right[right_index] {
                    selected = right_index;
                    found = true;
                }
                right_index += 1;
            }

            if !found {
                return false;
            }
            assert(selected < length);
            matched.push(selected);
            left_index += 1;
        }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_order_but_counts_duplicates() {
        assert!(elements_match(&[1, 2, 1], &[1, 1, 2]));
        assert!(!elements_match(&[1, 2], &[1, 1]));
    }

    #[test]
    fn handles_empty_and_different_length_inputs() {
        assert!(elements_match::<i32>(&[], &[]));
        assert!(!elements_match(&[1], &[]));
    }

    #[test]
    fn accepts_non_clone_values() {
        #[derive(Debug, PartialEq)]
        struct Item(u8);

        let left = [Item(1), Item(2), Item(1)];
        let right = [Item(1), Item(1), Item(2)];

        assert!(elements_match(&left, &right));
    }

    #[test]
    fn follows_partial_eq_for_nan() {
        assert!(!elements_match(&[f64::NAN], &[f64::NAN]));
    }
}
