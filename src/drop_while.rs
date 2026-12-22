/// Drops the matching prefix while `predicate` returns `true`.
///
/// **Time Complexity:** O(n), where `n` is the number of checked items.
///
/// # Arguments
///
/// * `collection` - Items to scan.
/// * `predicate` - Function deciding whether to drop an item.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `F` - Predicate type.
///
/// # Returns
///
/// * `Vec<T>` - The remaining suffix.
///
/// # Examples
///
/// ```rust
/// use lowdash::drop_while;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// let result = drop_while(&numbers, |&x| x < 3);
/// assert_eq!(result, vec![3, 4, 5]);
/// ```
///
/// ```rust
/// use lowdash::drop_while;
///
/// let letters = vec!['a', 'b', 'c', 'd'];
/// let result = drop_while(&letters, |&c| c < 'c');
/// assert_eq!(result, vec!['c', 'd']);
/// ```
#[cfg(not(verus_only))]
pub fn drop_while<T, F>(collection: &[T], predicate: F) -> Vec<T>
where
    T: Clone,
    F: Fn(&T) -> bool,
{
    let mut i = 0;
    while i < collection.len() && predicate(&collection[i]) {
        i += 1;
    }
    collection[i..].to_vec()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn drop_while<T: Clone, F>(collection: &[T], predicate: F) -> (result: Vec<T>)
    where
        F: Fn(&T) -> bool,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(predicate, (&collection[i],)),
        ensures result.len() <= collection.len(),
    {
        let mut start = 0usize;

        while start < collection.len()
            invariant
                start <= collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(predicate, (&collection[i],)),
            decreases collection.len() - start
        {
            if predicate(&collection[start]) {
                start += 1;
            } else {
                break;
            }
        }

        let mut index = start;
        let mut result: Vec<T> = Vec::new();

        while index < collection.len()
            invariant
                start <= index <= collection.len(),
                result.len() == index - start,
            decreases collection.len() - index
        {
            result.push(collection[index].clone());
            index += 1;
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drop_while_basic() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = drop_while(&numbers, |&x| x < 3);
        assert_eq!(result, vec![3, 4, 5]);
    }

    #[test]
    fn test_drop_while_all_true() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = drop_while(&numbers, |_| true);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_drop_while_all_false() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = drop_while(&numbers, |_| false);
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_drop_while_empty_collection() {
        let empty: Vec<i32> = vec![];
        let result = drop_while(&empty, |_| true);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_drop_while_with_structs() {
        #[derive(Clone, Debug, PartialEq)]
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
                name: "Charlie".to_string(),
                age: 35,
            },
        ];

        let result = drop_while(&people, |person| person.age < 30);
        let expected = vec![
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
            Person {
                name: "Charlie".to_string(),
                age: 35,
            },
        ];
        assert_eq!(result, expected);
    }

    #[test]
    fn test_drop_while_with_strings() {
        let words = vec!["apple", "banana", "cherry", "date"];
        let result = drop_while(&words, |word| word.len() < 6);
        assert_eq!(result, vec!["banana", "cherry", "date"]);
    }

    #[test]
    fn test_drop_while_no_elements_dropped() {
        let numbers = vec![1, 2, 3];
        let result = drop_while(&numbers, |&x| x > 3);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_drop_while_all_elements_dropped() {
        let numbers = vec![1, 2, 3];
        let result = drop_while(&numbers, |&x| x < 5);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_drop_while_with_chars() {
        let chars = vec!['a', 'b', 'c', 'd', 'e'];
        let result = drop_while(&chars, |&c| c < 'c');
        assert_eq!(result, vec!['c', 'd', 'e']);
    }
}
