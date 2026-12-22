/// Returns the longest prefix whose items satisfy a predicate.
///
/// Stops at the first item for which the predicate returns `false`.
///
/// **Time Complexity:** O(n), where `n` is the number of checked items.
///
/// # Arguments
///
/// * `collection` - Items to scan.
/// * `predicate` - Function deciding whether an item belongs in the prefix.
///
/// # Returns
///
/// * `Vec<T>` - The matching prefix.
///
/// # Examples
///
/// ```rust
/// use lowdash::take_while;
///
/// let numbers = vec![1, 2, 3, 1, 4];
/// let result = take_while(&numbers, |number| *number < 3);
///
/// assert_eq!(result, vec![1, 2]);
/// ```
#[cfg(not(verus_only))]
pub fn take_while<T, F>(collection: &[T], mut predicate: F) -> Vec<T>
where
    T: Clone,
    F: FnMut(&T) -> bool,
{
    let mut end = 0;
    while end < collection.len() && predicate(&collection[end]) {
        end += 1;
    }

    collection[..end].to_vec()
}


#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    pub fn take_while<T, F>(collection: &[T], mut predicate: F) -> (result: Vec<T>)
    where
        T: Clone,
        F: FnMut(&T) -> bool,
        requires
            forall|i: int| 0 <= i < collection.len()
                ==> call_requires(predicate, (&collection[i],)),
    {
        let mut end = 0usize;
        while end < collection.len()
            invariant
                end <= collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(predicate, (&collection[i],)),
            decreases collection.len() - end
        {
            if !predicate(&collection[end]) {
                break;
            }
            end += 1;
        }

        let mut index = 0usize;
        let mut result: Vec<T> = Vec::new();
        while index < end
            invariant
                index <= end,
                end <= collection.len(),
                forall|i: int| 0 <= i < collection.len()
                    ==> call_requires(predicate, (&collection[i],)),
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

    #[derive(Debug, PartialEq, Clone)]
    struct Person {
        name: &'static str,
        age: u32,
    }

    #[test]
    fn returns_the_matching_prefix() {
        let numbers = vec![1, 2, 3, 1, 4];

        assert_eq!(take_while(&numbers, |number| *number < 3), vec![1, 2]);
    }

    #[test]
    fn returns_all_items_when_the_predicate_always_matches() {
        let numbers = vec![1, 2, 3];

        assert_eq!(take_while(&numbers, |_| true), numbers);
    }

    #[test]
    fn returns_no_items_when_the_first_item_fails() {
        let numbers = vec![1, 2, 3];

        assert_eq!(take_while(&numbers, |_| false), Vec::<i32>::new());
    }

    #[test]
    fn handles_empty_collections() {
        let empty: Vec<i32> = Vec::new();

        assert_eq!(take_while(&empty, |_| true), Vec::<i32>::new());
    }

    #[test]
    fn stops_after_the_first_failure() {
        let numbers = vec![1, 2, 3, 4];
        let mut calls = 0;

        let result = take_while(&numbers, |number| {
            calls += 1;
            *number < 3
        });

        assert_eq!(result, vec![1, 2]);
        assert_eq!(calls, 3);
    }

    #[test]
    fn works_with_custom_types() {
        let people = vec![
            Person {
                name: "Alice",
                age: 20,
            },
            Person {
                name: "Bob",
                age: 25,
            },
            Person {
                name: "Carol",
                age: 30,
            },
        ];

        assert_eq!(
            take_while(&people, |person| person.age < 30),
            vec![
                Person {
                    name: "Alice",
                    age: 20,
                },
                Person {
                    name: "Bob",
                    age: 25,
                },
            ]
        );
    }

    #[test]
    fn does_not_change_input() {
        let numbers = vec![1, 2, 3];

        let _ = take_while(&numbers, |number| *number < 2);

        assert_eq!(numbers, vec![1, 2, 3]);
    }
}
