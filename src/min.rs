#![allow(clippy::eq_op)]

/// Returns the minimum item, or `None` for an empty collection.
/// Float comparisons treat `NaN` as incomparable; an all-`NaN` input returns a `NaN`.
///
/// # Arguments
/// * `collection` - Items to compare.
///
/// # Returns
/// * `Option<T>` - The minimum item, if any.
///
/// # Examples
/// ```rust
/// use lowdash::min;
/// let numbers = vec![5, 3, 8, 1, 4];
/// let result = min(&numbers);
/// assert_eq!(result, Some(1));
/// ```
///
/// ```rust
/// use lowdash::min;
/// let strings = vec!["apple", "banana", "cherry"];
/// let result = min(&strings);
/// assert_eq!(result, Some("apple"));
/// ```
///
/// ```rust
/// use lowdash::min;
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
///     Person { name: "Carol".to_string(), age: 20 },
/// ];
///
/// let result = min(&people);
/// assert_eq!(
///     result,
///     Some(Person { name: "Alice".to_string(), age: 25 })
/// );
/// ```
///
/// ```rust
/// use lowdash::min;
/// let collection = vec![3.14, 2.71, -1.0, 0.0];
/// let result = min(&collection);
/// assert_eq!(result, Some(-1.0));
/// ```
#[cfg(not(verus_only))]
pub fn min<T>(collection: &[T]) -> Option<T>
where
    T: PartialOrd + Clone + 'static,
{
    if collection.is_empty() {
        return None;
    }

    let mut min_idx = 0;
    for i in 1..collection.len() {
        if collection[i] < collection[min_idx] || collection[min_idx] != collection[min_idx] {
            min_idx = i;
        }
    }
    Some(collection[min_idx].clone())
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn min<T>(collection: &[T]) -> (result: Option<T>)
    where
        T: PartialOrd + Clone + 'static,
        ensures
            match result {
                Some(_) => collection.len() > 0,
                None => collection.len() == 0,
            },
    {
        let length = collection.len();
        if length == 0 {
            return None;
        }

        let mut min_index = 0usize;
        let mut index = 1usize;
        while index < length
            invariant
                index <= length,
                min_index < index,
                length == collection.len(),
            decreases length - index
        {
            if collection[index] < collection[min_index]
                || collection[min_index] != collection[min_index]
            {
                min_index = index;
            }
            index += 1;
        }
        Some(collection[min_index].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_min_numbers() {
        let collection = vec![5, 3, 8, 1, 4];
        let result = min(&collection);
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_min_strings() {
        let collection = vec!["apple", "banana", "cherry"];
        let result = min(&collection);
        assert_eq!(result, Some("apple"));
    }

    #[test]
    fn test_min_empty_collection() {
        let collection: Vec<i32> = vec![];
        let result = min(&collection);
        assert_eq!(result, None); // No minimum in an empty collection
    }

    #[test]
    fn test_min_single_element() {
        let collection = vec![42];
        let result = min(&collection);
        assert_eq!(result, Some(42));
    }

    #[test]
    fn test_min_with_struct() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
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
                age: 20,
            },
        ];

        let result = min(&people);
        assert_eq!(
            result,
            Some(Person {
                name: "Alice".to_string(),
                age: 25
            })
        );
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_min_with_floating_points() {
        let collection = vec![3.14, 2.71, -1.0, 0.0];
        let result = min(&collection);
        assert_eq!(result, Some(-1.0));
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_min_with_f32() {
        let collection = vec![3.14f32, 2.71, -1.0, 0.0];
        let result = min(&collection);
        assert_eq!(result, Some(-1.0f32));
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_min_with_f64() {
        let collection = vec![3.14f64, 2.71, -1.0, 0.0];
        let result = min(&collection);
        assert_eq!(result, Some(-1.0f64));
    }

    #[test]
    fn test_min_with_characters() {
        let collection = vec!['z', 'a', 'm', 'b'];
        let result = min(&collection);
        assert_eq!(result, Some('a'));
    }

    #[test]
    fn test_min_collection_with_nan() {
        let collection = vec![f64::NAN, 2.0, 3.0];
        let result = min(&collection);
        // Since NaN comparisons are always false, the minimum should be 2.0
        assert_eq!(result, Some(2.0));
    }

    #[test]
    fn test_min_all_nan() {
        let collection = vec![f64::NAN, f64::NAN];
        let result = min(&collection);
        assert!(result.unwrap().is_nan());
    }
}
