/// Returns items whose key from `iteratee` appears exactly once, in input order.
///
/// # Arguments
/// * `collection` - Items to inspect.
/// * `iteratee` - Function returning the uniqueness key.
///
/// # Returns
/// * `Vec<T>` - Items with a unique generated key.
///
/// # Examples
/// ```rust
/// use lowdash::find_uniques_by;
/// let numbers = vec![1, 2, 3, 4];
/// let result = find_uniques_by(&numbers, |x| x % 2);  // Group by even/odd
/// assert_eq!(result, vec![]);  // No unique remainders
/// ```
///
/// ```rust
/// use lowdash::find_uniques_by;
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
/// let result = find_uniques_by(&people, |p| p.age);
/// assert_eq!(result, vec![Person { name: "Bob".to_string(), age: 30 }]);
/// ```
#[cfg(not(verus_only))]
pub fn find_uniques_by<T, U, F>(collection: &[T], iteratee: F) -> Vec<T>
where
    T: Clone,
    U: Eq + std::hash::Hash,
    F: Fn(&T) -> U,
{
    use std::collections::HashMap;

    // Pre-compute keys so iteratee runs once per item
    let keys: Vec<U> = collection.iter().map(iteratee).collect();

    // Count using references into the cached keys Vec
    let mut counts: HashMap<&U, usize> = HashMap::with_capacity(keys.len().min(64));
    for key in &keys {
        let count = counts.entry(key).or_insert(0);
        if *count < 2 {
            *count += 1;
        }
    }

    // Collect items whose keys appear exactly once
    collection
        .iter()
        .zip(keys.iter())
        .filter(|(_, key)| counts.get(key) == Some(&1))
        .map(|(item, _)| item.clone())
        .collect()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn find_uniques_by<T, U, F>(collection: &[T], iteratee: F) -> (result: Vec<T>)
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
            let mut other = 0usize;
            let mut duplicate = false;
            while other < length
                invariant
                    other <= length,
                    index < length,
                    keys.len() == length,
                decreases length - other
            {
                if other != index && keys[other] == keys[index] {
                    duplicate = true;
                }
                other += 1;
            }

            if !duplicate {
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
    fn test_find_uniques_by_remainder() {
        let numbers = vec![1, 2, 3, 4];
        let result = find_uniques_by(&numbers, |x| x % 2);
        assert_eq!(result, vec![]); // No unique remainders
    }

    #[test]
    fn test_find_uniques_by_length() {
        let words = vec!["a", "ab", "abc", "ab", "abcd"];
        let result = find_uniques_by(&words, |s| s.len());
        assert_eq!(result, vec!["a", "abc", "abcd"]);
    }

    #[test]
    fn test_find_uniques_by_empty() {
        let collection: Vec<i32> = vec![];
        let result = find_uniques_by(&collection, |x| x % 2);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_uniques_by_with_struct() {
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

        // Test uniqueness by age
        let result = find_uniques_by(&people, |p| p.age);
        assert_eq!(
            result,
            vec![Person {
                name: "Bob".to_string(),
                age: 30,
            }]
        );

        // Test uniqueness by name first letter
        let name_result = find_uniques_by(&people, |p| p.name.chars().next().unwrap());
        assert_eq!(
            name_result,
            vec![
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
                }
            ]
        );
    }

    #[test]
    fn test_find_uniques_by_all_unique() {
        let numbers = vec![1, 2, 3];
        let result = find_uniques_by(&numbers, |x| x * 2);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_find_uniques_by_all_same() {
        let numbers = vec![1, 2, 3, 4];
        let result = find_uniques_by(&numbers, |_| 1);
        assert_eq!(result, Vec::<i32>::new());
    }
}
