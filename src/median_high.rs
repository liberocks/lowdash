/// Returns the upper middle value after sorting a copy of `values`.
///
/// For an odd number of values this is the ordinary middle item. For an even
/// number it is the item immediately above the midpoint. Empty input returns
/// `None`; the input is not changed.
///
/// **Time Complexity:** O(n log n) time and O(n) space.
///
/// # Examples
/// ```rust
/// use lowdash::median_high;
///
/// assert_eq!(median_high(&[1, 4, 2, 3]), Some(3));
/// assert_eq!(median_high(&[1, 3, 2]), Some(2));
/// ```
#[cfg(not(verus_only))]
pub fn median_high<T>(values: &[T]) -> Option<T>
where
    T: Ord + Clone,
{
    if values.is_empty() {
        return None;
    }

    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    Some(sorted[sorted.len() / 2].clone())
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn median_high<T>(values: &[T]) -> (result: Option<T>)
    where
        T: Ord + Clone,
        ensures
            match result {
                Some(_) => values.len() > 0,
                None => values.len() == 0,
            },
    {
        let length = values.len();
        if length == 0 {
            return None;
        }

        let mut sorted: Vec<T> = Vec::new();
        let mut index = 0usize;
        while index < length
            invariant
                index <= length,
                sorted.len() == index,
                length == values.len(),
            decreases length - index
        {
            sorted.push(values[index].clone());
            index += 1;
        }

        let mut outer = 1usize;
        while outer < length
            invariant
                1 <= outer,
                outer <= length,
                sorted.len() == length,
                length == values.len(),
            decreases length - outer
        {
            let mut cursor = outer;
            while cursor > 0
                invariant
                    cursor <= outer,
                    outer < length,
                    sorted.len() == length,
                decreases cursor
            {
                if sorted[cursor] < sorted[cursor - 1] {
                    let previous = sorted[cursor - 1].clone();
                    let current = sorted[cursor].clone();
                    sorted[cursor - 1] = current;
                    sorted[cursor] = previous;
                    cursor -= 1;
                } else {
                    break;
                }
            }
            outer += 1;
        }

        let middle = length / 2;
        assert(middle < length);
        Some(sorted[middle].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_upper_middle_for_even_and_middle_for_odd_lengths() {
        assert_eq!(median_high(&[1, 4, 2, 3]), Some(3));
        assert_eq!(median_high(&[1, 3, 2]), Some(2));
    }

    #[test]
    fn handles_empty_and_singleton_inputs() {
        assert_eq!(median_high::<i32>(&[]), None);
        assert_eq!(median_high(&[42]), Some(42));
    }

    #[test]
    fn preserves_duplicates_and_negative_ordering() {
        assert_eq!(median_high(&[-5, -1, -3, -3]), Some(-3));
        assert_eq!(median_high(&[1, 2, 2, 2]), Some(2));
    }

    #[test]
    fn does_not_change_the_input() {
        let values = [4, 1, 3, 2];

        assert_eq!(median_high(&values), Some(3));
        assert_eq!(values, [4, 1, 3, 2]);
    }

    #[test]
    fn supports_custom_ordered_types() {
        #[derive(Debug, PartialEq, Eq, Ord, PartialOrd, Clone)]
        struct Person {
            age: u8,
            name: &'static str,
        }

        let people = [
            Person { age: 30, name: "a" },
            Person { age: 20, name: "b" },
            Person { age: 40, name: "c" },
            Person { age: 10, name: "d" },
        ];

        assert_eq!(median_high(&people), Some(Person { age: 30, name: "a" }));
    }
}
