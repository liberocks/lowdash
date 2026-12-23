/// Returns the item selected as maximum by `comparison`, or `None` if empty.
///
/// # Arguments
///
/// * `collection` - Items to compare.
/// * `comparison` - Returns `true` when the first item is greater.
///
/// # Returns
///
/// * `Option<T>` - The selected maximum, if any.
///
/// # Examples
/// ```rust
/// use lowdash::max_by;
///
/// #[derive(Debug, PartialEq, Eq, Clone)]
/// struct Person {
///     age: u32,
///     name: String,
/// }
///
/// let people = vec![
///     Person { age: 25, name: "Alice".to_string() },
///     Person { age: 30, name: "Bob".to_string() },
///     Person { age: 20, name: "Carol".to_string() },
/// ];
///
/// let result = max_by(&people, |a, b| a.age > b.age);
/// assert_eq!(
///     result,
///     Some(Person { age: 30, name: "Bob".to_string() })
/// );
/// ```
#[cfg(not(verus_only))]
pub fn max_by<T, F>(collection: &[T], comparison: F) -> Option<T>
where
    T: Clone,
    F: Fn(&T, &T) -> bool,
{
    if collection.is_empty() {
        return None;
    }

    if collection.len() == 1 {
        return Some(collection[0].clone());
    }

    let mut max = collection[0].clone();

    for item in &collection[1..] {
        if comparison(item, &max) {
            max = item.clone();
        }
    }

    Some(max)
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn max_by<T, F>(collection: &[T], comparison: F) -> (result: Option<T>)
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

        let mut max_index = 0usize;
        let mut index = 1usize;
        while index < length
            invariant
                index <= length,
                max_index < index,
                length == collection.len(),
                forall|i: int, j: int|
                    0 <= i < collection.len() && 0 <= j < collection.len()
                        ==> call_requires(comparison, (&collection[i], &collection[j])),
            decreases length - index
        {
            if comparison(&collection[index], &collection[max_index]) {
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
    fn test_max_by_age() {
        #[derive(Debug, PartialEq, Eq, Clone)]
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
                name: "Carol".to_string(),
            },
        ];

        let result = max_by(&people, |a, b| a.age > b.age);
        assert_eq!(
            result,
            Some(Person {
                age: 30,
                name: "Bob".to_string()
            })
        );
    }

    #[test]
    fn test_max_by_name() {
        #[derive(Debug, PartialEq, Eq, Clone)]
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
                name: "Carol".to_string(),
            },
        ];

        let result = max_by(&people, |a, b| a.name > b.name);
        assert_eq!(
            result,
            Some(Person {
                age: 20,
                name: "Carol".to_string()
            })
        );
    }

    #[test]
    fn test_max_by_empty_collection() {
        #[derive(Debug, PartialEq, Eq, Clone)]
        struct Person {
            age: u32,
            name: String,
        }

        let people: Vec<Person> = vec![];
        let result = max_by(&people, |a, b| a.age > b.age);
        assert_eq!(result, None);
    }

    #[test]
    fn test_max_by_single_element() {
        #[derive(Debug, PartialEq, Eq, Clone)]
        struct Person {
            age: u32,
            name: String,
        }

        let person = Person {
            age: 25,
            name: "Alice".to_string(),
        };
        let people = vec![person.clone()];
        let result = max_by(&people, |a, b| a.age > b.age);
        assert_eq!(result, Some(person));
    }

    #[test]
    fn test_max_by_with_struct_various_criteria() {
        #[derive(Debug, PartialEq, Eq, Clone)]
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
                age: 35,
                name: "Carol".to_string(),
            },
        ];

        // Max by age
        let result_age = max_by(&people, |a, b| a.age > b.age);
        assert_eq!(
            result_age,
            Some(Person {
                age: 35,
                name: "Carol".to_string()
            })
        );

        // Max by name lexicographically
        let result_name = max_by(&people, |a, b| a.name > b.name);
        assert_eq!(
            result_name,
            Some(Person {
                age: 35,
                name: "Carol".to_string()
            })
        );
    }

    #[test]
    fn test_max_by_floats() {
        let float_collection = vec![1.1, 2.2, 3.3, 4.4];
        let result = max_by(&float_collection, |a, b| a > b);
        assert_eq!(result, Some(4.4));

        let more_floats = vec![5.5, 3.3, 5.5, 2.2];
        let result_duplicate = max_by(&more_floats, |a, b| a > b);
        assert_eq!(result_duplicate, Some(5.5));

        let negative_floats = vec![-1.1, -2.2, -0.5, -3.3];
        let result_negatives = max_by(&negative_floats, |a, b| a > b);
        assert_eq!(result_negatives, Some(-0.5));

        let all_nan = vec![f64::NAN, f64::NAN];
        let result_all_nan = max_by(&all_nan, |a, b| a > b);
        // The first NaN will remain as max since NaN > NaN is false
        // Hence, the result should be the first NaN
        assert!(result_all_nan.unwrap().is_nan());
    }
}
