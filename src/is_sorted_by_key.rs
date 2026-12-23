use std::cmp::Ordering;

/// Returns `true` when keys from `iteratee` are in non-decreasing order.
/// Incomparable keys, including `NaN`, return `false`.
///
/// The iteratee is called once per visited item.
///
/// **Time Complexity:** O(n), where `n` is the collection length.
///
/// # Arguments
///
/// * `collection` - Items to check.
/// * `iteratee` - Function returning each item's sort key.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `K` - Partially ordered key type.
/// * `F` - Iteratee type.
///
/// # Returns
///
/// * `bool` - Whether the collection is sorted by its keys.
///
/// # Examples
///
/// ```rust
/// use lowdash::is_sorted_by_key;
///
/// let numbers = vec![
///     (1, "a"),
///     (2, "b"),
///     (3, "c"),
///     (4, "d"),
/// ];
/// let result = is_sorted_by_key(&numbers, |item| item.0);
/// assert_eq!(result, true);
/// ```
///
/// ```rust
/// use lowdash::is_sorted_by_key;
///
/// let numbers = vec![
///     (1, "a"),
///     (3, "b"),
///     (2, "c"),
///     (4, "d"),
/// ];
/// let result = is_sorted_by_key(&numbers, |item| item.0);
/// assert_eq!(result, false);
/// ```
///
/// ```rust
/// use lowdash::is_sorted_by_key;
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
/// let result = is_sorted_by_key(&people, |p| p.age);
/// assert_eq!(result, true);
/// ```
///
/// ```rust
/// use lowdash::is_sorted_by_key;
///
/// let floats = vec![
///     (1.1, "apple"),
///     (2.2, "banana"),
///     (3.3, "cherry"),
///     (4.4, "date"),
/// ];
/// let result = is_sorted_by_key(&floats, |item| item.0);
/// assert_eq!(result, true);
/// ```
#[cfg(not(verus_only))]
pub fn is_sorted_by_key<T, K, F>(collection: &[T], iteratee: F) -> bool
where
    F: Fn(&T) -> K,
    K: PartialOrd,
{
    if collection.len() < 2 {
        return true;
    }

    let mut previous_key = iteratee(&collection[0]);
    for item in &collection[1..] {
        let next_key = iteratee(item);
        match previous_key.partial_cmp(&next_key) {
            Some(Ordering::Greater) | None => return false,
            Some(Ordering::Less) | Some(Ordering::Equal) => {}
        }
        previous_key = next_key;
    }

    true
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn is_sorted_by_key<T, K, F>(collection: &[T], iteratee: F) -> bool
    where
        F: Fn(&T) -> K,
        K: PartialOrd,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(iteratee, (&collection[i],)),
    {
        if collection.len() < 2 {
            return true;
        }

        let length = collection.len();
        let mut previous_key = iteratee(&collection[0]);
        let mut index = 1usize;
        while index < length
            invariant
                1 <= index,
                index <= length,
                length == collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(iteratee, (&collection[i],)),
            decreases length - index
        {
            let next_key = iteratee(&collection[index]);
            match previous_key.partial_cmp(&next_key) {
                Some(Ordering::Greater) | None => return false,
                Some(Ordering::Less) | Some(Ordering::Equal) => {},
            }
            previous_key = next_key;
            index += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
    struct Person {
        name: String,
        age: u32,
    }

    #[test]
    fn test_is_sorted_by_key_empty_collection() {
        let empty: Vec<i32> = vec![];
        let result = is_sorted_by_key(&empty, |&x| x);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_single_element() {
        let single = vec![1];
        let result = is_sorted_by_key(&single, |&x| x);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_already_sorted() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = is_sorted_by_key(&numbers, |&x| x);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_not_sorted() {
        let numbers = vec![1, 3, 2, 4, 5];
        let result = is_sorted_by_key(&numbers, |&x| x);
        assert!(!result);
    }

    #[test]
    fn test_is_sorted_by_key_with_duplicates_sorted() {
        let numbers = vec![1, 2, 2, 3, 4, 4, 5];
        let result = is_sorted_by_key(&numbers, |&x| x);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_with_duplicates_not_sorted() {
        let numbers = vec![1, 2, 2, 1, 4, 5];
        let result = is_sorted_by_key(&numbers, |&x| x);
        assert!(!result);
    }

    #[test]
    fn calls_iteratee_once_per_visited_item() {
        let calls = Cell::new(0);
        let numbers = [1, 2, 3, 4];

        assert!(is_sorted_by_key(&numbers, |number| {
            calls.set(calls.get() + 1);
            *number
        }));
        assert_eq!(calls.get(), numbers.len());
    }

    #[test]
    fn test_is_sorted_by_key_structs_sorted() {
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
        let result = is_sorted_by_key(&people, |p| p.age);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_structs_not_sorted() {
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
        let result = is_sorted_by_key(&people, |p| p.age);
        assert!(!result);
    }

    #[test]
    fn test_is_sorted_by_key_complex_structs_sorted() {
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
            Person {
                name: "Dave".to_string(),
                age: 40,
            },
        ];
        let result = is_sorted_by_key(&people, |p| (p.age, p.name.clone()));
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_complex_structs_not_sorted() {
        let people = vec![
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
            Person {
                name: "Carol".to_string(),
                age: 25,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
        ];
        let result = is_sorted_by_key(&people, |p| (p.age, p.name.clone()));
        assert!(result); // This is correct since (25, "Alice") <= (25, "Carol") <= (30, "Bob")
    }

    #[test]
    fn test_is_sorted_by_key_floats_sorted() {
        let floats = vec![1.1, 2.2, 3.3, 4.4, 5.5];
        let result = is_sorted_by_key(&floats, |&x| x);
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_floats_not_sorted() {
        let floats = vec![1.1, 3.3, 2.2, 4.4];
        let result = is_sorted_by_key(&floats, |&x| x);
        assert!(!result);
    }

    #[test]
    fn test_is_sorted_by_key_with_nan_floats_sorted() {
        let floats = vec![f64::NAN, f64::NAN, f64::NAN];
        // Comparisons involving NaN always return false, so the function should return false
        let result = is_sorted_by_key(&floats, |&x| x);
        assert!(!result); // Ensure the function returns false
    }

    #[test]
    fn test_is_sorted_by_key_with_partial_order() {
        #[derive(Debug, PartialEq, PartialOrd, Clone)]
        struct BoxedNumber {
            value: Option<i32>,
        }

        let collection = vec![
            BoxedNumber { value: Some(1) },
            BoxedNumber { value: Some(2) },
            BoxedNumber { value: Some(3) },
        ];
        let result = is_sorted_by_key(&collection, |bn| bn.value.unwrap());
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_with_optionals_sorted() {
        let collection = vec![Some(1), Some(2), Some(3), Some(4)];
        let result = is_sorted_by_key(&collection, |&x| x.unwrap());
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_with_optionals_not_sorted() {
        let collection = vec![Some(1), Some(3), Some(2), Some(4)];
        let result = is_sorted_by_key(&collection, |&x| x.unwrap());
        assert!(!result);
    }

    #[test]
    fn test_is_sorted_by_key_with_custom_iteratee() {
        let words = vec!["apple", "banana", "cherry", "date"];
        // Sort by the length of the string
        let result = is_sorted_by_key(&words, |word| word.len());
        assert!(!result); // Updated expectation to false
    }

    #[test]
    fn test_is_sorted_by_key_with_custom_iteratee_sorted() {
        let words = vec!["fig", "date", "apple", "banana", "cherry"];
        // Sort by the length of the string
        let result = is_sorted_by_key(&words, |word| word.len());
        assert!(result);
    }

    #[test]
    fn test_is_sorted_by_key_with_custom_iteratee_not_sorted() {
        let words = vec!["apple", "banana", "fig", "date"];
        // Sort by the length of the string
        let result = is_sorted_by_key(&words, |word| word.len());
        assert!(!result);
    }
}
