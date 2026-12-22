#[cfg(verus_only)]
use vstd::prelude::*;

use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq)]
pub struct NthError {
    index: i64,
}

#[cfg(verus_only)]
verus! {
    #[verifier::external_type_specification]
    pub struct ExNthError(NthError);
}

impl fmt::Display for NthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "nth: {} out of slice bounds", self.index)
    }
}

impl Error for NthError {}

/// Returns the item at index `nth`. Negative indices count from the end.
///
/// # Arguments
/// * `collection` - Items to index.
/// * `nth` - Index, possibly negative.
///
/// # Returns
/// * `Result<&T, NthError>` - The item, or `NthError` if the index is out of bounds.
///
/// # Examples
/// ```rust
/// use lowdash::nth;
///
/// let numbers = vec![1, 2, 3, 4, 5];
/// let result = nth(&numbers, 2);
/// assert_eq!(result.unwrap(), &3);
///
/// let result = nth(&numbers, -2);
/// assert_eq!(result.unwrap(), &4);
///
/// let result = nth(&numbers, 10);
/// assert!(result.is_err());
/// ```
#[cfg_attr(
    verus_only,
    verus_spec(r =>
        ensures
            match r {
                Ok(_) => if requested_index >= 0 {
                    (requested_index as u64) < (collection.len() as u64)
                } else {
                    ((-(requested_index + 1)) as u64 + 1) <= (collection.len() as u64)
                },
                Err(error) => error.index == requested_index && if requested_index >= 0 {
                    (requested_index as u64) >= (collection.len() as u64)
                } else {
                    ((-(requested_index + 1)) as u64 + 1) > (collection.len() as u64)
                },
            }
    )
)]
pub fn nth<T>(collection: &[T], requested_index: i64) -> Result<&T, NthError> {
    let len = collection.len();

    let slice_index = if requested_index >= 0 {
        let index_from_start = requested_index as u64;
        if index_from_start >= len as u64 {
            return Err(NthError { index: requested_index });
        }

        index_from_start as usize
    } else {
        // Adding one before negating avoids overflow for i64::MIN.
        let index_from_end = (-(requested_index + 1)) as u64 + 1;
        if index_from_end > len as u64 {
            return Err(NthError { index: requested_index });
        }

        len - index_from_end as usize
    };

    Ok(&collection[slice_index])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nth_positive_index() {
        let collection = vec![1, 2, 3, 4, 5];
        let result = nth(&collection, 2);
        assert_eq!(result.unwrap(), &3);
    }

    #[test]
    fn test_nth_negative_index() {
        let collection = vec![1, 2, 3, 4, 5];
        let result = nth(&collection, -2);
        assert_eq!(result.unwrap(), &4);
    }

    #[test]
    fn test_nth_out_of_bounds_positive() {
        let collection = vec![1, 2, 3];
        let result = nth(&collection, 5);
        assert_eq!(result.unwrap_err(), NthError { index: 5 });
    }

    #[test]
    fn test_nth_out_of_bounds_negative() {
        let collection = vec![1, 2, 3];
        let result = nth(&collection, -5);
        assert_eq!(result.unwrap_err(), NthError { index: -5 });
    }

    #[test]
    fn test_nth_i64_min_returns_error_without_overflow() {
        let collection = vec![1, 2, 3];
        let result = nth(&collection, i64::MIN);
        assert_eq!(result.unwrap_err(), NthError { index: i64::MIN });
    }

    #[test]
    fn test_nth_empty_collection() {
        let collection: Vec<i32> = vec![];
        let result = nth(&collection, 0);
        assert_eq!(result.unwrap_err(), NthError { index: 0 });
    }

    #[test]
    fn test_nth_with_structs() {
        #[derive(Debug, PartialEq)]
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
        ];

        let result = nth(&people, 1);
        assert_eq!(
            result.unwrap(),
            &Person {
                name: "Bob".to_string(),
                age: 30,
            }
        );

        let result = nth(&people, -1);
        assert_eq!(
            result.unwrap(),
            &Person {
                name: "Carol".to_string(),
                age: 35,
            }
        );
    }

    #[test]
    fn test_nth_first_and_last() {
        let collection = vec![1, 2, 3, 4, 5];
        assert_eq!(nth(&collection, 0).unwrap(), &1);
        assert_eq!(nth(&collection, -1).unwrap(), &5);
    }

    #[test]
    fn test_nth_with_single_element() {
        let collection = vec![42];
        assert_eq!(nth(&collection, 0).unwrap(), &42);
        assert_eq!(nth(&collection, -1).unwrap(), &42);
        assert!(nth(&collection, 1).is_err());
        assert!(nth(&collection, -2).is_err());
    }

    #[test]
    fn test_nth_error_display() {
        let error = NthError { index: 5 };
        assert_eq!(error.to_string(), "nth: 5 out of slice bounds");

        let error = NthError { index: -3 };
        assert_eq!(error.to_string(), "nth: -3 out of slice bounds");
    }
}
