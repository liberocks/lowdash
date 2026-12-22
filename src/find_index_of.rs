/// Returns the first matching item and its index, or `None`.
///
/// # Arguments
/// * `collection` - Items to search.
/// * `predicate` - Function called with each item.
///
/// # Returns
/// * `Option<(&T, usize)>` - The first matching `(item, index)`, if any.
///
/// # Examples
/// ```rust
/// use lowdash::find_index_of;
/// let numbers = vec![1, 2, 3, 4, 5];
/// let predicate = |x: &i32| *x == 3;
/// let result = find_index_of(&numbers, predicate);
/// assert_eq!(result, Some((&3, 2)));
/// ```
///
/// ```rust
/// use lowdash::find_index_of;
/// let numbers = vec![10, 20, 30, 40];
/// let result = find_index_of(&numbers, |x| *x > 25);
/// assert_eq!(result, Some((&30, 2)));
/// ```
///
/// ```rust
/// use lowdash::find_index_of;
///
/// #[derive(Debug, PartialEq)]
/// struct Person {
///    name: String,
///    age: u32,
/// }
///
/// let people = vec![
///    Person { name: "Alice".to_string(), age: 25 },
///    Person { name: "Bob".to_string(), age: 30 },
///    Person { name: "Carol".to_string(), age: 35 },
/// ];
///
/// let result = find_index_of(&people, |p| p.age > 30);
/// assert_eq!(result, Some((&Person { name: "Carol".to_string(), age: 35 }, 2)));
/// ```
#[cfg(not(verus_only))]
pub fn find_index_of<T, F>(collection: &[T], predicate: F) -> Option<(&T, usize)>
where
    F: Fn(&T) -> bool,
{
    let mut index = 0usize;

    while index < collection.len() {
        if predicate(&collection[index]) {
            return Some((&collection[index], index));
        }
        index += 1;
    }

    None
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn find_index_of<T, F>(collection: &[T], predicate: F) -> (result: Option<(&T, usize)>)
    where
        F: Fn(&T) -> bool,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(predicate, (&collection[i],)),
        ensures
            match result {
                Some((_item, index)) => index < collection.len(),
                None => true,
            },
    {
        let mut index = 0usize;

        while index < collection.len()
            invariant
                index <= collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(predicate, (&collection[i],)),
            decreases collection.len() - index
        {
            if predicate(&collection[index]) {
                return Some((&collection[index], index));
            }
            index += 1;
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_index_of() {
        let collection = vec![1, 2, 3, 4, 5];
        let predicate = |x: &i32| *x == 3;
        let result = find_index_of(&collection, predicate);
        assert_eq!(result, Some((&3, 2)));
    }

    #[test]
    fn test_find_index_of_with_inline_predicate() {
        let numbers = vec![10, 20, 30, 40];
        let result = find_index_of(&numbers, |x| *x > 25);
        assert_eq!(result, Some((&30, 2)));
    }

    #[test]
    fn test_find_index_of_not_found() {
        let collection = vec![1, 2, 3, 4, 5];
        let predicate = |x: &i32| *x == 6;
        let result = find_index_of(&collection, predicate);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_index_of_not_found_with_inline_predicate() {
        let numbers = vec![10, 20, 30, 40];
        let result = find_index_of(&numbers, |x| *x > 50);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_index_of_empty_collection() {
        let collection: Vec<i32> = vec![];
        let predicate = |x: &i32| *x == 3;
        let result = find_index_of(&collection, predicate);
        assert_eq!(result, None);
    }

    #[test]
    fn test_find_index_of_with_struct() {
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

        let result = find_index_of(&people, |p| p.age > 30);
        assert_eq!(
            result,
            Some((
                &Person {
                    name: "Carol".to_string(),
                    age: 35
                },
                2
            ))
        );

        let name_result = find_index_of(&people, |p| p.name.starts_with("B"));
        assert_eq!(
            name_result,
            Some((
                &Person {
                    name: "Bob".to_string(),
                    age: 30
                },
                1
            ))
        );

        let not_found = find_index_of(&people, |p| p.age > 40);
        assert_eq!(not_found, None);
    }

    #[test]
    fn test_find_index_of_floats() {
        let floats = vec![1.1, 2.2, 3.3, 4.4, 5.5];
        let predicate = |x: &f64| *x > 3.0;
        let result = find_index_of(&floats, predicate);
        assert_eq!(result, Some((&3.3, 2)));

        let not_found = find_index_of(&floats, |x| *x > 6.0);
        assert_eq!(not_found, None);
    }
}
