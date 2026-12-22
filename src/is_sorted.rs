use std::cmp::Ordering;

/// Returns `true` when items are in non-decreasing order.
/// Incomparable pairs, including comparisons involving `NaN`, return `false`.
///
/// **Time Complexity:** O(n), where `n` is the collection length.
///
/// # Arguments
///
/// * `collection` - Items to check.
///
/// # Type Parameters
///
/// * `T` - Partially ordered item type.
///
/// # Returns
///
/// * `bool` - Whether the collection is sorted.
///
/// # Examples
///
/// ```rust
/// use lowdash::is_sorted;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// assert_eq!(is_sorted(&numbers), true);
/// ```
///
/// ```rust
/// use lowdash::is_sorted;
///
/// let numbers = vec![5, 4, 3, 2, 1];
/// assert_eq!(is_sorted(&numbers), false);
/// ```
///
/// ```rust
/// use lowdash::is_sorted;
///
/// #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Carol".to_string(), age: 35 },
/// ];
/// assert_eq!(is_sorted(&people), true);
/// ```
///
/// ```rust
/// use lowdash::is_sorted;
///
/// let floats = vec![1.1, 2.2, 3.3, 4.4];
/// assert_eq!(is_sorted(&floats), true);
/// ```
///
/// ```rust
/// use lowdash::is_sorted;
///
/// let floats = vec![1.1, f64::NAN, 3.3];
/// // Note: Any comparison with NaN returns false, so the slice is not considered sorted.
/// assert_eq!(is_sorted(&floats), false);
/// ```
#[cfg(not(verus_only))]
pub fn is_sorted<T>(collection: &[T]) -> bool
where
    T: PartialOrd,
{
    for i in 1..collection.len() {
        match collection[i - 1].partial_cmp(&collection[i]) {
            Some(Ordering::Greater) | None => return false,
            Some(Ordering::Less) | Some(Ordering::Equal) => continue,
        }
    }
    true
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn is_sorted<T: PartialOrd>(collection: &[T]) -> bool {
        if collection.len() < 2 {
            return true;
        }

        let length = collection.len();
        let mut index = 1usize;
        while index < length
            invariant
                1 <= index,
                index <= length,
                length == collection.len(),
            decreases length - index
        {
            assert(index > 0);
            assert(index - 1 < collection.len());
            assert(index < collection.len());
            match collection[index - 1].partial_cmp(&collection[index]) {
                Some(Ordering::Greater) | None => return false,
                Some(Ordering::Less) | Some(Ordering::Equal) => {},
            }
            index += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
    struct Person {
        name: String,
        age: u32,
    }

    #[test]
    fn test_is_sorted_empty() {
        let empty: Vec<i32> = vec![];
        assert!(is_sorted(&empty));
    }

    #[test]
    fn test_is_sorted_single_element() {
        let single = vec![1];
        assert!(is_sorted(&single));
    }

    #[test]
    fn test_is_sorted_already_sorted() {
        let numbers = vec![1, 2, 3, 4, 5];
        assert!(is_sorted(&numbers));
    }

    #[test]
    fn test_is_sorted_not_sorted() {
        let numbers = vec![1, 3, 2, 4, 5];
        assert!(!is_sorted(&numbers));
    }

    #[test]
    fn test_is_sorted_with_duplicates_sorted() {
        let numbers = vec![1, 2, 2, 3, 4, 4, 5];
        assert!(is_sorted(&numbers));
    }

    #[test]
    fn test_is_sorted_with_duplicates_not_sorted() {
        let numbers = vec![1, 2, 2, 1, 4, 5];
        assert!(!is_sorted(&numbers));
    }

    #[test]
    fn test_is_sorted_structs_sorted() {
        let people = vec![
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
            Person {
                name: "Carol".to_string(),
                age: 35,
            },
        ];
        assert!(is_sorted(&people));
    }

    #[test]
    fn test_is_sorted_structs_not_sorted() {
        let people = vec![
            Person {
                name: "Carol".to_string(),
                age: 35,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
        ];
        assert!(!is_sorted(&people));
    }

    #[test]
    fn test_is_sorted_floats_sorted() {
        let floats = vec![1.1, 2.2, 3.3, 4.4, 5.5];
        assert!(is_sorted(&floats));
    }

    #[test]
    fn test_is_sorted_floats_not_sorted() {
        let floats = vec![1.1, 3.3, 2.2, 4.4];
        assert!(!is_sorted(&floats));
    }

    #[test]
    fn test_is_sorted_floats_with_nan() {
        let floats = vec![1.1, f64::NAN, 3.3];
        // Any comparison with NaN returns false, so the slice is not considered sorted.
        assert!(!is_sorted(&floats));
    }

    #[test]
    fn test_is_sorted_floats_with_infinity() {
        let floats = vec![1.1, 2.2, f64::INFINITY, 4.4];
        // Since Infinity > 4.4, the slice is not sorted.
        assert!(!is_sorted(&floats));
    }

    #[test]
    fn test_is_sorted_characters_sorted() {
        let chars = vec!['a', 'b', 'c', 'd', 'e'];
        assert!(is_sorted(&chars));
    }

    #[test]
    fn test_is_sorted_characters_not_sorted() {
        let chars = vec!['a', 'c', 'b', 'd'];
        assert!(!is_sorted(&chars));
    }

    #[test]
    fn test_is_sorted_with_optionals_sorted() {
        let collection = vec![Some(1), Some(2), Some(3)];
        assert!(is_sorted(&collection));
    }

    #[test]
    fn test_is_sorted_with_optionals_not_sorted() {
        let collection = vec![Some(1), Some(3), Some(2)];
        assert!(!is_sorted(&collection));
    }
}
