/// Returns each value that appears more than once, once per value.
/// Results follow the order of the second occurrence of each duplicate.
///
/// # Arguments
/// * `collection` - Items to inspect.
///
/// # Returns
/// * `Vec<T>` - One copy of each duplicate.
///
/// # Examples
/// ```rust
/// use lowdash::find_duplicates;
/// let numbers = vec![1, 2, 2, 3, 3, 4];
/// let result = find_duplicates(&numbers);
/// assert_eq!(result, vec![2, 3]);
/// ```
///
/// ```rust
/// use lowdash::find_duplicates;
/// let words = vec!["apple", "banana", "apple", "cherry", "banana"];
/// let result = find_duplicates(&words);
/// assert_eq!(result, vec!["apple", "banana"]);
/// ```
///
/// ```rust
/// use lowdash::find_duplicates;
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
/// let result = find_duplicates(&people);
/// assert_eq!(result, vec![Person { name: "Alice".to_string(), age: 25 }]);
/// ```
#[cfg(not(verus_only))]
pub fn find_duplicates<T>(collection: &[T]) -> Vec<T>
where
    T: Clone + Eq + std::hash::Hash,
{
    use std::collections::hash_map::Entry;
    use std::collections::HashMap;

    let capacity = collection.len().min(128);
    let mut seen: HashMap<&T, bool> = HashMap::with_capacity(capacity);
    let mut result = Vec::with_capacity(capacity);

    for item in collection {
        match seen.entry(item) {
            Entry::Occupied(mut e) => {
                if !*e.get() {
                    result.push(item.clone());
                    e.insert(true);
                }
            }
            Entry::Vacant(e) => {
                e.insert(false);
            }
        }
    }

    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn find_duplicates<T>(collection: &[T]) -> (result: Vec<T>)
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
            let mut previous = 0usize;
            let mut found_previous = false;
            while previous < index
                invariant
                    previous <= index,
                    index < collection.len(),
                decreases index - previous
            {
                if collection[previous] == collection[index] {
                    found_previous = true;
                }
                previous += 1;
            }

            if found_previous && !result.contains(&collection[index]) {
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
    fn test_find_duplicates_numbers() {
        let collection = vec![1, 2, 2, 3, 3, 4];
        let result = find_duplicates(&collection);
        assert_eq!(result, vec![2, 3]);
    }

    #[test]
    fn test_find_duplicates_strings() {
        let collection = vec!["apple", "banana", "apple", "cherry", "banana"];
        let result = find_duplicates(&collection);
        assert_eq!(result, vec!["apple", "banana"]);
    }

    #[test]
    fn test_find_duplicates_empty() {
        let collection: Vec<i32> = vec![];
        let result = find_duplicates(&collection);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_duplicates_no_duplicates() {
        let collection = vec![1, 2, 3, 4, 5];
        let result = find_duplicates(&collection);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_find_duplicates_all_duplicates() {
        let collection = vec![1, 1, 2, 2, 3, 3];
        let result = find_duplicates(&collection);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_find_duplicates_multiple_occurrences() {
        let collection = vec![1, 1, 1, 2, 2, 2];
        let result = find_duplicates(&collection);
        assert_eq!(result, vec![1, 2]);
    }

    #[test]
    fn test_find_duplicates_with_struct() {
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
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
        ];

        let result = find_duplicates(&people);
        assert_eq!(
            result,
            vec![
                Person {
                    name: "Alice".to_string(),
                    age: 25,
                },
                Person {
                    name: "Bob".to_string(),
                    age: 30,
                },
            ]
        );
    }
}
