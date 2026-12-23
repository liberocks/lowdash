/// Groups adjacent items when their generated keys are equal.
///
/// A key appearing again after a different key starts a new group. The key
/// extractor is called once for each item.
///
/// **Time Complexity:** O(n), excluding the cost of key extraction and key
/// comparison, with O(n) output space.
///
/// # Examples
/// ```rust
/// use lowdash::chunk_by;
///
/// let numbers = [1, 1, 2, 2, 1];
/// assert_eq!(chunk_by(&numbers, |number| *number), vec![
///     vec![1, 1],
///     vec![2, 2],
///     vec![1],
/// ]);
/// ```
#[cfg(not(verus_only))]
pub fn chunk_by<T, K, F>(collection: &[T], mut iteratee: F) -> Vec<Vec<T>>
where
    T: Clone,
    K: PartialEq,
    F: FnMut(&T) -> K,
{
    let first = match collection.first() {
        Some(first) => first,
        None => return Vec::new(),
    };

    let mut result = Vec::new();
    let mut current_key = iteratee(first);
    let mut current_group = Vec::with_capacity(4);
    current_group.push(first.clone());

    for item in &collection[1..] {
        let key = iteratee(item);
        if key == current_key {
            current_group.push(item.clone());
        } else {
            result.push(current_group);
            current_group = Vec::with_capacity(4);
            current_group.push(item.clone());
            current_key = key;
        }
    }

    result.push(current_group);
    result
}

#[cfg(verus_only)]
use vstd::prelude::*;

#[cfg(verus_only)]
verus! {
    #[verifier::loop_isolation(false)]
    #[verifier::reject_recursive_types(T)]
    #[verifier::reject_recursive_types(K)]
    pub fn chunk_by<T, K, F>(
        collection: &[T],
        mut iteratee: F,
    ) -> (result: Vec<Vec<T>>)
    where
        T: Clone,
        K: PartialEq,
        F: FnMut(&T) -> K,
        requires
            forall|i: int|
                0 <= i && i < collection.len()
                    ==> call_requires(iteratee, (&collection[i],)),
        ensures
            result.len() <= collection.len(),
    {
        let mut result: Vec<Vec<T>> = Vec::new();
        if collection.len() == 0 {
            return result;
        }

        let mut current_key = iteratee(&collection[0]);
        let mut current_group: Vec<T> = Vec::new();
        current_group.push(collection[0].clone());
        let mut index = 1usize;

        while index < collection.len()
            invariant
                1 <= index,
                index <= collection.len(),
                result.len() <= index - 1,
                forall|i: int|
                    0 <= i && i < collection.len()
                        ==> call_requires(iteratee, (&collection[i],)),
            decreases collection.len() - index,
        {
            let key = iteratee(&collection[index]);
            if key == current_key {
                current_group.push(collection[index].clone());
            } else {
                result.push(current_group);
                current_group = Vec::new();
                current_group.push(collection[index].clone());
                current_key = key;
            }
            index += 1;
        }

        assert(result.len() <= index - 1);
        result.push(current_group);
        assert(result.len() <= collection.len());
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn groups_adjacent_equal_keys_only() {
        let numbers = [1, 1, 2, 2, 1, 1];

        assert_eq!(
            chunk_by(&numbers, |number| *number),
            vec![vec![1, 1], vec![2, 2], vec![1, 1]]
        );
    }

    #[test]
    fn does_not_merge_separated_runs() {
        let numbers = [1, 2, 1];

        assert_eq!(
            chunk_by(&numbers, |number| *number),
            vec![vec![1], vec![2], vec![1]]
        );
    }

    #[test]
    fn calls_the_extractor_once_per_item() {
        let calls = Cell::new(0);

        let groups = chunk_by(&[1, 2, 2], |number| {
            calls.set(calls.get() + 1);
            *number
        });

        assert_eq!(groups, vec![vec![1], vec![2, 2]]);
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn handles_empty_and_single_item_collections() {
        let empty: [i32; 0] = [];

        assert_eq!(chunk_by(&empty, |number| *number), Vec::<Vec<i32>>::new());
        assert_eq!(chunk_by(&[7], |number| *number), vec![vec![7]]);
    }

    #[test]
    fn supports_custom_non_clone_keys_and_items() {
        #[derive(Debug, PartialEq)]
        struct Kind(u8);

        #[derive(Debug, PartialEq, Clone)]
        struct Item {
            kind: u8,
            name: &'static str,
        }

        let items = [
            Item { kind: 1, name: "a" },
            Item { kind: 1, name: "b" },
            Item { kind: 2, name: "c" },
        ];

        assert_eq!(
            chunk_by(&items, |item| Kind(item.kind)),
            vec![
                vec![Item { kind: 1, name: "a" }, Item { kind: 1, name: "b" },],
                vec![Item { kind: 2, name: "c" }],
            ]
        );
    }
}
