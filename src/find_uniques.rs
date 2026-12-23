/// Returns values that appear exactly once, in input order.
///
/// # Arguments
/// * `collection` - Items to inspect.
///
/// # Returns
/// * `Vec<T>` - The values with one occurrence.
///
/// # Examples
/// ```rust
/// use lowdash::find_uniques;
/// let numbers = vec![1, 2, 2, 3, 3, 4];
/// let result = find_uniques(&numbers);
/// assert_eq!(result, vec![1, 4]);
/// ```
///
/// ```rust
/// use lowdash::find_uniques;
/// let words = vec!["apple", "banana", "apple", "cherry"];
/// let result = find_uniques(&words);
/// assert_eq!(result, vec!["banana", "cherry"]);
/// ```
///
/// ```rust
/// use lowdash::find_uniques;
///
/// #[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Alice".to_string(), age: 25 },
/// ];
///
/// let result = find_uniques(&people);
/// assert_eq!(result, vec![Person { name: "Bob".to_string(), age: 30 }]);
/// ```
#[cfg(not(verus_only))]
pub fn find_uniques<T>(collection: &[T]) -> Vec<T>
where
    T: Clone + Eq + std::hash::Hash,
{
    use std::collections::HashMap;

    let mut counts = HashMap::with_capacity(collection.len().min(128));

    // Count occurrences
    for item in collection {
        let count = counts.entry(item).or_insert(0);
        if *count < 2 {
            *count += 1;
        }
    }

    // Collect items that appear exactly once
    collection
        .iter()
        .filter(|item| counts.get(item) == Some(&1))
        .cloned()
        .collect()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn find_uniques<T>(collection: &[T]) -> (result: Vec<T>)
    where
        T: Clone + Eq,
        ensures
            result.len() <= collection.len(),
    {
        let mut index = 0usize;
        let mut result: Vec<T> = Vec::new();
        while index < collection.len()
            invariant
                index <= collection.len(),
                result.len() <= index,
            decreases collection.len() - index
        {
            let mut other = 0usize;
            let mut duplicate = false;
            while other < collection.len()
                invariant
                    other <= collection.len(),
                    index < collection.len(),
                decreases collection.len() - other
            {
                if other != index && collection[other] == collection[index] {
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
    fn test_find_uniques_numbers() {
        let collection = vec![1, 2, 2, 3, 3, 4];
        let result = find_uniques(&collection);
        assert_eq!(result, vec![1, 4]);
    }

    #[test]
    fn test_find_uniques_strings() {
        let collection = vec!["apple", "banana", "apple", "cherry"];
        let result = find_uniques(&collection);
        assert_eq!(result, vec!["banana", "cherry"]);
    }

    #[test]
    fn test_find_uniques_empty() {
        let collection: Vec<i32> = vec![];
        let result = find_uniques(&collection);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_uniques_all_duplicates() {
        let collection = vec![1, 1, 2, 2, 3, 3];
        let result = find_uniques(&collection);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_uniques_all_unique() {
        let collection = vec![1, 2, 3, 4, 5];
        let result = find_uniques(&collection);
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_find_uniques_with_struct() {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
                name: "Alice".to_string(),
                age: 25,
            },
        ];

        let result = find_uniques(&people);
        assert_eq!(
            result,
            vec![Person {
                name: "Bob".to_string(),
                age: 30,
            }]
        );
    }
}
