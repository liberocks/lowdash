/// Concatenates nested slices into one vector, preserving outer and inner order.
///
/// **Time Complexity:**  
/// O(n), where `n` is the total number of inner elements.
///
/// # Arguments
///
/// * `collection` - Nested slices to concatenate.
///
/// # Type Parameters
///
/// * `T` - Item type.
/// * `Slice` - Nested slice type.
///
/// # Returns
///
/// * `Vec<T>` - The flattened items.
///
/// # Examples
///
/// ```rust
/// use lowdash::flatten;
///
/// let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
/// let flat = flatten(&nested);
/// assert_eq!(flat, vec![1, 2, 3, 4, 5]);
/// ```
///
/// ```rust
/// use lowdash::flatten;
///
/// #[derive(Debug, PartialEq, Clone)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people_groups = vec![
///     vec![
///         Person { name: "Alice".to_string(), age: 25 },
///         Person { name: "Bob".to_string(), age: 30 },
///     ],
///     vec![
///         Person { name: "Carol".to_string(), age: 35 },
///         Person { name: "Dave".to_string(), age: 40 },
///     ],
/// ];
///
/// let flat_people = flatten(&people_groups);
/// assert_eq!(
///     flat_people,
///     vec![
///         Person { name: "Alice".to_string(), age: 25 },
///         Person { name: "Bob".to_string(), age: 30 },
///         Person { name: "Carol".to_string(), age: 35 },
///         Person { name: "Dave".to_string(), age: 40 },
///     ]
/// );
/// ```
#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(not(verus_only))]
#[cfg(not(verus_only))]
fn flatten_slices<T: Clone>(collection: &[&[T]]) -> Vec<T> {
    let mut outer_index = 0usize;
    let mut result: Vec<T> = Vec::new();
    while outer_index < collection.len() {
        let current = collection[outer_index];
        let mut inner_index = 0usize;
        while inner_index < current.len() {
            result.push(current[inner_index].clone());
            inner_index += 1;
        }
        outer_index += 1;
    }
    result
}

#[cfg(verus_only)]
verus! {
fn flatten_slices<T: Clone>(collection: &[&[T]]) -> Vec<T> {
    let mut outer_index = 0usize;
    let mut result: Vec<T> = Vec::new();
    while outer_index < collection.len()
        invariant
            outer_index <= collection.len(),
        decreases (collection.len()) - outer_index,
    {
        let current = collection[outer_index];
        let mut inner_index = 0usize;
        while inner_index < current.len()
            invariant
                inner_index <= current.len(),
            decreases (current.len()) - inner_index,
        {
            result.push(current[inner_index].clone());
            inner_index += 1;
        }
        outer_index += 1;
    }
    result
}
}
#[cfg(not(verus_only))]
pub fn flatten<T, Slice>(collection: &[Slice]) -> Vec<T>
where
    Slice: AsRef<[T]>,
    T: Clone,
{
    let slices: Vec<&[T]> = collection.iter().map(|slice| slice.as_ref()).collect();
    flatten_slices(&slices)
}

#[cfg(verus_only)]
pub fn flatten<T: Clone>(collection: &[&[T]]) -> Vec<T> {
    flatten_slices(collection)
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
    fn test_flatten_integers() {
        let nested = vec![vec![1, 2], vec![3, 4], vec![5]];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_flatten_strings() {
        let nested = vec![
            vec!["apple".to_string(), "banana".to_string()],
            vec!["cherry".to_string()],
            vec!["date".to_string(), "elderberry".to_string()],
        ];
        let flat = flatten(&nested);
        assert_eq!(
            flat,
            vec![
                "apple".to_string(),
                "banana".to_string(),
                "cherry".to_string(),
                "date".to_string(),
                "elderberry".to_string()
            ]
        );
    }

    #[test]
    fn test_flatten_with_structs() {
        let people_groups = vec![
            vec![
                Person {
                    name: "Alice".to_string(),
                    age: 25,
                },
                Person {
                    name: "Bob".to_string(),
                    age: 30,
                },
            ],
            vec![
                Person {
                    name: "Carol".to_string(),
                    age: 35,
                },
                Person {
                    name: "Dave".to_string(),
                    age: 40,
                },
            ],
        ];

        let flat_people = flatten(&people_groups);
        assert_eq!(
            flat_people,
            vec![
                Person {
                    name: "Alice".to_string(),
                    age: 25
                },
                Person {
                    name: "Bob".to_string(),
                    age: 30
                },
                Person {
                    name: "Carol".to_string(),
                    age: 35
                },
                Person {
                    name: "Dave".to_string(),
                    age: 40
                },
            ]
        );
    }

    #[test]
    fn test_flatten_with_empty_inner_slices() {
        let nested: Vec<Vec<i32>> = vec![vec![1, 2], vec![], vec![3], vec![]];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![1, 2, 3]);
    }

    #[test]
    fn test_flatten_with_all_empty_slices() {
        let nested: Vec<Vec<i32>> = vec![vec![], vec![], vec![]];
        let flat = flatten(&nested);
        assert_eq!(flat, Vec::<i32>::new());
    }

    #[test]
    fn test_flatten_with_single_inner_slice() {
        let nested = vec![vec![1, 2, 3, 4, 5]];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_flatten_with_multiple_empty_and_non_empty_slices() {
        let nested = vec![
            vec![],
            vec![1],
            vec![],
            vec![2, 3],
            vec![],
            vec![4, 5, 6],
            vec![],
        ];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn test_flatten_with_nested_empty_vectors() {
        let nested: Vec<Vec<i32>> = vec![vec![]];
        let flat = flatten(&nested);
        assert_eq!(flat, Vec::<i32>::new());
    }

    #[test]
    fn test_flatten_with_optionals() {
        let nested = vec![vec![Some(1), None], vec![Some(2), Some(3)], vec![None]];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![Some(1), None, Some(2), Some(3), None]);
    }

    #[test]
    fn test_flatten_with_floats() {
        let nested = vec![vec![1.1, 2.2], vec![3.3], vec![4.4, 5.5]];
        let flat = flatten(&nested);
        assert_eq!(flat, vec![1.1, 2.2, 3.3, 4.4, 5.5]);
    }
}
