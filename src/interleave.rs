/// Interleaves collections round-robin, skipping exhausted collections.
///
/// **Time Complexity:**  
/// O(n), where `n` is the total number of elements.
///
/// # Arguments
///
/// * `collections` - Collections to interleave.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `Slice` - Nested collection type.
///
/// # Returns
///
/// * `Vec<T>` - The interleaved items.
///
/// # Examples
///
/// ```rust
/// use lowdash::interleave;
///
/// let a = vec![1, 2, 3];
/// let b = vec![4, 5, 6, 7];
/// let c = vec![8, 9];
///
/// let result = interleave(&[&a[..], &b[..], &c[..]]);
/// assert_eq!(result, vec![1, 4, 8, 2, 5, 9, 3, 6, 7]);
/// ```
///
/// ```rust
/// use lowdash::interleave;
///
/// #[derive(Debug, PartialEq, Clone)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let group1 = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
/// ];
///
/// let group2 = vec![
///     Person { name: "Carol".to_string(), age: 35 },
/// ];
///
/// let group3 = vec![
///     Person { name: "Dave".to_string(), age: 40 },
///     Person { name: "Eve".to_string(), age: 45 },
///     Person { name: "Frank".to_string(), age: 50 },
/// ];
///
/// let interleaved = interleave(&[&group1[..], &group2[..], &group3[..]]);
/// assert_eq!(
///     interleaved,
///     vec![
///         Person { name: "Alice".to_string(), age: 25 },
///         Person { name: "Carol".to_string(), age: 35 },
///         Person { name: "Dave".to_string(), age: 40 },
///         Person { name: "Bob".to_string(), age: 30 },
///         Person { name: "Eve".to_string(), age: 45 },
///         Person { name: "Frank".to_string(), age: 50 },
///     ]
/// );
/// ```
#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(not(verus_only))]
#[cfg(not(verus_only))]
fn interleave_slices<T: Clone>(collections: &[&[T]]) -> Vec<T> {
    let mut max_size = 0usize;
    let mut collection_index = 0usize;
    while collection_index < collections.len() {
        let size = collections[collection_index].len();
        if size > max_size {
            max_size = size;
        }
        collection_index += 1;
    }

    let mut round = 0usize;
    let mut result: Vec<T> = Vec::new();
    while round < max_size {
        let mut item_collection_index = 0usize;
        while item_collection_index < collections.len() {
            let current = collections[item_collection_index];
            if round < current.len() {
                result.push(current[round].clone());
            }
            item_collection_index += 1;
        }
        round += 1;
    }
    result
}

#[cfg(verus_only)]
verus! {
fn interleave_slices<T: Clone>(collections: &[&[T]]) -> Vec<T> {
    let mut max_size = 0usize;
    let mut collection_index = 0usize;
    while collection_index < collections.len()
        invariant
            collection_index <= collections.len(),
        decreases (collections.len()) - collection_index,
    {
        let size = collections[collection_index].len();
        if size > max_size {
            max_size = size;
        }
        collection_index += 1;
    }

    let mut round = 0usize;
    let mut result: Vec<T> = Vec::new();
    while round < max_size
        invariant
            round <= max_size,
        decreases (max_size) - round,
    {
        let mut item_collection_index = 0usize;
        while item_collection_index < collections.len()
            invariant
                item_collection_index <= collections.len() && round < max_size,
            decreases collections.len() - item_collection_index,
        {
            let current = collections[item_collection_index];
            if round < current.len() {
                result.push(current[round].clone());
            }
            item_collection_index += 1;
        }
        round += 1;
    }
    result
}
}
#[cfg(not(verus_only))]
pub fn interleave<T, Slice>(collections: &[Slice]) -> Vec<T>
where
    Slice: AsRef<[T]>,
    T: Clone,
{
    let slices: Vec<&[T]> = collections
        .iter()
        .map(|collection| collection.as_ref())
        .collect();
    interleave_slices(&slices)
}

#[cfg(verus_only)]
pub fn interleave<T: Clone>(collections: &[&[T]]) -> Vec<T> {
    interleave_slices(collections)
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
    fn test_interleave_integers() {
        let a = [1, 2, 3];
        let b = [4, 5, 6, 7];
        let c = [8, 9];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec![1, 4, 8, 2, 5, 9, 3, 6, 7]);
    }

    #[test]
    fn test_interleave_strings() {
        let a = ["a".to_string(), "b".to_string()];
        let b = ["c".to_string()];
        let c = ["d".to_string(), "e".to_string(), "f".to_string()];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec!["a", "c", "d", "b", "e", "f"]);
    }

    #[test]
    fn test_interleave_with_structs() {
        let group1 = [
            Person {
                name: "Alice".to_string(),
                age: 25,
            },
            Person {
                name: "Bob".to_string(),
                age: 30,
            },
        ];

        let group2 = [Person {
            name: "Carol".to_string(),
            age: 35,
        }];

        let group3 = [
            Person {
                name: "Dave".to_string(),
                age: 40,
            },
            Person {
                name: "Eve".to_string(),
                age: 45,
            },
            Person {
                name: "Frank".to_string(),
                age: 50,
            },
        ];

        let interleaved = interleave(&[&group1[..], &group2[..], &group3[..]]);
        assert_eq!(
            interleaved,
            vec![
                Person {
                    name: "Alice".to_string(),
                    age: 25
                },
                Person {
                    name: "Carol".to_string(),
                    age: 35
                },
                Person {
                    name: "Dave".to_string(),
                    age: 40
                },
                Person {
                    name: "Bob".to_string(),
                    age: 30
                },
                Person {
                    name: "Eve".to_string(),
                    age: 45
                },
                Person {
                    name: "Frank".to_string(),
                    age: 50
                },
            ]
        );
    }

    #[test]
    fn test_interleave_with_empty_collections() {
        let a: Vec<i32> = vec![];
        let b = [1, 2, 3];
        let c: Vec<i32> = vec![];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec![1, 2, 3]);
    }

    #[test]
    fn test_interleave_all_empty() {
        let a: Vec<i32> = vec![];
        let b: Vec<i32> = vec![];
        let c: Vec<i32> = vec![];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, Vec::<i32>::new());
    }

    #[test]
    fn test_interleave_single_collection() {
        let a = [1, 2, 3, 4, 5];

        let result = interleave(&[&a[..]]);
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_interleave_multiple_collections_same_length() {
        let a = [1, 2];
        let b = [3, 4];
        let c = [5, 6];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec![1, 3, 5, 2, 4, 6]);
    }

    #[test]
    fn test_interleave_with_optionals() {
        let a = [Some(1), Some(2)];
        let b = [None, Some(3), None];
        let c = [Some(4)];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec![Some(1), None, Some(4), Some(2), Some(3), None]);
    }

    #[test]
    fn test_interleave_with_floats() {
        let a = [1.1, 2.2];
        let b = [3.3, 4.4, 5.5];
        let c = [6.6];

        let result = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(result, vec![1.1, 3.3, 6.6, 2.2, 4.4, 5.5]);
    }

    #[test]
    fn test_interleave_with_nan_floats() {
        let a = [f64::NAN, 2.2];
        let b = [f64::INFINITY, f64::NAN];
        let c = [1.1];

        let interleaved = interleave(&[&a[..], &b[..], &c[..]]);
        assert_eq!(interleaved.len(), 5);
        assert!(interleaved[0].is_nan());
        assert!(interleaved[1].is_infinite());
        assert!((interleaved[2] - 1.1).abs() < f64::EPSILON);
        assert!((interleaved[3] - 2.2).abs() < f64::EPSILON);
        assert!(interleaved[4].is_nan());
    }
}
