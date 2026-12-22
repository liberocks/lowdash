/// Returns up to `length` items starting at `offset`.
/// Negative offsets count from the end; the result is clamped to the collection.
///
/// **Time Complexity:** O(n), where `n` is the result length.
///
/// # Arguments
///
/// * `collection` - Items to slice.
/// * `offset` - Start offset, possibly negative.
/// * `length` - Maximum result length.
///
/// # Type Parameters
///
/// * `T` - Item type.
///
/// # Returns
///
/// * `Vec<T>` - The selected items.
///
/// # Examples
///
/// ```rust
/// use lowdash::subset;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// let result = subset(&numbers, 1, 3);
/// assert_eq!(result, vec![2, 3, 4]);
/// ```
#[cfg(not(verus_only))]
pub fn subset<T>(collection: &[T], offset: isize, length: usize) -> Vec<T>
where
    T: Clone,
{
    let start = if offset < 0 {
        let distance = (-(offset + 1)) as usize + 1;
        if distance > collection.len() {
            0
        } else {
            collection.len() - distance
        }
    } else {
        let positive_offset = offset as usize;
        if positive_offset > collection.len() {
            collection.len()
        } else {
            positive_offset
        }
    };
    let end = if length > collection.len() - start {
        collection.len()
    } else {
        start + length
    };

    collection[start..end].to_vec()
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn subset<T>(collection: &[T], offset: isize, length: usize) -> (result: Vec<T>)
    where
        T: Clone,
        ensures
            result.len() <= collection.len(),
    {
        let start = if offset < 0 {
            let distance = (-(offset + 1)) as usize + 1;
            if distance > collection.len() {
                0
            } else {
                collection.len() - distance
            }
        } else {
            let positive_offset = offset as usize;
            if positive_offset > collection.len() {
                collection.len()
            } else {
                positive_offset
            }
        };
        assert(start <= collection.len());

        let end = if length > collection.len() - start {
            collection.len()
        } else {
            start + length
        };
        assert(start <= end && end <= collection.len());

        let mut index = start;
        let mut result: Vec<T> = Vec::new();
        while index < end
            invariant
                start <= index,
                index <= end,
                end <= collection.len(),
                result.len() == index - start,
            decreases end - index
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
    fn test_subset_positive_offset_within_bounds() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = subset(&numbers, 1, 3);
        assert_eq!(result, vec![2, 3, 4]);
    }

    #[test]
    fn test_subset_positive_offset_exceeds_bounds() {
        let numbers = vec![1, 2, 3];
        let result = subset(&numbers, 5, 2);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_subset_negative_offset_within_bounds() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = subset(&numbers, -3, 2);
        assert_eq!(result, vec![3, 4]);
    }

    #[test]
    fn test_subset_negative_offset_exceeds_bounds() {
        let numbers = vec![1, 2, 3];
        let result = subset(&numbers, -5, 2);
        assert_eq!(result, vec![1, 2]);
    }

    #[test]
    fn test_subset_length_exceeds_bounds() {
        let numbers = vec![1, 2, 3, 4];
        let result = subset(&numbers, 2, 5);
        assert_eq!(result, vec![3, 4]);
    }

    #[test]
    fn test_subset_zero_length() {
        let numbers = vec![1, 2, 3];
        let result = subset(&numbers, 1, 0);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_subset_empty_collection() {
        let empty: Vec<i32> = vec![];
        let result = subset(&empty, 0, 3);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_subset_with_structs() {
        #[derive(Debug, PartialEq, Clone)]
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
                age: 35,
            },
            Person {
                name: "Dave".to_string(),
                age: 40,
            },
        ];

        let result = subset(&people, 1, 2);
        assert_eq!(
            result,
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
    }

    #[test]
    fn test_subset_with_floats() {
        let float_collection = vec![1.1, 2.2, 3.3, 4.4, 5.5];
        let result = subset(&float_collection, -3, 2);
        assert_eq!(result, vec![3.3, 4.4]);
    }

    #[test]
    fn test_subset_with_characters() {
        let chars = vec!['a', 'b', 'c', 'd', 'e'];
        let result = subset(&chars, 2, 2);
        assert_eq!(result, vec!['c', 'd']);
    }

    #[test]
    fn test_subset_entire_collection() {
        let numbers = vec![1, 2, 3];
        let result = subset(&numbers, 0, 3);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_subset_full_negative_offset() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = subset(&numbers, -5, 5);
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_subset_partial_negative_offset() {
        let numbers = vec![1, 2, 3, 4, 5];
        let result = subset(&numbers, -2, 2);
        assert_eq!(result, vec![4, 5]);
    }
}
