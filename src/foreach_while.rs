/// Calls `iteratee(item, index)` until it returns `false`.
///
/// # Arguments
/// * `collection` - Items to visit.
/// * `iteratee` - Function called as `(item, index)`; `false` stops the scan.
///
/// # Examples
/// ```rust
/// use lowdash::foreach_while;
/// let numbers = vec![1, 2, 3, 4, 5];
/// let mut sum = 0;
/// foreach_while(&numbers, |x, _| {
///     sum += x;
///     true
/// });
/// assert_eq!(sum, 15);
/// ```
///
/// ```rust
/// use lowdash::foreach_while;
///
/// #[derive(Debug, PartialEq)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let people = vec![
///     Person { name: "Alice".to_string(), age: 25 },
///     Person { name: "Bob".to_string(), age: 30 },
///     Person { name: "Carol".to_string(), age: 35 },
/// ];
///
/// let mut names = Vec::new();
/// foreach_while(&people, |p, _| {
///     names.push(p.name.clone());
///     true
/// });
/// assert_eq!(names, vec!["Alice", "Bob", "Carol"]);
/// ```
///
/// ```rust
/// use lowdash::foreach_while;
///
/// let numbers = vec![10, 20, 30, 40, 50];
/// let mut collected = Vec::new();
/// foreach_while(&numbers, |x, index| {
///     if *x < 35 {
///         collected.push((*x, index));
///         true
///     } else {
///         false
///     }
/// });
/// assert_eq!(collected, vec![(10, 0), (20, 1), (30, 2)]);
/// ```
#[cfg(not(verus_only))]
pub fn foreach_while<T, F>(collection: &[T], mut iteratee: F)
where
    F: FnMut(&T, usize) -> bool,
{
    for (index, item) in collection.iter().enumerate() {
        if !iteratee(item, index) {
            break;
        }
    }
}


#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn foreach_while<T, F>(collection: &[T], mut iteratee: F)
    where
        F: FnMut(&T, usize) -> bool,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(iteratee, (&collection[i], i as usize)),
    {
        let mut index = 0usize;
        while index < collection.len()
            invariant
                index <= collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(iteratee, (&collection[i], i as usize)),
            decreases collection.len() - index
        {
            if !iteratee(&collection[index], index) {
                break;
            }
            index += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_foreach_while_all_true() {
        let numbers = vec![1, 2, 3, 4, 5];
        let mut sum = 0;
        foreach_while(&numbers, |x, _| {
            sum += x;
            true
        });
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_foreach_while_early_stop() {
        let numbers = vec![10, 20, 30, 40, 50];
        let mut collected = Vec::new();
        foreach_while(&numbers, |x, index| {
            if *x < 35 {
                collected.push((*x, index));
                true
            } else {
                false
            }
        });
        assert_eq!(collected, vec![(10, 0), (20, 1), (30, 2)]);
    }

    #[test]
    fn test_foreach_while_stops_immediately() {
        let numbers = vec![1, 2, 3];
        let mut visited = Vec::new();
        foreach_while(&numbers, |x, _| {
            visited.push(*x);
            false
        });
        assert_eq!(visited, vec![1]);
    }

    #[test]
    fn test_foreach_while_empty_collection() {
        let empty: Vec<i32> = vec![];
        foreach_while(&empty, |_, _| true);
    }

    #[test]
    fn test_foreach_while_with_index() {
        let items = vec!["a", "b", "c", "d"];
        let mut indices = Vec::new();
        foreach_while(&items, |_, index| {
            indices.push(index);
            true
        });
        assert_eq!(indices, vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_foreach_while_with_structs() {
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

        let mut names = Vec::new();
        foreach_while(&people, |p, _| {
            names.push(p.name.clone());
            true
        });
        assert_eq!(names, vec!["Alice", "Bob", "Carol"]);
    }

    #[test]
    fn test_foreach_while_with_floats() {
        let float_collection = vec![1.1, 2.2, 3.3, 4.4];
        let mut product: f64 = 1.0;
        foreach_while(&float_collection, |x, _| {
            product *= x;
            true
        });
        assert!((product - 35.1384).abs() < 1e-10);
    }

    #[test]
    fn test_foreach_while_single_element() {
        let numbers = vec![42];
        let mut sum = 0;
        foreach_while(&numbers, |x, _| {
            sum += x;
            true
        });
        assert_eq!(sum, 42);
    }

    #[test]
    fn test_foreach_while_with_optionals() {
        let collection = vec![Some(1), None, Some(2)];
        let mut collected = Vec::new();
        foreach_while(&collection, |x, _| {
            collected.push(x.is_some());
            true
        });
        assert_eq!(collected, vec![true, false, true]);
    }

    #[test]
    fn test_foreach_while_stops_at_false_middle() {
        let numbers = vec![1, 2, 3, 4, 5];
        let mut collected = Vec::new();
        foreach_while(&numbers, |x, _| {
            collected.push(*x);
            *x != 3
        });
        assert_eq!(collected, vec![1, 2, 3]);
    }
}
