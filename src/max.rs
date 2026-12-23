#![allow(clippy::eq_op)]

/// Returns the maximum item, or `None` for an empty collection.
/// Float comparisons treat `NaN` as incomparable; an all-`NaN` input returns a `NaN`.
///
/// # Arguments
/// * `collection` - Items to compare.
///
/// # Returns
/// * `Option<T>` - The maximum item, if any.
///
/// # Examples
/// ```rust
/// use lowdash::max;
/// let numbers = vec![5, 3, 8, 1, 4];
/// let result = max(&numbers);
/// assert_eq!(result, Some(8));
/// ```
///
/// ```rust
/// use lowdash::max;
/// let strings = vec!["apple", "banana", "cherry"];
/// let result = max(&strings);
/// assert_eq!(result, Some("cherry"));
/// ```
///
/// ```rust
/// use lowdash::max;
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
///     Person { name: "Cia".to_string(), age: 20 },
/// ];
///
/// let result = max(&people);
/// assert_eq!(
///     result,
///     Some(Person { name: "Cia".to_string(), age: 20 })
/// );
/// ```
///
/// ```rust
/// use lowdash::max;
/// let collection = vec![3.14, 2.71, -1.0, 0.0];
/// let result = max(&collection);
/// assert_eq!(result, Some(3.14));
/// ```
#[cfg(not(verus_only))]
pub fn max<T>(collection: &[T]) -> Option<T>
where
    T: PartialOrd + Clone + 'static,
{
    if collection.is_empty() {
        return None;
    }

    let mut max_idx = 0;
    for i in 1..collection.len() {
        if collection[i] > collection[max_idx] || collection[max_idx] != collection[max_idx] {
            max_idx = i;
        }
    }
    Some(collection[max_idx].clone())
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn max<T>(collection: &[T]) -> (result: Option<T>)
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

        let mut max_index = 0usize;
        let mut index = 1usize;
        while index < length
            invariant
                index <= length,
                max_index < index,
                length == collection.len(),
            decreases length - index
        {
            if collection[index] > collection[max_index]
                || collection[max_index] != collection[max_index]
            {
                max_index = index;
            }
            index += 1;
        }
        Some(collection[max_index].clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_max_numbers() {
        let collection = vec![5, 3, 8, 1, 4];
        let result = max(&collection);
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_max_strings() {
        let collection = vec!["apple", "banana", "cherry"];
        let result = max(&collection);
        assert_eq!(result, Some("cherry"));
    }

    #[test]
    fn test_max_empty_collection() {
        let collection: Vec<i32> = vec![];
        let result = max(&collection);
        assert_eq!(result, None); // No maximum in an empty collection
    }

    #[test]
    fn test_max_single_element() {
        let collection = vec![42];
        let result = max(&collection);
        assert_eq!(result, Some(42));
    }

    #[test]
    fn test_max_with_struct() {
        #[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
        struct Person {
            age: u32,
            name: String,
        }

        let people = vec![
            Person {
                age: 25,
                name: "Alice".to_string(),
            },
            Person {
                age: 30,
                name: "Bob".to_string(),
            },
            Person {
                age: 20,
                name: "Cia".to_string(),
            },
        ];

        let result = max(&people);
        assert_eq!(
            result,
            Some(Person {
                age: 30,
                name: "Bob".to_string()
            })
        );
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_max_with_floating_points() {
        let collection = vec![3.14, 2.71, -1.0, 0.0];
        let result = max(&collection);
        assert_eq!(result, Some(3.14));
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_max_with_f32() {
        let collection = vec![3.14f32, 2.71, -1.0, 0.0];
        let result = max(&collection);
        assert_eq!(result, Some(3.14f32));
    }

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_max_with_f64() {
        let collection = vec![3.14f64, 2.71, -1.0, 0.0];
        let result = max(&collection);
        assert_eq!(result, Some(3.14f64));
    }

    #[test]
    fn test_max_with_characters() {
        let collection = vec!['z', 'a', 'm', 'b'];
        let result = max(&collection);
        assert_eq!(result, Some('z'));
    }

    #[test]
    fn test_max_collection_with_nan() {
        let collection = vec![f64::NAN, 2.0, 3.0];
        let result = max(&collection);
        // Since NaN comparisons are always false, the maximum should be 3.0
        assert_eq!(result, Some(3.0));
    }

    #[test]
    fn test_max_all_nan() {
        let collection = vec![f64::NAN, f64::NAN];
        let result = max(&collection);
        assert!(result.unwrap().is_nan());
    }
}
