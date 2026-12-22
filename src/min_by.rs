/// Returns the item selected as minimum by `comparison`, or `None` if empty.
///
/// # Arguments
/// * `collection` - Items to compare.
/// * `comparison` - Returns `true` when the first item is less.
///
/// # Returns
/// * `Option<T>` - The selected minimum, if any.
///
/// # Examples
/// ```rust
/// use lowdash::min_by;
///
/// let numbers = vec![5, 3, 8, 1, 4];
/// let min = min_by(&numbers, |a, b| a < b);
/// assert_eq!(min, Some(1));
///
/// let strings = vec!["apple", "banana", "cherry"];
/// let min = min_by(&strings, |a, b| a.len() < b.len());
/// assert_eq!(min, Some("apple"));
///
/// let empty: Vec<i32> = vec![];
/// let min = min_by(&empty, |a, b| a < b);
/// assert_eq!(min, None);
/// ```
#[cfg(not(verus_only))]
pub fn min_by<T, F>(collection: &[T], comparison: F) -> Option<T>
where
    T: Clone,
    F: Fn(&T, &T) -> bool,
{
    if collection.is_empty() {
        return None;
    }

    let mut min = collection[0].clone();

    for item in &collection[1..] {
        if comparison(item, &min) {
            min = item.clone();
        }
    }

    Some(min)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn min_by<T, F>(collection: &[T], comparison: F) -> (result: Option<T>)
    where
        T: Clone,
        F: Fn(&T, &T) -> bool,
        requires
            forall|i: int, j: int|
                0 <= i < collection.len() && 0 <= j < collection.len()
                    ==> call_requires(comparison, (&collection[i], &collection[j])),
        ensures
            match result {
                Some(_) => collection.len() > 0,
                None => true,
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
                forall|i: int, j: int|
                    0 <= i < collection.len() && 0 <= j < collection.len()
                        ==> call_requires(comparison, (&collection[i], &collection[j])),
            decreases length - index
        {
            if comparison(&collection[index], &collection[min_index]) {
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
    fn test_min_by_integers() {
        let numbers = vec![5, 3, 8, 1, 4];
        let min = min_by(&numbers, |a, b| a < b);
        assert_eq!(min, Some(1));
    }

    #[test]
    fn test_min_by_strings() {
        let strings = vec!["apple", "banana", "cherry"];
        let min = min_by(&strings, |a, b| a.len() < b.len());
        assert_eq!(min, Some("apple"));
    }

    #[test]
    fn test_min_by_empty_collection() {
        let empty: Vec<i32> = vec![];
        let min = min_by(&empty, |a, b| a < b);
        assert_eq!(min, None);
    }

    #[test]
    fn test_min_by_single_element() {
        let single = vec![42];
        let min = min_by(&single, |a, b| a < b);
        assert_eq!(min, Some(42));
    }

    #[test]
    fn test_min_by_custom_struct() {
        #[derive(Debug, Clone, PartialEq)]
        struct Person {
            name: String,
            age: u32,
        }

        let people = vec![
            Person {
                name: "Alice".to_string(),
                age: 30,
            },
            Person {
                name: "Bob".to_string(),
                age: 25,
            },
            Person {
                name: "Carol".to_string(),
                age: 35,
            },
        ];

        let min = min_by(&people, |a, b| a.age < b.age);
        assert_eq!(
            min,
            Some(Person {
                name: "Bob".to_string(),
                age: 25
            })
        );
    }

    #[test]
    fn test_min_by_floats() {
        let float_collection = vec![3.5, 2.2, 4.8, 1.1, 3.3];
        let min = min_by(&float_collection, |a, b| a < b);
        assert_eq!(min, Some(1.1));
    }

    #[test]
    fn test_min_by_custom_comparison() {
        let numbers = vec![10, 20, 30, 40];
        // Define a comparison that prefers larger numbers
        let min = min_by(&numbers, |a, b| a > b);
        assert_eq!(min, Some(40));
    }
}
