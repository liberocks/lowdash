/// Splits a collection into matching and non-matching vectors.
/// The predicate receives `(item, index)`; each output keeps input order.
///
/// **Time Complexity:** O(n), where `n` is the collection length.
///
/// # Arguments
///
/// * `collection` - Items to split.
/// * `predicate` - Function called as `(item, index)`.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `F` - Predicate type.
///
/// # Returns
///
/// * `(Vec<T>, Vec<T>)` - `(kept, rejected)`.
///
/// # Examples
///
/// ```rust
/// use lowdash::filter_reject;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// // Separate even and odd numbers
/// let (evens, odds) = filter_reject(&numbers, |&x, _| x % 2 == 0);
/// assert_eq!(evens, vec![2, 4]);
/// assert_eq!(odds, vec![1, 3, 5]);
/// ```
///
/// ```rust
/// use lowdash::filter_reject;
///
/// #[derive(Debug, PartialEq, Clone)]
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
///
/// // Separate people who are at least 30 years old
/// let (adults, juniors) = filter_reject(&people, |person, _| person.age >= 30);
/// assert_eq!(adults, vec![
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Carol".to_string(), age: 35 },
/// ]);
/// assert_eq!(juniors, vec![
///     Person { name: "Alice".to_string(), age: 25 },
/// ]);
/// ```
#[cfg(not(verus_only))]
pub fn filter_reject<T, F>(collection: &[T], predicate: F) -> (Vec<T>, Vec<T>)
where
    T: Clone,
    F: Fn(&T, usize) -> bool,
{
    let mut kept = Vec::with_capacity(collection.len());
    let mut rejected = Vec::with_capacity(collection.len());

    for (index, item) in collection.iter().enumerate() {
        if predicate(item, index) {
            kept.push(item.clone());
        } else {
            rejected.push(item.clone());
        }
    }

    (kept, rejected)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn filter_reject<T: Clone, F>(collection: &[T], predicate: F) -> (result: (Vec<T>, Vec<T>))
    where
        F: Fn(&T, usize) -> bool,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(predicate, (&collection[i], i as usize)),
        ensures
            result.0.len() <= collection.len(),
            result.1.len() <= collection.len(),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut kept: Vec<T> = Vec::new();
        let mut rejected: Vec<T> = Vec::new();
        while index < length
            invariant
                index <= length,
                kept.len() <= index,
                rejected.len() <= index,
                length == collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(predicate, (&collection[i], i as usize)),
            decreases length - index
        {
            if predicate(&collection[index], index) {
                kept.push(collection[index].clone());
            } else {
                rejected.push(collection[index].clone());
            }
            index += 1;
        }
        (kept, rejected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Clone)]
    struct Person {
        name: String,
        age: u32,
    }

    #[test]
    fn test_filter_reject_basic() {
        let numbers = vec![1, 2, 3, 4, 5];
        // Separate even and odd numbers
        let (evens, odds) = filter_reject(&numbers, |&x, _| x % 2 == 0);
        assert_eq!(evens, vec![2, 4]);
        assert_eq!(odds, vec![1, 3, 5]);
    }

    #[test]
    fn test_filter_reject_with_indices() {
        let data = vec!["a", "b", "c", "d", "e"];
        // Separate elements at even and odd indices
        let (even_indices, odd_indices) = filter_reject(&data, |_, index| index % 2 == 0);
        assert_eq!(even_indices, vec!["a", "c", "e"]);
        assert_eq!(odd_indices, vec!["b", "d"]);
    }

    #[test]
    fn test_filter_reject_empty_collection() {
        let empty: Vec<i32> = vec![];
        let (kept, rejected) = filter_reject(&empty, |&x, _| x > 0);
        assert_eq!(kept, Vec::<i32>::new());
        assert_eq!(rejected, Vec::<i32>::new());
    }

    #[test]
    fn test_filter_reject_all_kept() {
        let numbers = vec![1, 2, 3];
        // All predicates return true
        let (kept, rejected) = filter_reject(&numbers, |&x, _| x > 0);
        assert_eq!(kept, vec![1, 2, 3]);
        assert_eq!(rejected, Vec::<i32>::new());
    }

    #[test]
    fn test_filter_reject_all_rejected() {
        let numbers = vec![1, 2, 3];
        // All predicates return false
        let (kept, rejected) = filter_reject(&numbers, |&x, _| x < 0);
        assert_eq!(kept, Vec::<i32>::new());
        assert_eq!(rejected, vec![1, 2, 3]);
    }

    #[test]
    fn test_filter_reject_with_structs() {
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
                age: 28,
            },
        ];

        // Separate people who are at least 30 years old
        let (adults, juniors) = filter_reject(&people, |person, _| person.age >= 30);
        assert_eq!(
            adults,
            vec![
                Person {
                    name: "Bob".to_string(),
                    age: 30
                },
                Person {
                    name: "Carol".to_string(),
                    age: 35
                },
            ]
        );
        assert_eq!(
            juniors,
            vec![
                Person {
                    name: "Alice".to_string(),
                    age: 25
                },
                Person {
                    name: "Dave".to_string(),
                    age: 28
                },
            ]
        );
    }

    #[test]
    fn test_filter_reject_with_various_conditions() {
        let mixed = vec![Some(1), None, Some(2), Some(3), None];
        // Keep Some(_) and reject None
        let (somes, nones) = filter_reject(&mixed, |item, _| item.is_some());
        assert_eq!(somes, vec![Some(1), Some(2), Some(3)]);
        assert_eq!(nones, vec![None, None]);
    }

    #[test]
    fn test_filter_reject_preserves_order() {
        let numbers = vec![5, 3, 8, 1, 4, 7, 2];
        // Keep numbers greater than 4
        let (kept, rejected) = filter_reject(&numbers, |&x, _| x > 4);
        assert_eq!(kept, vec![5, 8, 7]);
        assert_eq!(rejected, vec![3, 1, 4, 2]);
    }

    #[test]
    fn test_filter_reject_with_strings() {
        let words = vec!["apple", "banana", "avocado", "cherry", "apricot"];
        // Keep words that start with 'a'
        let (a_words, other_words) = filter_reject(&words, |word, _| word.starts_with('a'));
        assert_eq!(a_words, vec!["apple", "avocado", "apricot"]);
        assert_eq!(other_words, vec!["banana", "cherry"]);
    }

    #[test]
    fn test_filter_reject_with_floats() {
        let floats = vec![1.5, 2.3, 3.7, 4.0, 5.2];
        // Keep floats greater than 3.0
        let (high_floats, low_floats) = filter_reject(&floats, |&x, _| x > 3.0);
        assert_eq!(high_floats, vec![3.7, 4.0, 5.2]);
        assert_eq!(low_floats, vec![1.5, 2.3]);
    }
}
