/// Returns items whose key from `iteratee` has appeared before.
/// Each occurrence after the first is included.
///
/// # Arguments
/// * `collection` - Items to inspect.
/// * `iteratee` - Function returning the duplicate-detection key.
///
/// # Returns
/// * `Vec<T>` - Duplicate items after their first keyed occurrence.
///
/// # Examples
/// ```rust
/// use lowdash::find_duplicates_by;
/// let numbers = vec![1, 2, 3, 4];
/// let result = find_duplicates_by(&numbers, |x| x % 2);
/// assert_eq!(result, vec![3, 4]); // Second occurrences of duplicated keys
/// ```
///
/// ```rust
/// use lowdash::find_duplicates_by;
///
/// #[derive(Debug, Clone, PartialEq)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Carol".to_string(), age: 25 },
/// ];
///
/// let result = find_duplicates_by(&people, |p| p.age);
/// assert_eq!(result, vec![
///     Person { name: "Carol".to_string(), age: 25 },
/// ]);
/// ```
#[cfg(not(verus_only))]
pub fn find_duplicates_by<T, U, F>(collection: &[T], iteratee: F) -> Vec<T>
where
    T: Clone,
    U: Eq + std::hash::Hash,
    F: Fn(&T) -> U,
{
    use std::collections::HashSet;

    let mut seen = HashSet::new();
    let mut result = Vec::with_capacity(collection.len());

    for item in collection {
        let key = iteratee(item);
        if !seen.insert(key) {
            result.push(item.clone());
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn find_duplicates_by<T, U, F>(collection: &[T], iteratee: F) -> (result: Vec<T>)
    where
        T: Clone,
        U: Eq,
        F: Fn(&T) -> U,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(iteratee, (&collection[i],)),
        ensures
            result.len() <= collection.len(),
    {
        let length = collection.len();
        let mut index = 0usize;
        let mut keys: Vec<U> = Vec::new();
        while index < length
            invariant
                index <= length,
                keys.len() == index,
                length == collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(iteratee, (&collection[i],)),
            decreases length - index
        {
            keys.push(iteratee(&collection[index]));
            index += 1;
        }

        let mut index = 0usize;
        let mut result: Vec<T> = Vec::new();
        while index < length
            invariant
                index <= length,
                keys.len() == length,
                result.len() <= index,
                length == collection.len(),
            decreases length - index
        {
            let mut previous = 0usize;
            let mut duplicate = false;
            while previous < index
                invariant
                    previous <= index,
                    index < length,
                    keys.len() == length,
                decreases index - previous
            {
                if keys[previous] == keys[index] {
                    duplicate = true;
                }
                previous += 1;
            }

            if duplicate {
                result.push(collection[index].clone());
            }
            index += 1;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_duplicates_by_remainder() {
        let numbers = vec![1, 2, 3, 4];
        let result = find_duplicates_by(&numbers, |x| x % 2);
        assert_eq!(result, vec![3, 4]); // Second occurrences of duplicated keys
    }

    #[test]
    fn test_find_duplicates_by_length() {
        let words = vec!["a", "ab", "cd", "ef", "abcd"];
        let result = find_duplicates_by(&words, |s| s.len());
        assert_eq!(result, vec!["cd", "ef"]); // Words with length 2 appear more than once
    }

    #[test]
    fn test_find_duplicates_by_empty() {
        let collection: Vec<i32> = vec![];
        let result = find_duplicates_by(&collection, |x| x % 2);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_duplicates_by_with_struct() {
        #[derive(Debug, Clone, PartialEq)]
        struct Person {
            name: String,
            age: u32,
        }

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
                age: 25,
            },
        ];

        // Test duplicates by age
        let result = find_duplicates_by(&people, |p| p.age);
        assert_eq!(
            result,
            vec![Person {
                name: "Carol".to_string(),
                age: 25,
            },]
        );

        // Test duplicates by name first letter
        let name_result = find_duplicates_by(&people, |p| p.name.chars().next().unwrap());
        assert_eq!(name_result, Vec::new()); // No duplicate first letters
    }

    #[test]
    fn test_find_duplicates_by_all_same() {
        let numbers = vec![1, 2, 3, 4];
        let result = find_duplicates_by(&numbers, |_| 1);
        assert_eq!(result, vec![2, 3, 4]); // All except first are duplicates
    }

    #[test]
    fn test_find_duplicates_by_floats() {
        let floats = vec![1.1, 2.2, 3.3, 2.2, 4.4, 1.1];
        let result = find_duplicates_by(&floats, |x: &f64| (*x).to_bits());
        assert_eq!(result, vec![2.2, 1.1]);
    }
}
